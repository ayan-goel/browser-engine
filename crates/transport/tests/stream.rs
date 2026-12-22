#[path = "../../tls/tests/support/mod.rs"]
mod support;

use resources::{
    Url,
    broker::{Broker, Completion, Intent},
};
use std::io::{Read, Write};
use support::Peer;
use transport::{Error, Exchange};

fn setup(peer: &mut Peer) -> (Broker, Exchange) {
    let mut broker = Broker::default();
    let url = Url::parse("https://fixture.test/body").unwrap();
    broker.navigate(None, Intent::Controlled, url).unwrap();
    let ticket = broker.dispatch().unwrap().ticket;
    let (exchange, hello) = Exchange::start(
        &mut broker,
        ticket,
        &["93.184.216.34".parse().unwrap()],
        &peer.root,
    )
    .unwrap();
    peer.deliver(&hello);
    (broker, exchange)
}

#[test]
fn arbitrary_transport_reads_cross_record_and_http_boundaries() {
    for stride in [1, 4, 5, 7, 251, 8192] {
        let mut peer = Peer::new(false, true);
        let (mut broker, mut exchange) = setup(&mut peer);
        let input = peer.outgoing().concat();
        for part in input.chunks(stride) {
            peer.deliver(&exchange.feed(&mut broker, part).unwrap());
        }
        let mut bytes = [0; 1024];
        let size = peer.server.reader().read(&mut bytes).unwrap();
        assert!(bytes[..size].starts_with(b"GET /body HTTP/1.1\r\n"));
        let body = include_bytes!("../../../tests/fixtures/guide.html");
        write!(peer.server.writer(),"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n",body.len()).unwrap();
        peer.server.writer().write_all(body).unwrap();
        peer.server.writer().write_all(b"\r\n0\r\n\r\n").unwrap();
        peer.server.send_close_notify();
        let response = peer.outgoing().concat();
        for part in response.chunks(stride) {
            peer.deliver(&exchange.feed(&mut broker, part).unwrap());
        }
        let Completion::Loaded(resource) = exchange.eof(&mut broker).unwrap() else {
            panic!("missing document")
        };
        assert_eq!(resource.body, body);
    }
}

#[test]
fn bad_header_ends_the_ticket_without_waiting_for_a_body() {
    let mut peer = Peer::new(false, true);
    let (mut broker, mut exchange) = setup(&mut peer);
    assert_eq!(exchange.feed(&mut broker, &[22, 3, 3, 0xff]).unwrap(), []);
    assert_eq!(
        exchange.feed(&mut broker, &[0xff]),
        Err(Error::Tls(tls::Error::Length))
    );
    assert_eq!(exchange.feed(&mut broker, &[22]), Err(Error::Closed));
    // The test peer remains usable independently of the rejected client.
    assert!(Peer::new(false, true).connect(support::NAME).is_ok());
}

#[test]
fn reject_unsolicited_bytes_and_partial_eof() {
    let mut peer = Peer::new(false, true);
    let (mut broker, mut exchange) = setup(&mut peer);
    let mut data = peer.outgoing().concat();
    data.push(23);
    assert_eq!(
        exchange.feed(&mut broker, &data),
        Err(Error::Tls(tls::Error::Unexpected))
    );
    let mut peer = Peer::new(false, true);
    let (mut broker, mut exchange) = setup(&mut peer);
    let data = peer.outgoing().concat();
    assert!(
        exchange
            .feed(&mut broker, &data[..data.len() - 1])
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        exchange.eof(&mut broker),
        Err(Error::Tls(tls::Error::Truncated))
    ));
}
