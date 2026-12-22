use crate::ipc::Cleanup;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::{Duration, Instant};

// Only this owner may signal or reap the child. The harness must not
// auto-reap children or install an independent waiter.
pub(crate) struct Process {
    child: Option<Child>,
    signalled: bool,
    reaped: bool,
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
            reaped: false,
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
            reaped: false,
        }
    }

    #[cfg(test)]
    pub(in crate::ipc) fn adopt(child: std::process::Child) -> Self {
        // The blocking-read fixture uses a separate acknowledgement pipe.
        // Dropping the std handle leaves the wait obligation with us.
        Self::new(child.id() as libc::pid_t)
    }

    pub(in crate::ipc) fn reaped(&self) -> bool {
        self.reaped
    }

    pub(in crate::ipc) fn terminate(&mut self) -> Result<(), Cleanup> {
        // This grace period bounds cleanup polling, never reply acceptance.
        // A slow exit keeps its reservation and can be checked on close.
        self.terminate_by(Instant::now() + Duration::from_millis(250))
    }

    fn terminate_by(&mut self, until: Instant) -> Result<(), Cleanup> {
        if self.reaped {
            return Ok(());
        }
        let child = self.child.as_mut().ok_or(Cleanup::LostChild)?;
        loop {
            match child.wait() {
                Ok(Some(status)) => return self.finish(status),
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

    fn finish(&mut self, status: ExitStatus) -> Result<(), Cleanup> {
        // A stop notification is not a terminal wait. Keep exclusive
        // ownership even if an unexpected tracer caused this notification.
        if status.code().is_none() && status.signal().is_none() {
            return Err(Cleanup::Nonterminal);
        }
        self.child = None;
        self.reaped = true;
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
        // returned zero from waitpid is eligible. Exit still needs a wait.
        if unsafe { libc::kill(pid, libc::SIGKILL) } == 0 {
            return Ok(true);
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::ESRCH) {
            return Ok(false);
        }
        Err(Cleanup::Signal(error.kind()))
    }

    fn wait(&mut self) -> io::Result<Option<ExitStatus>> {
        let pid = match self {
            Self::Owned(pid) => *pid,
            #[cfg(test)]
            Self::Script(results) => {
                return results
                    .pop_front()
                    .unwrap_or_else(|| Err(io::Error::from_raw_os_error(libc::ECHILD)));
            }
        };
        let mut raw = 0;
        // SAFETY: Only our positive PID is eligible. The status buffer is
        // writable and interpreted only after a matching wait result.
        match unsafe { libc::waitpid(pid, &mut raw, libc::WNOHANG) } {
            0 => Ok(None),
            n if n == pid => Ok(Some(ExitStatus::from_raw(raw))),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // A standalone tab or the pool itself can disappear before a
        // successful close. Surface any final failure without logging input.
        if !self.reaped
            && let Err(failure) = self.terminate()
        {
            failure.report_on_drop();
        }
    }
}

#[cfg(test)]
mod tests;
