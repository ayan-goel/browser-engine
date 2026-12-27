//! Test-only wait owner. The worker executable has no process launcher.
use crate::confine::{CPU_SECONDS, MEMORY};
use std::{
    io,
    os::unix::process::ExitStatusExt,
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

// Reuse the broker's reviewed wait4 boundary, including Darwin bytes
// and Linux KiB conversion. No broker transport enters the study.
#[allow(unsafe_code)]
#[path = "../../../broker/src/ipc/launch/process/wait.rs"]
mod wait;

#[path = "receipt_tests.rs"]
mod tests;

fn accepted(report: wait::Report) -> Option<ExitStatus> {
    // The worker's own watchdog can miss a short-lived allocation.
    // Reject missing counters and compare both to the same S03 limits.
    let (cpu, peak) = report.usage?;
    ((1..=CPU_SECONDS * 1_000_000).contains(&cpu) && (1..=MEMORY as u64).contains(&peak))
        .then_some(report.status)
}

pub(super) struct Owner(Option<Child>);

impl Owner {
    pub(super) fn new(child: Child) -> Self {
        Self(Some(child))
    }

    pub(super) fn child(&mut self) -> &mut Child {
        self.0.as_mut().expect("wait rights lost")
    }

    // The worker stays owned until the independent verifier has exited.
    // Withhold both pipe ends from the exchange thread on any failure.
    pub(super) fn confirm(&mut self, root: &std::path::Path, deadline: Instant) {
        let verifier = Owner::new(
            Command::new(root.join("IdentityCheck.app/Contents/MacOS/IdentityCheck"))
                .arg(self.child().id().to_string())
                .arg("match")
                .env_clear()
                .current_dir("/")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        assert!(
            verifier.terminal(deadline).status.success(),
            "live worker identity"
        );
    }

    pub(super) fn measured_status(self, deadline: Instant) -> ExitStatus {
        accepted(self.terminal(deadline)).expect("missing or excessive worker usage")
    }

    fn terminal(mut self, deadline: Instant) -> wait::Report {
        let pid = libc::pid_t::try_from(self.child().id()).unwrap();
        assert!(pid > 0);
        loop {
            assert!(
                Instant::now() < deadline,
                "child did not exit before deadline"
            );
            match wait::poll(pid, true) {
                Ok(Some(report)) => {
                    // A stop is not a terminal exit. Retain ownership for cleanup.
                    assert!(report.status.code().is_some() || report.status.signal().is_some());
                    // INVARIANT: wait4 consumed this child. Disarm before even
                    // checking the clock, so refusal can never signal a reused PID.
                    self.0.take();
                    assert!(Instant::now() < deadline, "late child status");
                    return report;
                }
                Ok(None) => thread::sleep(Duration::from_millis(5)),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    if e.raw_os_error() == Some(libc::ECHILD) {
                        self.0.take();
                    }
                    panic!("worker wait failed: {e}");
                }
            }
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        // Only a successful nonterminal wait proves this number is still
        // ours. A timed out exchange cannot leave a frame for publication.
        if let Some(child) = &mut self.0 {
            if matches!(child.try_wait(), Ok(None)) {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}
