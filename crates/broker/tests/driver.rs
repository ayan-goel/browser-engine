mod support;

use broker::Error;
use resources::broker::{BrokerError, Completion};
use std::io::ErrorKind;
use support::{Fault, Peer, Run};

#[path = "driver/lifecycle.rs"]
mod lifecycle;

#[test]
fn short_writes_and_fragmented_reads_reach_the_pinned_peer() {
    let mut run = Run::new();
    run.io.stride = 1;
    let Completion::Loaded(resource) = run.drive().result.unwrap() else {
        panic!("Expected content");
    };
    assert_eq!(resource.body, b"ok");
    assert_eq!(run.io.resolver_calls, 1);
    assert_eq!(run.io.questions, [1, 28]);
    assert_eq!(run.io.connections, ["93.184.216.34:8443".parse().unwrap()]);
    assert_eq!(run.io.server_name.as_deref(), Some("fixture.test"));
    assert_eq!(
        run.io.request,
        b"GET /read?q=3 HTTP/1.1\r\nHost: fixture.test:8443\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
    );
    assert!(run.io.closed);
}

#[test]
fn denied_second_family_never_opens_a_stream() {
    let mut run = Run::new();
    run.io.v6 = std::net::Ipv6Addr::LOCALHOST.octets().to_vec();
    assert!(matches!(
        run.drive().result,
        Err(Error::Broker(BrokerError::Dns(
            resources::dns::Error::Request(_)
        )))
    ));
    assert!(run.io.connections.is_empty());
    run.assert_retired();
}

#[test]
fn udp_failures_stop_before_tcp_and_never_retry() {
    for (fault, expected) in [
        (Fault::WrongResolver, Error::PeerMismatch),
        (Fault::WrongSource, Error::PeerMismatch),
        (Fault::ShortDatagram, Error::DatagramSize),
        (Fault::Stall, Error::Io(ErrorKind::TimedOut)),
        (
            Fault::WrongId,
            Error::Broker(BrokerError::Dns(resources::dns::Error::Mismatch)),
        ),
    ] {
        let mut run = Run::new();
        run.io.fault = fault;
        assert_eq!(run.drive().result.unwrap_err(), expected);
        assert_eq!(run.io.resolver_calls, 1);
        assert!(run.io.connections.is_empty());
        run.assert_retired();
    }
}

#[test]
fn wrong_port_gets_no_hello_and_zero_write_is_terminal() {
    for (fault, expected, writes) in [
        (Fault::WrongPeer, Error::PeerMismatch, 0),
        (Fault::NoProgress, Error::Io(ErrorKind::WriteZero), 1),
    ] {
        let mut run = Run::new();
        run.io.fault = fault;
        assert_eq!(run.drive().result.unwrap_err(), expected);
        assert_eq!(run.io.writes, writes);
        assert!(run.io.stream_dropped);
        run.assert_retired();
    }
}

#[test]
fn root_is_explicit_and_an_untrusted_server_never_sees_a_get() {
    let mut run = Run::new();
    let mut unrelated = Peer::new(false, true);
    // Establish that this DER authenticates its own fixture before proving
    // it cannot authenticate another server with precisely the same name.
    unrelated.connect("fixture.test").unwrap();
    run.root = unrelated.root;
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Exchange(transport::Error::Tls(tls::Error::Certificate))
    );
    assert!(run.io.request.is_empty());
    run.assert_retired();

    let mut run = Run::new();
    run.root.clear();
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Exchange(transport::Error::Tls(tls::Error::Certificate))
    );
    assert!(run.io.connections.is_empty());
    run.assert_retired();
}

#[test]
fn default_driver_never_accepts_fixture_trust_or_retries() {
    let mut run = Run::new();
    let stop = run.io.stop.clone();
    let controls = broker::Controls {
        resolver: "192.0.2.1:53".parse().unwrap(),
        ids: run.ids,
        elapsed: &std::time::Duration::default,
        cancelled: &stop,
    };
    // The same synthetic chain is usable with its private root. Even when
    // the name matches, the ordinary driver must not fall back to that root.
    let outcome = broker::drive(&mut run.broker, run.ticket, controls, &mut run.io);
    assert_eq!(
        outcome.result.unwrap_err(),
        Error::Exchange(transport::Error::Tls(tls::Error::Certificate))
    );
    assert!(outcome.other_timeouts.is_empty());
    assert_eq!(run.io.questions, [1, 28]);
    assert_eq!(run.io.connections, ["93.184.216.34:8443".parse().unwrap()]);
    assert_eq!(run.io.server_name.as_deref(), Some("fixture.test"));
    assert_eq!(run.io.writes, 1);
    assert!(run.io.request.is_empty());
    assert!(run.io.stream_dropped);
    run.assert_retired();
}

#[test]
fn a_cut_message_never_commits_and_a_whole_one_needs_no_goodbye() {
    let mut run = Run::new();
    run.io.fault = Fault::Truncate;
    assert!(run.drive().result.is_ok());
    let mut run = Run::new();
    run.io.fault = Fault::Truncate;
    run.io.response.pop();
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Exchange(transport::Error::Tls(tls::Error::Truncated))
    );
    assert!(!run.io.request.is_empty());
    run.assert_retired();
}

#[test]
fn large_datagrams_are_never_silently_shortened() {
    for n in [0, 4095, 4096, 4097, 5000] {
        let mut run = Run::new();
        run.io.fault = Fault::PacketSize(n);
        let error = run.drive().result.unwrap_err();
        if matches!(n, 4095 | 4096) {
            // The in-budget packet must reach the parser with its padding.
            assert_eq!(
                error,
                Error::Broker(BrokerError::Dns(resources::dns::Error::TrailingData))
            );
        } else {
            assert_eq!(error, Error::DatagramSize);
        }
        assert!(run.io.connections.is_empty());
        run.assert_retired();
    }
}

#[test]
fn static_policy_remains_mandatory_after_tls_closure() {
    let mut run = Run::new();
    run.io.response = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nSet-Cookie: x=y\r\nContent-Length: 0\r\n\r\n".to_vec();
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Broker(BrokerError::Response(resources::StaticError::Policy))
    );
    assert!(run.io.closed);
    run.assert_retired();
}

#[test]
fn stalled_tcp_read_fails_once_and_releases_the_stream() {
    let mut run = Run::new();
    run.io.fault = Fault::StallTcp;
    assert_eq!(
        run.drive().result.unwrap_err(),
        Error::Io(ErrorKind::TimedOut)
    );
    assert_eq!(run.io.connections.len(), 1);
    assert!(run.io.stream_dropped);
    assert!(run.io.request.is_empty());
    run.assert_retired();
}

#[test]
fn refused_plans_do_no_io() {
    for (ids, address, expected) in [
        (
            [1, 1],
            "https://fixture.test/",
            resources::dns::Error::DuplicateId,
        ),
        (
            [1, 2],
            "https://93.184.216.34/",
            resources::dns::Error::Literal,
        ),
    ] {
        let mut run = Run::new();
        run.ids = ids;
        run.broker
            .navigate(
                Some(run.ticket.request().document()),
                resources::broker::Intent::Controlled,
                resources::Url::parse(address).unwrap(),
            )
            .unwrap();
        run.ticket = run.broker.dispatch().unwrap().ticket;
        assert_eq!(
            run.drive().result.unwrap_err(),
            Error::Broker(BrokerError::Dns(expected))
        );
        assert_eq!(run.io.resolver_calls, 0);
        assert!(run.io.connections.is_empty());
        run.assert_retired();
    }
}
