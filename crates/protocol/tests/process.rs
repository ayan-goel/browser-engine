use protocol::{Error, Failure, FixtureTab, Operation, Request};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn worker() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_fixture-worker"))
}

fn id(n: u64) -> Operation {
    Operation::new(21, n, n + 10).unwrap()
}

fn request(html: &str, width: u16) -> Request {
    Request {
        html: html.as_bytes().to_vec(),
        width,
    }
}

#[test]
fn engine_parses_styles_and_wraps_the_same_fixture_at_two_widths() {
    let html = "<style>body{margin:0;line-height:24px}</style><body>one &amp; two<script>hidden</script><div hidden>secret</div>";
    let mut tab = FixtureTab::new(21, worker()).unwrap();
    tab.start(id(1), request(html, 60)).unwrap();
    tab.finish(id(1)).unwrap();
    let frame = tab.frame().unwrap();
    assert_eq!(frame.height, 48.);
    assert_eq!(frame.runs.len(), 2);
    assert_eq!(frame.runs[0].text, "one &");
    assert_eq!(frame.runs[0].width, 50.);
    assert_eq!(frame.runs[1].text, "two");
    assert_eq!(frame.runs[1].y, 24.);
    tab.start(id(2), request(html, 320)).unwrap();
    tab.finish(id(2)).unwrap();
    assert_eq!(tab.frame().unwrap().runs[0].text, "one & two");
    assert_eq!(tab.frame().unwrap().height, 24.);
}

#[test]
fn replacement_and_stop_reject_stale_actions_and_replays() {
    let mut tab = FixtureTab::new(21, worker()).unwrap();
    tab.start(id(1), request("old", 320)).unwrap();
    tab.start(id(2), request("new", 320)).unwrap();
    for stale in [
        id(1),
        id(2),
        Operation::new(22, 3, 13).unwrap(),
        Operation::new(21, 2, 13).unwrap(),
        Operation::new(21, 3, 12).unwrap(),
    ] {
        assert_eq!(
            tab.start(stale, request("wrong", 320)),
            Err(Error::Unauthorized)
        );
    }
    assert_eq!(tab.cancel(id(1)), Err(Error::Unauthorized));
    assert_eq!(tab.finish(id(1)), Err(Error::Unauthorized));
    assert!(tab.frame().is_none());
    tab.finish(id(2)).unwrap();
    assert_eq!(tab.finish(id(2)), Err(Error::Unauthorized));
    tab.start(id(3), request("cancel", 320)).unwrap();
    tab.cancel(id(3)).unwrap();
    assert_eq!(tab.finish(id(3)), Err(Error::Unauthorized));
    assert_eq!(
        tab.start(id(3), request("retry", 320)),
        Err(Error::Unauthorized)
    );
    assert_eq!(tab.frame().unwrap().runs[0].text, "new");
}

#[test]
fn engine_failures_preserve_committed_frame_and_allow_manual_recovery() {
    let mut tab = FixtureTab::new(21, worker()).unwrap();
    tab.start(id(1), request("keep", 320)).unwrap();
    tab.finish(id(1)).unwrap();
    tab.start(id(2), request(&"<div>".repeat(257), 320))
        .unwrap();
    assert_eq!(tab.finish(id(2)), Err(Error::Rejected(Failure::Document)));
    tab.start(id(3), request(&"a<br>".repeat(2000), 320))
        .unwrap();
    assert_eq!(tab.finish(id(3)), Err(Error::Rejected(Failure::Layout)));
    assert_eq!(tab.frame().unwrap().runs[0].text, "keep");
    tab.start(id(4), request("recover", 320)).unwrap();
    tab.finish(id(4)).unwrap();
    assert_eq!(tab.frame().unwrap().runs[0].text, "recover");
}

#[test]
fn worker_refuses_malformed_or_foreign_requests_without_output() {
    let mut bytes = Vec::new();
    request("one", 320).write(&mut bytes, id(1)).unwrap();
    for input in [&bytes[..31], &bytes[..], &[bytes.as_slice(), &[0]].concat()] {
        // A wrong operation is tested intact. The other two use the right
        // identity to isolate truncated headers and extra payload bytes.
        let expected = if input.len() == bytes.len() {
            id(2)
        } else {
            id(1)
        };
        let mut child = Command::new(worker())
            .args(expected.ids().map(|n| n.to_string()))
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }
}

#[test]
fn oversize_request_is_rejected_before_displacing_valid_work() {
    let mut tab = FixtureTab::new(21, worker()).unwrap();
    tab.start(id(1), request("keep", 320)).unwrap();
    assert_eq!(
        tab.start(id(2), request(&"x".repeat(16385), 320)),
        Err(Error::Limit)
    );
    tab.finish(id(1)).unwrap();
    assert_eq!(tab.frame().unwrap().runs[0].text, "keep");
}

#[test]
fn launch_failure_is_local_and_never_retries_the_operation() {
    let mut failed = FixtureTab::new(21, &worker().join("absent")).unwrap();
    let mut healthy = FixtureTab::new(22, worker()).unwrap();
    failed.start(id(1), request("first", 320)).unwrap();
    let other = Operation::new(22, 1, 11).unwrap();
    healthy.start(other, request("second", 320)).unwrap();
    assert!(matches!(failed.finish(id(1)), Err(Error::Io(_))));
    assert_eq!(
        failed.start(id(1), request("again", 320)),
        Err(Error::Unauthorized)
    );
    assert!(failed.frame().is_none());
    healthy.finish(other).unwrap();
    assert_eq!(healthy.frame().unwrap().runs[0].text, "second");
}
