use super::*;
use crate::ipc::{Contract, launch, wire::Id};

#[test]
fn abnormal_exit_is_reported_even_when_already_waitable() {
    // The unit test harness refuses the fixed broker arguments. Observe
    // exit without consuming the owner's wait or racing its shutdown.
    let mut child = launch::spawn(
        &std::env::current_exe().unwrap(),
        Id::first(Contract::Fixture, 1, 1).unwrap(),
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
