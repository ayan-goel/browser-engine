#[path = "../../tls/tests/support/mod.rs"]
mod support;

use resources::Url;
use resources::broker::{Broker, BrokerError, Completion, Intent};
use std::io::{Read, Write};
use std::time::Duration;
use support::{NAME, Peer, Profile};
use transport::{Error, Exchange};

fn start(path: &str, peer: &mut Peer) -> (Broker, Exchange) {
    let mut broker = Broker::default();
    let url = Url::parse(&format!("https://{NAME}{path}")).unwrap();
    broker.navigate(None, Intent::Controlled, url).unwrap();
    let ticket = broker.dispatch().unwrap().ticket;
    let (channel, hello) = Exchange::start(
        &mut broker,
        ticket,
        &["93.184.216.34".parse().unwrap()],
        &peer.root,
    )
    .unwrap();
    assert_eq!(channel.peer().to_string(), "93.184.216.34:443");
    peer.deliver(&hello);
    (broker, channel)
}

fn request(broker: &mut Broker, channel: &mut Exchange, peer: &mut Peer) -> String {
    for record in peer.outgoing() {
        let send = channel.feed(broker, &record).unwrap();
        peer.deliver(&send);
    }
    assert!(!peer.server.is_handshaking());
    let mut data = [0; 1024];
    let n = peer.server.reader().read(&mut data).unwrap();
    String::from_utf8(data[..n].to_vec()).unwrap()
}

