//! Test-only wait owner. The worker executable has no process launcher.
use crate::confine::{CPU_SECONDS, MEMORY};
use std::{
    io::{self, Read},
    os::unix::process::ExitStatusExt,
    process::ExitStatus,
    thread,
    time::{Duration, Instant},
};

// Reuse the broker's reviewed wait4 boundary, including Darwin bytes
// and Linux KiB conversion. No broker transport enters the study.
#[allow(unsafe_code)]
#[path = "../../../broker/src/ipc/launch/process/wait.rs"]
mod wait;

#[path = "pipes.rs"]
mod pipes;
pub(super) use pipes::launch;

#[path = "receipt_tests.rs"]
mod tests;

fn accepted(report: wait::Report) -> Option<ExitStatus> {
    // The worker's own watchdog can miss a short-lived allocation.
    // Reject missing counters and compare both to the same S03 limits.
    let (cpu, peak) = report.usage?;
    ((1..=CPU_SECONDS * 1_000_000).contains(&cpu) && (1..=MEMORY as u64).contains(&peak))
        .then_some(report.status)
}

pub(super) struct Owner(Option<libc::pid_t>);

impl Owner {
    fn pid(&self) -> libc::pid_t {
        self.0.expect("wait rights lost")
    }

    // The worker stays owned until the independent verifier has exited.
    // Withhold both pipe ends from the exchange thread on any failure.
    pub(super) fn confirm(&mut self, root: &std::path::Path, deadline: Instant) {
        let (verifier, input, mut output, mut errors) = launch(
            &root.join("IdentityCheck.app/Contents/MacOS/IdentityCheck"),
            [self.pid().to_string(), "match".to_owned()],
        )
        .unwrap();
        drop(input);
        assert!(
            verifier.terminal(deadline).status.success(),
            "live worker identity"
        );
        assert_eq!(output.read(&mut [0]).unwrap(), 0);
        assert_eq!(errors.read(&mut [0]).unwrap(), 0);
    }

    pub(super) fn measured_status(self, deadline: Instant) -> ExitStatus {
        accepted(self.terminal(deadline)).expect("missing or excessive worker usage")
    }

    fn observe(&mut self) -> io::Result<Option<wait::Report>> {
        let result = wait::poll(self.pid(), true);
        // INVARIANT: a consumed terminal wait or lost wait rights disarm
        // the PID even when a later deadline or counter check fails.
        match &result {
            Ok(Some(r)) if r.status.code().is_some() || r.status.signal().is_some() => {
                self.0 = None
            }
            Err(e) if e.raw_os_error() == Some(libc::ECHILD) => self.0 = None,
            _ => {}
        }
        result
    }

    fn terminal(mut self, deadline: Instant) -> wait::Report {
        loop {
            assert!(
                Instant::now() < deadline,
                "child did not exit before deadline"
            );
            match self.observe() {
                Ok(Some(report)) => {
                    assert!(self.0.is_none(), "nonterminal wait");
                    assert!(Instant::now() < deadline, "late child status");
                    return report;
                }
                Ok(None) => thread::sleep(Duration::from_millis(5)),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => panic!("worker wait failed: {e}"),
            }
        }
    }

    #[allow(unsafe_code)]
    pub(super) fn stop(&mut self) -> bool {
        loop {
            match self.observe() {
                Ok(None) => {
                    // SAFETY: Only an unreaped, positive PID just observed
                    // running can be signalled by this exclusive waiter.
                    return unsafe { libc::kill(self.pid(), libc::SIGKILL) == 0 };
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                _ => return false,
            }
        }
    }
}

impl Drop for Owner {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        if self.0.is_none() || !self.stop() {
            return;
        }
        // SAFETY: This failure path still owns the wait after SIGKILL.
        // Consume only this child and never use its number afterward.
        while unsafe { libc::waitpid(self.pid(), std::ptr::null_mut(), 0) } < 0 {
            if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                break;
            }
        }
    }
}
