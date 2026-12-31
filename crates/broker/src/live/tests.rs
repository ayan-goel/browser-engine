//! The public driver and child over loopback, with supplied answers. Names
//! and trusted certificates stay synthetic and nothing leaves this machine.
use super::*;
use crate::ipc::Error as Ipc;
use resources::broker::{BrokerError, Intent};
use resources::{RequestError, Url, UrlError};
use std::net::{Ipv4Addr, TcpListener};
use std::time::{Instant, UNIX_EPOCH};

mod child;
mod local;
mod preflight;
mod reuse;
mod trial;
use local::{answer, local};
#[path = "../../../tls/tests/support/mod.rs"]
#[expect(dead_code, reason = "The TLS suite also defines negative peers.")]
mod tls_peer;
use tls_peer::Peer;

const PUBLIC_PIN: &str = "93.184.216.34";
const GET: &[u8] = b"GET /read?q=3 HTTP/1.1\r\nHost: fixture.test\r\n\
    User-Agent: Mozilla/5.0 (Macintosh; arm64) BrowserEngine/0.1\r\n\
    Accept: text/html,application/xhtml+xml,text/plain;q=0.8,*/*;q=0.5\r\n\
    Accept-Language: en-US,en;q=0.9\r\nAccept-Encoding: gzip, deflate\r\nConnection: close\r\n\r\n";

/// One hop on a connection of its own.
fn drive(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
) -> Outcome {
    super::drive(broker, ticket, clocks, io, None)
}

fn drive_with(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
    trust: Result<tls::Trust<'_>, Error>,
) -> Outcome {
    super::drive_with(broker, ticket, clocks, io, trust, None)
}

// Inside the reviewed trust window whenever these tests run.
fn plausible() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_798_000_000)
}

fn listen() -> TcpListener {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap()
}

fn plan(broker: &mut Broker) -> Ticket {
    let url = Url::parse("https://fixture.test/read?q=3#here").unwrap();
    broker.navigate(None, Intent::Live, url).unwrap();
    broker.dispatch().unwrap().ticket
}

fn clocks<'a>(elapsed: &'a dyn Fn() -> Duration, cancelled: &'a AtomicBool) -> Clocks<'a> {
    Clocks {
        wall: plausible(),
        elapsed,
        cancelled,
    }
}

#[test]
fn one_document_crosses_real_sockets_and_public_trust_refuses_the_same_peer() {
    for public in [false, true] {
        let listener = listen();
        let mut io = local(&listener, &|| false);
        let peer = Peer::new(false, true);
        let root = peer.root.clone();
        let server = answer(listener, peer);
        let mut broker = Broker::public();
        let ticket = plan(&mut broker);
        let start = Instant::now();
        let elapsed = || start.elapsed();
        let stop = AtomicBool::new(false);
        let clocks = clocks(&elapsed, &stop);
        let outcome = if public {
            drive(&mut broker, ticket, clocks, &mut io)
        } else {
            let trust = Ok(tls::Trust::Explicit(&root));
            drive_with(&mut broker, ticket, clocks, &mut io, trust)
        };
        assert_eq!(io.lookups, ["fixture.test"]);
        assert_eq!(io.pins, ["93.184.216.34:443".parse().unwrap()]);
        let request = server.join().unwrap();
        if public {
            let error = Error::Exchange(transport::Error::Tls(tls::Error::Certificate));
            assert_eq!(outcome.result.unwrap_err(), error);
            assert!(request.is_empty());
        } else {
            let Completion::Loaded(page) = outcome.result.unwrap() else {
                panic!("Expected content");
            };
            assert_eq!(page.body, b"ok");
            assert_eq!(request, GET);
        }
    }
}