#[test]
fn authenticated_response_is_released_once_after_close() {
    let mut peer = Peer::new(false, true);
    let (mut broker, mut channel) = start("/read?article=3#section", &mut peer);
    assert_eq!(
        request(&mut broker, &mut channel, &mut peer),
        "GET /read?article=3 HTTP/1.1\r\nHost: fixture.test\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
    );
    let body = include_bytes!("../../../tests/fixtures/color.html");
    write!(
        peer.server.writer(),
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .unwrap();
    peer.server.writer().write_all(body).unwrap();
    peer.server.send_close_notify();
    let records = peer.outgoing();
    assert!(records.len() > 2);
    for part in records {
        let response = channel.feed(&mut broker, &part).unwrap();
        peer.deliver(&response);
    }
    let Completion::Loaded(resource) = channel.eof(&mut broker).unwrap() else {
        panic!("Expected a document")
    };
    assert_eq!(resource.body, body);
}

#[test]
fn a_whole_message_needs_no_goodbye_and_ignores_what_follows() {
    // Servers reset, close bare or keep the socket open after the last byte.
    let mut peer = Peer::new(false, true);
    let (mut broker, mut channel) = start("/", &mut peer);
    request(&mut broker, &mut channel, &mut peer);
    peer.server
        .writer()
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 1\r\n\r\n")
        .unwrap();
    for part in peer.outgoing() {
        channel.feed(&mut broker, &part).unwrap();
        assert!(!channel.ended());
    }
    peer.server.writer().write_all(b"a").unwrap();
    for part in peer.outgoing() {
        channel.feed(&mut broker, &part).unwrap();
    }
    assert!(channel.ended());
    assert_eq!(channel.feed(&mut broker, b"junk"), Ok(vec![]));
    let Completion::Loaded(page) = channel.eof(&mut broker).unwrap() else {
        panic!("Expected a document")
    };
    assert_eq!(page.body, b"a");
}

#[test]
fn a_response_cannot_arrive_before_its_request() {
    let mut peer = Peer::configured(Profile {
        half_rtt: true,
        ..Profile::default()
    });
    let (mut broker, mut channel) = start("/", &mut peer);
    peer.server
        .writer()
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 0\r\n\r\n")
        .unwrap();
    // One read can hold the server's flight and whatever followed it.
    let flight = peer.outgoing().concat();
    assert_eq!(
        channel.feed(&mut broker, &flight),
        Err(Error::Tls(tls::Error::Unexpected))
    );
}

#[test]
fn a_timed_out_handshake_cannot_send_a_get() {
    let mut peer = Peer::new(false, true);
    let (mut broker, mut channel) = start("/", &mut peer);
    assert_eq!(broker.advance(Duration::from_secs(11)).unwrap().len(), 1);
    let server = peer.outgoing();
    assert_eq!(
        channel.feed(&mut broker, &server[0]),
        Err(Error::Broker(BrokerError::Stale))
    );
}

#[test]
fn wrong_identity_and_incomplete_tls_never_release_a_document() {
    let mut peer = Peer::new(false, true);
    assert!(peer.connect("another.test").is_err());
    let mut peer = Peer::new(false, true);
    let (mut broker, mut channel) = start("/", &mut peer);
    request(&mut broker, &mut channel, &mut peer);
    peer.server
        .writer()
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\na")
        .unwrap();
    for part in peer.outgoing() {
        channel.feed(&mut broker, &part).unwrap();
    }
    assert!(matches!(
        channel.eof(&mut broker),
        Err(Error::Tls(tls::Error::Truncated))
    ));
}

#[test]
fn untrusted_peer_never_receives_an_application_request() {
    let mut server = Peer::new(false, true);
    let wrong = Peer::new(false, true);
    let mut broker = Broker::default();
    let id = broker
        .navigate(
            None,
            Intent::Controlled,
            Url::parse("https://fixture.test/").unwrap(),
        )
        .unwrap();
    let ticket = broker.dispatch().unwrap().ticket;
    let (mut channel, hello) = Exchange::start(
        &mut broker,
        ticket,
        &["93.184.216.34".parse().unwrap()],
        &wrong.root,
    )
    .unwrap();
    server.deliver(&hello);
    let result = server.outgoing().into_iter().try_for_each(|r| {
        let output = channel.feed(&mut broker, &r)?;
        assert!(output.is_empty());
        Ok(())
    });
    assert_eq!(result, Err(Error::Tls(tls::Error::Certificate)));
    assert_eq!(broker.decoded_bytes(id.document()), Err(BrokerError::Stale));
    assert_eq!(channel.feed(&mut broker, &[]), Err(Error::Closed));
}

#[test]
fn cancellation_ends_the_hop_before_delivery() {
    let mut peer = Peer::new(false, true);
    let (mut broker, channel) = start("/", &mut peer);
    channel.cancel(&mut broker).unwrap();
    assert!(broker.dispatch().is_none());
    let mut peer = Peer::new(false, true);
    let (mut broker, mut channel) = start("/", &mut peer);
    request(&mut broker, &mut channel, &mut peer);
    peer.server
        .writer()
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\na")
        .unwrap();
    peer.server.send_close_notify();
    for part in peer.outgoing() {
        channel.feed(&mut broker, &part).unwrap();
    }
    assert_eq!(channel.feed(&mut broker, &[1]), Err(Error::Closed));
    assert!(matches!(
        channel.eof(&mut broker),
        Err(Error::Broker(BrokerError::Stale))
    ));
}

#[test]
fn encrypted_hints_never_request_a_preload_or_replace_the_final_message() {
    let mut peer = Peer::new(false, true);
    let mut broker = Broker::public();
    let url = Url::parse(&format!("https://{NAME}/page")).unwrap();
    let id = broker.navigate(None, Intent::Live, url).unwrap();
    let ticket = broker.dispatch().unwrap().ticket;
    let (mut channel, hello) = Exchange::start(
        &mut broker,
        ticket,
        &["93.184.216.34".parse().unwrap()],
        &peer.root,
    )
    .unwrap();
    peer.deliver(&hello);
    assert!(request(&mut broker, &mut channel, &mut peer).starts_with("GET /page HTTP/1.1\r\n"));
    // A hint can straddle records, and its terminating line can share
    // a record with the next status line. Neither is a response boundary.
    for bytes in [
        b"HTTP/1.1 103 Early Hints\r\nLink: </style".as_slice(),
        b".css>; rel=preload\r\n\r\nHTTP/1.1 200 OK\r\n",
        b"Content-Type: text/html\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
    ] {
        peer.server.writer().write_all(bytes).unwrap();
        for record in peer.outgoing() {
            // Only the final message earns a goodbye.
            let sent = channel.feed(&mut broker, &record).unwrap();
            assert_eq!(sent.is_empty(), !channel.ended());
        }
        assert!(broker.dispatch().is_none());
    }
    assert_eq!(broker.decoded_bytes(id.document()), Ok(2));
    let Completion::Loaded(result) = channel.eof(&mut broker).unwrap() else {
        panic!("expected final page");
    };
    assert_eq!(result.body, b"ok");
    assert!(broker.dispatch().is_none());
}
