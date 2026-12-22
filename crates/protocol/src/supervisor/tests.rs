use super::*;
use crate::{Frame, Reply, Request};

fn launch(mut command: Command, cancel: bool, timeout: Duration) -> Result<Frame, Error> {
    let id = Operation::new(1, 2, 3).unwrap();
    let request = Request {
        html: b"test".to_vec(),
        width: 320,
    };
    let (sender, stop) = mpsc::channel();
    if cancel {
        sender.send(()).unwrap();
    }
    command.env_clear();
    supervise(command, id, request, stop, timeout)
}

#[test]
fn stalled_worker_is_reaped_on_cancel_or_deadline() {
    // A silent, direct child holds stdout open. Both paths must interrupt
    // the blocked read without waiting for a cooperative reply.
    let silent = || {
        let mut command = Command::new("/bin/sleep");
        command.arg("30");
        command
    };
    assert_eq!(launch(silent(), true, TIMEOUT), Err(Error::Cancelled));
    assert_eq!(
        launch(silent(), false, Duration::from_millis(20)),
        Err(Error::Timeout)
    );
}

#[test]
fn deadline_excludes_the_exact_limit() {
    // Fixed instants distinguish the deadline from the OS scheduling delay.
    let start = Instant::now();
    let end = start + TIMEOUT;
    let tick = Duration::from_nanos(1);
    assert_eq!(remaining(end, end - tick), Ok(tick));
    assert_eq!(remaining(end, end), Err(Error::Timeout));
    assert_eq!(remaining(end, end + tick), Err(Error::Timeout));
}

fn fake_worker(id: Operation, status: u8) -> Command {
    // Only a locally constructed empty frame and numeric exit code enter
    // this test command. The real worker never invokes a shell.
    let mut packet = Vec::new();
    Reply::Frame(Frame {
        height: 0.,
        runs: vec![],
    })
    .write(&mut packet, id)
    .unwrap();
    let literal = packet
        .iter()
        .map(|byte| format!("\\{byte:03o}"))
        .collect::<String>();
    let mut command = Command::new("/bin/sh");
    command.arg("-c").arg(format!(
        "/bin/cat >/dev/null && printf '{literal}' && exit {status}"
    ));
    command
}

#[test]
fn valid_frame_needs_matching_ids_and_clean_exit() {
    let current = Operation::new(1, 2, 3).unwrap();
    let stale = Operation::new(1, 1, 2).unwrap();
    assert!(launch(fake_worker(current, 0), false, TIMEOUT).is_ok());
    assert_eq!(
        launch(fake_worker(stale, 0), false, TIMEOUT),
        Err(Error::Unauthorized)
    );
    assert_eq!(
        launch(fake_worker(current, 1), false, TIMEOUT),
        Err(Error::WorkerExit)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn low_resident_limit_terminates_a_live_child() {
    let mut child = Command::new("/bin/sleep").arg("30").spawn().unwrap();
    let (_sender, stop) = mpsc::channel();
    // Lower the threshold for this check instead of inducing memory pressure.
    let result = monitor(&mut child, stop, Instant::now() + TIMEOUT, 1);
    terminate(&mut child).unwrap();
    assert_eq!(result, Err(Error::Limit));
    assert!(!child.wait().unwrap().success());
}
