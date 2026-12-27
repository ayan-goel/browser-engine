//! Test-only owner of a single child. The independent deadline covers
//! both directions of the pipe even when the worker stops reading.
use super::{Page, check_pixels};
use crate::{handoff::PendingFrame, wire::HEADER};
use std::{
    io::Read,
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) enum Point {
    Refusal,
    BeforeSend,
    BeforeRelease,
    Success([u8; 4]),
}

struct Owner(Child);
impl Drop for Owner {
    fn drop(&mut self) {
        // INVARIANT: never address a PID after wait. A timeout or failed
        // assertion still kills and reaps only this unreaped process.
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

impl Owner {
    // INVARIANT: keep exclusive wait rights on the worker until the
    // verifier is gone. A refusal or timeout drops both owners without
    // ever giving the exchange thread a writable request pipe.
    fn confirm(&self, root: &std::path::Path, deadline: Instant) {
        let mut verifier = Owner(
            Command::new(root.join("IdentityCheck.app/Contents/MacOS/IdentityCheck"))
                .arg(self.0.id().to_string())
                .arg("match")
                .env_clear()
                .current_dir("/")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        assert!(verifier.status(deadline).success(), "live worker identity");
    }

    fn status(&mut self, deadline: Instant) -> ExitStatus {
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                assert!(Instant::now() < deadline, "late child status");
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "child did not exit before deadline"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }
}

enum ResultFrame {
    NoReady,
    Withheld,
    Received(resources::broker::Broker, PendingFrame),
}

fn exchange(
    mut page: Page,
    point: Point,
    mut stdout: impl Read,
    stdin: impl std::io::Write,
) -> ResultFrame {
    let mut ready = [0; HEADER];
    if matches!(point, Point::Refusal) {
        assert_eq!(stdout.read(&mut [0]).unwrap(), 0);
        return ResultFrame::NoReady;
    }
    stdout.read_exact(&mut ready).unwrap();
    assert!(ready == page.offer.binding().ready());
    if matches!(point, Point::BeforeSend) {
        page.broker.close(page.id).unwrap();
        assert!(page.offer.send(&page.broker, &ready, stdin).is_none());
        assert_eq!(stdout.read(&mut [0]).unwrap(), 0);
        return ResultFrame::Withheld;
    }
    // Passing ownership of stdin closes the request before the reply read.
    let awaiting = page.offer.send(&page.broker, &ready, stdin).unwrap();
    let frame = awaiting.read(stdout).unwrap();
    if matches!(point, Point::BeforeRelease) {
        page.broker.close(page.id).unwrap();
    }
    ResultFrame::Received(page.broker, frame)
}

pub(super) fn exercise(page: Page, point: Point) {
    let args = page.offer.binding().launch_fields().map(|n| n.to_string());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    // The recipe first signs and verifies the fixed private Mac build.
    // Linux must never announce readiness or see the opening.
    assert!(root.join(".reserved-vm").is_file() && !root.join(".git").exists());
    let worker = if cfg!(target_os = "macos") {
        root.join("InlineStudy.app/Contents/MacOS/script-worker")
    } else {
        root.join("target/release/inline-page")
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut owner = Owner(
        Command::new(worker)
            .args(args)
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    if cfg!(target_os = "macos") {
        owner.confirm(&root, deadline);
    }
    let stdin = owner.0.stdin.take().unwrap();
    let stdout = owner.0.stdout.take().unwrap();
    let mut stderr = owner.0.stderr.take().unwrap();
    let (tx, rx) = mpsc::sync_channel(1);
    let io = thread::spawn(move || {
        let received = exchange(page, point, stdout, stdin);
        assert_eq!(stderr.read(&mut [0]).unwrap(), 0, "unexpected diagnostic");
        let _ = tx.send(received);
    });
    let result = rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .expect("handoff failed");
    io.join().unwrap();
    let status = owner.status(deadline);
    match (point, result) {
        (Point::Refusal, ResultFrame::NoReady) => assert_eq!(status.code(), Some(20)),
        (Point::BeforeSend, ResultFrame::Withheld) => assert_eq!(status.code(), Some(18)),
        (Point::BeforeRelease, ResultFrame::Received(b, frame)) => {
            assert!(status.success());
            assert!(frame.release(&b, status).is_none());
        }
        (Point::Success(color), ResultFrame::Received(b, frame)) => {
            check_pixels(frame.release(&b, status).unwrap(), color)
        }
        _ => panic!("unexpected delivery phase"),
    }
}
