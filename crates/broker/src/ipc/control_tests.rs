use super::contract::{Contract, TOTAL};
use super::wire::Id;
use super::{Error, Url, serve, worker::Worker};
use crate::Outcome;
use resources::Subresource::Image;
use resources::broker::BrokerError;
use std::io::{ErrorKind, Read};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const HTML: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 0\r\n\r\n";
const PAGE: &str = "https://fixture.test/color.html";

#[test]
fn every_timeout_stops_the_child_before_a_queued_followup() {
    let doc = Id::first(Contract::Fixture, 7, 11).unwrap();
    let image = doc.next().unwrap();
    for delay in [0, 11, 31] {
        let mut requests = vec![];
        doc.write_request(&mut requests, None, PAGE).unwrap();
        image
            .write_request(&mut requests, Some(Image), "stall.png")
            .unwrap();
        image
            .next()
            .unwrap()
            .write_request(&mut requests, Some(Image), "late.png")
            .unwrap();
        let mut input = &requests[..];
        let mut output = vec![];
        serve(7, 11, &mut input, &mut output, |broker, work, start| {
            let ticket = work.ticket;
            let result = if work.kind.is_none() {
                broker
                    .pin(ticket, &["93.184.216.34".parse().unwrap()])
                    .unwrap();
                broker.push(ticket, HTML).unwrap();
                broker.finish(ticket).map_err(Into::into)
            } else if delay == 0 {
                broker.transport_failed(ticket).unwrap();
                Err(crate::Error::Io(ErrorKind::TimedOut))
            } else {
                // Advance only the broker clock to distinguish header and
                // total expiry without waiting on the pipe watchdog.
                let now = start.elapsed() + Duration::from_secs(delay);
                let failures = broker.advance(now).unwrap();
                let expected = if delay == 11 {
                    BrokerError::HeaderTimeout
                } else {
                    BrokerError::TotalTimeout
                };
                assert_eq!(failures[0].error, expected);
                Err(expected.into())
            };
            Outcome {
                result,
                other_timeouts: vec![],
            }
        })
        .unwrap();
        assert_eq!(
            image.next().unwrap().read_request(input).unwrap().1,
            "late.png"
        );
        let mut replies = &output[..];
        let initial = Url::parse(PAGE).unwrap();
        doc.read_reply(&mut replies, None, TOTAL, initial.origin())
            .unwrap();
        assert_eq!(
            image
                .read_reply(&mut replies, Some(Image), TOTAL, initial.origin())
                .err(),
            Some(Error::Timeout)
        );
        assert!(replies.is_empty());
    }
}

#[test]
fn stop_during_blocked_control_read_reaps_child() {
    // A fixed shell builtin acknowledges the first header on a separate
    // pipe, then waits without a descendant or a reply. Tab 10 supplies
    // the newline for read. Stop cannot race ahead of the request.
    let (reader, input) = std::io::pipe().unwrap();
    let (output, writer) = std::io::pipe().unwrap();
    let guard = super::launch::PIPE_OBSERVATION.lock().unwrap();
    let mut child = Command::new("/bin/sh")
        .args(["-c", "read -r header && printf x >&2 && read -r rest"])
        .env_clear()
        .stdin(reader)
        .stdout(writer)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(guard);
    let mut signal = child.stderr.take().unwrap();
    super::launch::nonblocking(&input).unwrap();
    super::launch::nonblocking(&output).unwrap();
    let worker = Worker {
        id: Id::first(Contract::Fixture, 10, 1).unwrap(),
        child: super::launch::Child {
            process: super::launch::Process::adopt(child),
            input,
            output,
        },
        remaining: TOTAL,
    };
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut byte = [0];
            signal.read_exact(&mut byte).unwrap();
            assert_eq!(byte, [b'x']);
            stop.store(true, Ordering::Release);
        });
        let mut tab = super::Tab::new(10, std::path::Path::new("/controlled")).unwrap();
        assert_eq!(
            tab.test_exchange(worker, PAGE, super::Budget::new(&stop))
                .err(),
            Some(Error::Cancelled)
        );
        assert!(!tab.occupied());
        assert_eq!(tab.fetch(1, Image, "x", &stop).err(), Some(Error::Stale));
    });
}

#[test]
fn invalid_executable_path_spends_the_generation_without_dispatch() {
    let stop = AtomicBool::new(false);
    let mut tab = super::Tab::new(1, std::path::Path::new("/synthetic\0broker")).unwrap();
    assert_eq!(
        tab.navigate(1, PAGE, &stop).err(),
        Some(Error::Io(ErrorKind::InvalidInput))
    );
    assert_eq!(tab.navigate(1, PAGE, &stop).err(), Some(Error::Stale));
    assert_eq!(
        tab.fetch(1, Image, "pattern.png", &stop).err(),
        Some(Error::Stale)
    );
    tab.close().unwrap();
}