#[test]
fn an_implausible_clock_stops_before_the_lookup() {
    let listener = listen();
    for wall in [UNIX_EPOCH, plausible() + Duration::from_secs(1 << 27)] {
        let mut io = local(&listener, &|| false);
        let mut broker = Broker::public();
        let ticket = plan(&mut broker);
        let stop = AtomicBool::new(false);
        let clocks = Clocks {
            wall,
            ..clocks(&Duration::default, &stop)
        };
        let error = drive(&mut broker, ticket, clocks, &mut io)
            .result
            .unwrap_err();
        assert_eq!(
            error,
            Error::Exchange(transport::Error::Tls(tls::Error::Clock))
        );
        assert_eq!(Ipc::from(error), Ipc::Certificate);
        assert!(io.lookups.is_empty() && io.pins.is_empty());
        assert_eq!(broker.remaining(ticket), Err(BrokerError::Stale));
    }
}

#[test]
fn a_local_answer_never_becomes_a_connection() {
    let listener = listen();
    for private in ["127.0.0.1", "10.0.0.1", "::1", "fd00::1", "::ffff:7f00:1"] {
        let mut io = local(&listener, &|| false);
        io.answers.push(private.parse().unwrap());
        let mut broker = Broker::public();
        let ticket = plan(&mut broker);
        let stop = AtomicBool::new(false);
        let outcome = drive(
            &mut broker,
            ticket,
            clocks(&Duration::default, &stop),
            &mut io,
        );
        assert_eq!(
            outcome.result.unwrap_err(),
            Error::Broker(BrokerError::Request(RequestError::Url(
                UrlError::ForbiddenAddress
            )))
        );
        assert_eq!(io.lookups.len(), 1);
        assert!(io.pins.is_empty());
    }
}

#[test]
fn a_mismatched_peer_receives_no_bytes() {
    let listener = listen();
    let mut io = local(&listener, &|| false);
    io.posing = false;
    let server = answer(listener, Peer::new(false, true));
    let mut broker = Broker::public();
    let ticket = plan(&mut broker);
    let stop = AtomicBool::new(false);
    let outcome = drive(
        &mut broker,
        ticket,
        clocks(&Duration::default, &stop),
        &mut io,
    );
    assert_eq!(outcome.result.unwrap_err(), Error::PeerMismatch);
    assert_eq!(server.join().unwrap(), b"");
}

#[test]
fn a_silent_peer_meets_the_header_deadline_or_an_earlier_stop() {
    for stopping in [false, true] {
        let listener = listen();
        let start = Instant::now();
        // Begin near the ten second limit instead of sleeping towards it.
        let base = Duration::from_millis(if stopping { 0 } else { 9_700 });
        let stop = AtomicBool::new(false);
        let elapsed = || base + start.elapsed();
        let stopped = || {
            let now = stopping && start.elapsed() >= Duration::from_millis(300);
            stop.store(now, Ordering::Relaxed);
            now
        };
        let mut io = local(&listener, &stopped);
        let mut broker = Broker::public();
        let ticket = plan(&mut broker);
        let outcome = drive(&mut broker, ticket, clocks(&elapsed, &stop), &mut io);
        let error = outcome.result.unwrap_err();
        if stopping {
            assert_eq!(error, Error::Cancelled);
        } else {
            // Whichever side of the exact deadline the wake lands on, the
            // hop is over and the child reports a timeout.
            assert_eq!(Ipc::from(error), Ipc::Timeout);
        }
        let time = start.elapsed();
        assert!((300..1300).contains(&time.as_millis()), "{time:?}");
        assert_eq!(broker.remaining(ticket), Err(BrokerError::Stale));
    }
}

#[test]
fn a_failed_connection_is_reported_once_as_transport() {
    let listener = listen();
    let mut io = local(&listener, &|| false);
    drop(listener);
    let mut broker = Broker::public();
    let ticket = plan(&mut broker);
    let stop = AtomicBool::new(false);
    let outcome = drive(
        &mut broker,
        ticket,
        clocks(&Duration::default, &stop),
        &mut io,
    );
    let error = outcome.result.unwrap_err();
    assert_eq!(error, Error::Io(ErrorKind::ConnectionRefused));
    assert_eq!(Ipc::from(error), Ipc::Transport);
    assert_eq!(io.pins.len(), 1);
}
