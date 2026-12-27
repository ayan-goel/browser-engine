//! Test-only owner of a single child. The independent deadline covers
//! both directions of the pipe even when the worker stops reading.
use super::{Destination, Page, check_pixels};
use crate::{handoff::incoming::PendingFrame, wire::HEADER};
use std::{
    io::Read,
    os::fd::OwnedFd,
    os::unix::process::ExitStatusExt,
    process::{ChildStdin, ChildStdout, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) enum Point {
    Refusal,
    BeforeSend,
    DuringSend,
    DuringReply,
    BeforeRelease,
    Success([u8; 4]),
}

#[path = "receipt.rs"]
mod receipt;
use receipt::Owner;

enum ResultFrame {
    NoReady,
    Withheld,
    Stopped,
    Received(resources::broker::Broker, PendingFrame),
}

fn exchange(
    mut page: Page,
    point: Point,
    mut stdout: ChildStdout,
    mut stdin: ChildStdin,
    stop: mpsc::SyncSender<OwnedFd>,
    deadline: Instant,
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
    if matches!(point, Point::DuringSend) {
        let mut cut = None;
        let awaiting = page
            .offer
            .send_while(&page.broker, &ready, &mut stdin, |sent| {
                if sent >= HEADER + 4096 {
                    cut = Some(sent);
                    return false;
                }
                Instant::now() < deadline
            });
        assert_eq!(cut, Some(HEADER + 4096));
        assert!(awaiting.is_none());
        page.broker.close(page.id).unwrap();
        // Keep the request open until the owner stops the worker. A
        // normal exit on truncated EOF would not exercise forced stop.
        stop.send(stdin.into()).unwrap();
        assert_eq!(stdout.read(&mut [0]).unwrap(), 0);
        return ResultFrame::Stopped;
    }
    // Passing ownership of stdin closes the request before the reply read.
    let awaiting = page
        .offer
        .send_while(&page.broker, &ready, stdin, |_| Instant::now() < deadline)
        .unwrap();
    if matches!(point, Point::DuringReply) {
        let mut cut = None;
        let frame = awaiting.read_while(&mut stdout, |received| {
            if received >= HEADER + 65536 {
                cut = Some(received);
                return false;
            }
            Instant::now() < deadline
        });
        assert_eq!(cut, Some(HEADER + 65536));
        assert!(frame.is_none());
        page.broker.close(page.id).unwrap();
        // Retain the read end until the measured wait. Closing it here
        // could make the writer exit on a broken pipe before Stop.
        stop.send(stdout.into()).unwrap();
        return ResultFrame::Stopped;
    }
    let frame = awaiting
        .read_while(stdout, |_| Instant::now() < deadline)
        .unwrap();
    if matches!(point, Point::BeforeRelease) {
        page.broker.close(page.id).unwrap();
    }
    ResultFrame::Received(page.broker, frame)
}

pub(super) fn exercise((target, page): (Destination, Page), point: Point) {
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
    let mut owner = Owner::new(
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
    let stdin = owner.child().stdin.take().unwrap();
    let stdout = owner.child().stdout.take().unwrap();
    let mut stderr = owner.child().stderr.take().unwrap();
    let (tx, rx) = mpsc::sync_channel(1);
    let (stop, partial) = mpsc::sync_channel(1);
    let io = thread::spawn(move || {
        let received = exchange(page, point, stdout, stdin, stop, deadline);
        assert_eq!(stderr.read(&mut [0]).unwrap(), 0, "unexpected diagnostic");
        let _ = tx.send(received);
    });
    let held = matches!(point, Point::DuringSend | Point::DuringReply).then(|| {
        let pipe = partial
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("missing partial transfer");
        owner.child().kill().unwrap();
        pipe
    });
    let result = rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .expect("handoff failed");
    io.join().unwrap();
    let status = owner.measured_status(deadline);
    drop(held);
    match (point, result) {
        (Point::DuringSend | Point::DuringReply, ResultFrame::Stopped) => {
            assert_eq!(status.signal(), Some(libc::SIGKILL))
        }
        (Point::Refusal, ResultFrame::NoReady) => assert_eq!(status.code(), Some(20)),
        (Point::BeforeSend, ResultFrame::Withheld) => assert_eq!(status.code(), Some(18)),
        (Point::BeforeRelease, ResultFrame::Received(b, frame)) => {
            assert!(status.success());
            assert!(frame.release(&b, target, status).is_none());
        }
        (Point::Success(color), ResultFrame::Received(b, frame)) => {
            check_pixels(frame.release(&b, target, status).unwrap(), color)
        }
        _ => panic!("unexpected delivery phase"),
    }
}
