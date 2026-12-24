use super::*;
use crate::ipc::{Contract, launch, wire::Id};

#[test]
fn abnormal_exit_is_reported_even_when_already_waitable() {
    // The unit test harness refuses the fixed broker arguments. Observe
    // exit without consuming the owner's wait or racing its shutdown.
    let mut child = launch::spawn(
        &std::env::current_exe().unwrap(),
        Id::first(Contract::Fixture, 1, 1).unwrap(),
        false,
    )
    .unwrap();
    let Some(Child::Owned(pid)) = child.process.child else {
        unreachable!()
    };
    let mut info = std::mem::MaybeUninit::uninit();
    // SAFETY: The positive PID is our child. WNOWAIT leaves it waitable
    // and the writable status buffer is never read.
    let result = unsafe {
        libc::waitid(
            libc::P_PID,
            pid as _,
            info.as_mut_ptr(),
            libc::WEXITED | libc::WNOWAIT,
        )
    };
    assert_eq!(result, 0);
    assert!(
        matches!(child.process.terminate(), Err(Cleanup::UnexpectedExit(status)) if status.code().is_some_and(|code| code != 0))
    );
    assert!(child.process.reaped());
    let terminal = child.process.terminal().unwrap();
    assert!(!terminal.status.success());
    assert!(terminal.cpu_micros > 0 && terminal.peak_bytes > 0);
}

fn status(raw: i32) -> io::Result<Option<ExitStatus>> {
    Ok(Some(ExitStatus::from_raw(raw)))
}

#[test]
fn only_a_requested_kill_is_expected_and_pending_cleanup_keeps_wait_rights() {
    let mut unexpected = Process::scripted([status(libc::SIGKILL)]);
    assert!(
        matches!(unexpected.terminate(), Err(Cleanup::UnexpectedExit(s)) if s.signal() == Some(libc::SIGKILL))
    );
    assert!(unexpected.reaped());

    let mut process = Process::scripted([Ok(None), status(libc::SIGKILL)]);
    // Expire the cleanup window immediately after signalling, then
    // finish the original wait without a second signal or any new child.
    assert_eq!(process.terminate_by(Instant::now()), Err(Cleanup::Pending));
    assert!(!process.reaped());
    process.terminate().unwrap();
    assert!(process.reaped());
    process.terminate().unwrap();
}

#[test]
fn interrupted_wait_retries_but_lost_rights_never_touch_the_child_again() {
    let mut process = Process::scripted([
        Err(io::ErrorKind::Interrupted.into()),
        Err(io::Error::from_raw_os_error(libc::ECHILD)),
        status(0),
    ]);
    assert_eq!(process.terminate(), Err(Cleanup::LostChild));
    assert_eq!(process.terminate(), Err(Cleanup::LostChild));
    assert!(!process.reaped());
}

#[test]
fn nonterminal_notification_keeps_the_owner_without_evidence() {
    let stopped = (libc::SIGSTOP << 8) | 0x7f;
    let mut process = Process::scripted([status(stopped), status(0)]);
    assert_eq!(process.terminate(), Err(Cleanup::Nonterminal));
    assert!(!process.reaped());
    assert!(process.terminal().is_none());
    process.terminate().unwrap();
    assert!(process.terminal().unwrap().status.success());
}

#[test]
fn invalid_usage_fails_cleanup_but_consumes_the_wait() {
    let mut process = Process::scripted([status(libc::SIGKILL)]);
    let exit = ExitStatus::from_raw(0);
    assert_eq!(process.finish(exit, None), Err(Cleanup::InvalidUsage(exit)));
    assert!(process.reaped());
    assert!(process.child.is_none());
    assert!(process.terminal().is_none());
}

#[test]
fn a_foreign_wait_result_disarms_the_owner() {
    // Only test the pure result check. Neither number ever reaches the OS.
    let lost = wait::matched(101, 102).unwrap_err();
    let mut process = Process::scripted([Err(lost), Ok(None), status(libc::SIGKILL)]);
    assert_eq!(process.terminate(), Err(Cleanup::LostChild));
    assert_eq!(process.terminate(), Err(Cleanup::LostChild));
    assert!(!process.signalled && process.terminal().is_none());
}
