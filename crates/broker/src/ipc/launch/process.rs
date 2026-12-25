mod hold;
mod wait;
mod watch;

pub use hold::Confirm;
pub(super) use hold::owns_wait;

use crate::ipc::{Cleanup, Terminal};
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::{Duration, Instant};

// Only this owner may signal or reap the child. The harness must not
// auto-reap children or install an independent waiter.
pub(crate) struct Process {
    child: Option<Child>,
    signalled: bool,
    reap: Option<Result<Terminal, ExitStatus>>,
    // Only a held child carries a watch and the S03 ceilings.
    limited: bool,
    started: bool,
    watch: Option<watch::Watch>,
}

enum Child {
    Owned(libc::pid_t),
    #[cfg(test)]
    Script(std::collections::VecDeque<io::Result<Option<ExitStatus>>>),
}

impl Process {
    pub(super) fn new(pid: libc::pid_t) -> Self {
        assert!(pid > 0);
        Self {
            child: Some(Child::Owned(pid)),
            signalled: false,
            reap: None,
            limited: false,
            started: true,
            watch: None,
        }
    }

    // Scripted waits have no PID. A fault injection can never send a
    // signal or consume real wait rights, even if a test fails on drop.
    #[cfg(test)]
    pub(crate) fn scripted(
        waits: impl IntoIterator<Item = io::Result<Option<ExitStatus>>>,
    ) -> Self {
        Self {
            child: Some(Child::Script(waits.into_iter().collect())),
            signalled: false,
            reap: None,
            limited: false,
            started: true,
            watch: None,
        }
    }

    // A consumed wait whose counters could not be used.
    #[cfg(test)]
    pub(crate) fn unmeasured(status: ExitStatus) -> Self {
        let mut process = Self::scripted([]);
        process.child = None;
        process.reap = Some(Err(status));
        process
    }

    #[cfg(test)]
    pub(in crate::ipc) fn adopt(child: std::process::Child) -> Self {
        // The blocking-read fixture uses a separate acknowledgement pipe.
        // Dropping the std handle leaves the wait obligation with us.
        Self::new(child.id() as libc::pid_t)
    }

    pub(in crate::ipc) fn reaped(&self) -> bool {
        self.reap.is_some()
    }

    pub(in crate::ipc) fn terminal(&self) -> Option<Terminal> {
        self.reap?.ok()
    }

    pub(in crate::ipc) fn terminate(&mut self) -> Result<(), Cleanup> {
        // This grace period bounds cleanup polling, never reply acceptance.
        // A slow exit keeps its reservation and can be checked on close.
        self.terminate_by(Instant::now() + Duration::from_millis(250))
    }

    fn terminate_by(&mut self, until: Instant) -> Result<(), Cleanup> {
        if let Some(reap) = self.reap {
            return self.checked(reap);
        }
        let child = self.child.as_mut().ok_or(Cleanup::LostChild)?;
        loop {
            match child.wait(self.started) {
                Ok(Some(report)) => return self.finish(report.status, report.usage),
                Ok(None) if !self.signalled => {
                    self.signalled = child.kill()?;
                }
                Ok(None) => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.raw_os_error() == Some(libc::ECHILD) => {
                    // INVARIANT: Lost wait rights permanently disarm this PID.
                    // Reuse by an unrelated process must never redirect a kill.
                    self.child = None;
                    return Err(Cleanup::LostChild);
                }
                Err(error) => return Err(Cleanup::Wait(error.kind())),
            }
            if Instant::now() >= until {
                return Err(Cleanup::Pending);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn finish(&mut self, status: ExitStatus, usage: Option<(u64, u64)>) -> Result<(), Cleanup> {
        // A stop notification is not a terminal wait. Keep exclusive
        // ownership even if an unexpected tracer caused this notification.
        if status.code().is_none() && status.signal().is_none() {
            return Err(Cleanup::Nonterminal);
        }
        // INVARIANT: The wait was consumed even if conversion failed.
        // Never signal again or reserve a slot for a reaped child.
        #[cfg(feature = "launch-counts")]
        if usage.is_some() && matches!(self.child, Some(Child::Owned(_))) {
            crate::ipc::counts::end();
        }
        self.child = None;
        let reap = usage
            .map(|(cpu_micros, peak_bytes)| Terminal {
                status,
                cpu_micros,
                peak_bytes,
            })
            .ok_or(status);
        self.reap = Some(reap);
        self.checked(reap)
    }

    fn checked(&self, reap: Result<Terminal, ExitStatus>) -> Result<(), Cleanup> {
        let terminal = reap.map_err(Cleanup::InvalidUsage)?;
        if self.limited && !hold::within_limits(&terminal) {
            return Err(Cleanup::Excess(terminal));
        }
        let status = terminal.status;
        if status.success() || (self.signalled && status.signal() == Some(libc::SIGKILL)) {
            Ok(())
        } else {
            Err(Cleanup::UnexpectedExit(status))
        }
    }
}

impl Child {
    fn kill(&self) -> Result<bool, Cleanup> {
        let pid = match self {
            Self::Owned(pid) => *pid,
            #[cfg(test)]
            Self::Script(_) => return Ok(true),
        };
        // SAFETY: Only the exclusively owned, positive PID that just
        // returned zero from wait4 is eligible. Exit still needs a wait.
        if unsafe { libc::kill(pid, libc::SIGKILL) } == 0 {
            return Ok(true);
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::ESRCH) {
            return Ok(false);
        }
        Err(Cleanup::Signal(error.kind()))
    }

    fn wait(&mut self, started: bool) -> io::Result<Option<wait::Report>> {
        match self {
            Self::Owned(pid) => wait::poll(*pid, started),
            #[cfg(test)]
            Self::Script(results) => {
                let status = results
                    .pop_front()
                    .unwrap_or_else(|| Err(io::Error::from_raw_os_error(libc::ECHILD)))?;
                // Supply valid counters for status-only fault scripts.
                Ok(status.map(|status| wait::Report {
                    status,
                    usage: Some((1, 1)),
                }))
            }
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // A standalone tab or the pool itself can disappear before a
        // successful close. Surface any final failure without logging input.
        if !self.reaped()
            && let Err(failure) = self.terminate()
        {
            failure.report_on_drop();
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod usage_tests;
