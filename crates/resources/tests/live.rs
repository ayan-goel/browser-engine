//! Public scheduling with supplied answers and bytes. No lookup or socket.
use resources::broker::{Broker, BrokerError, Completion, Dispatch, Intent, Ticket};
use resources::{Delivery, RequestError, Subresource, Url, UrlError};
use std::net::IpAddr;
use std::time::Duration;

const PAGE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 0\r\n\r\n";
const SHEET: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 0\r\n\r\n";
const PICTURE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 0\r\n\r\n";

fn url(input: &str) -> Url {
    Url::parse(input).unwrap()
}

fn open(broker: &mut Broker, input: &str) -> Dispatch {
    broker.navigate(None, Intent::Live, url(input)).unwrap();
    broker.dispatch().unwrap()
}

fn public() -> [IpAddr; 1] {
    ["93.184.216.34".parse().unwrap()]
}

fn reply(broker: &mut Broker, ticket: Ticket, bytes: &[u8]) -> Result<Completion, BrokerError> {
    broker.pin(ticket, &public())?;
    broker.push(ticket, bytes)?;
    broker.finish(ticket)
}

#[test]
fn each_scheduler_admits_exactly_one_kind_of_intent() {
    let page = url("https://example.org/");
    for (mut broker, admitted) in [
        (Broker::default(), Intent::Controlled),
        (Broker::public(), Intent::Live),
    ] {
        for intent in [
            Intent::Controlled,
            Intent::Live,
            Intent::Submission,
            Intent::Callback,
        ] {
            let result = broker.navigate(None, intent, page.clone());
            if intent == admitted {
                assert!(result.is_ok());
            } else {
                assert_eq!(result, Err(BrokerError::Denied));
            }
        }
    }
}

#[test]
fn private_and_numeric_destinations_never_reach_the_queue() {
    for denied in [
        "https://127.0.0.1/",
        "https://10.0.0.1/",
        "https://169.254.169.254/latest",
        "https://[::1]/",
        "https://[fd00::1]/",
        "https://printer.local/",
        "https://localhost.localhost/",
    ] {
        assert_eq!(Url::parse(denied).unwrap_err(), UrlError::ForbiddenAddress);
    }
    let mut broker = Broker::public();
    for (input, expected) in [
        ("https://93.184.216.34/", RequestError::LiteralHost),
        ("https://[2606:4700::1111]/", RequestError::LiteralHost),
        ("fixture://reader/", RequestError::NotHttps),
        ("https://example.org:25/", RequestError::BlockedPort),
    ] {
        assert_eq!(
            broker.navigate(None, Intent::Live, url(input)),
            Err(BrokerError::Request(expected))
        );
        assert!(broker.dispatch().is_none());
    }
    assert!(!Delivery::permits_public(&url("https://93.184.216.34/")));
    assert!(!Delivery::permits_public(&url("fixture://reader/")));
    assert!(Delivery::permits_public(&url("https://example.org/?q=1")));
}

#[test]
fn queries_survive_the_document_a_redirect_and_dependent_requests() {
    let mut broker = Broker::public();
    let first = open(&mut broker, "https://example.org/read?id=7&x=%20#part");
    assert_eq!(broker.unresolved_host(first.ticket).unwrap(), "example.org");
    let pinned = broker.pin(first.ticket, &public()).unwrap();
    assert!(
        pinned
            .serialize()
            .starts_with(b"GET /read?id=7&x=%20 HTTP/1.1\r\nHost: example.org\r\n")
    );
    assert_eq!(
        broker.unresolved_host(first.ticket).unwrap_err(),
        BrokerError::AlreadyPinned
    );
    let moved = b"HTTP/1.1 302 Found\r\nLocation: /new?id=7\r\nContent-Length: 0\r\n\r\n";
    broker.push(first.ticket, moved).unwrap();
    broker.finish(first.ticket).unwrap();
    let second = broker.dispatch().unwrap();
    assert_eq!(second.url.request_target(), "/new?id=7");
    assert!(reply(&mut broker, second.ticket, PAGE).is_ok());

    let document = second.ticket.request().document();
    for (kind, name, target, bytes) in [
        (Subresource::Style, "site.css?v=3", "/site.css?v=3", SHEET),
        (Subresource::Image, "/a.png?w=80", "/a.png?w=80", PICTURE),
    ] {
        broker.enqueue(document, kind, name).unwrap();
        let work = broker.dispatch().unwrap();
        assert_eq!(work.url.request_target(), target);
        assert!(reply(&mut broker, work.ticket, bytes).is_ok());
    }
    for foreign in ["//cdn.example.net/a.css", "https://www.example.org/a.css"] {
        assert_eq!(
            broker.enqueue(document, Subresource::Style, foreign),
            Err(BrokerError::Request(RequestError::OriginChange))
        );
    }
}

#[test]
fn every_hop_checks_a_complete_fresh_answer_set() {
    let moved = b"HTTP/1.1 301 Moved\r\nLocation: /b\r\nContent-Length: 0\r\n\r\n";
    for private in ["127.0.0.1", "192.168.1.1", "::1", "fe80::1"] {
        let mut broker = Broker::public();
        let first = open(&mut broker, "https://example.org/a");
        reply(&mut broker, first.ticket, moved).unwrap();
        let next = broker.dispatch().unwrap();
        // The earlier pin gives the second hop nothing, and one private
        // answer beside a public one refuses the whole set.
        let answers = [public()[0], private.parse().unwrap()];
        assert_eq!(
            broker.pin(next.ticket, &answers).unwrap_err(),
            BrokerError::Request(RequestError::Url(UrlError::ForbiddenAddress))
        );
        assert_eq!(
            broker.unresolved_host(next.ticket).unwrap_err(),
            BrokerError::Stale
        );
    }
}

#[test]
fn remaining_time_tracks_both_deadlines() {
    let ms = Duration::from_millis;
    let mut broker = Broker::public();
    let work = open(&mut broker, "https://example.org/");
    assert_eq!(broker.remaining(work.ticket), Ok(ms(10_000)));
    assert!(broker.advance(ms(9_999)).unwrap().is_empty());
    assert_eq!(broker.remaining(work.ticket), Ok(ms(1)));
    broker.pin(work.ticket, &public()).unwrap();
    let head = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 1\r\n\r\n";
    broker.push(work.ticket, head).unwrap();
    // Complete headers release the shorter limit but never the total.
    assert_eq!(broker.remaining(work.ticket), Ok(ms(20_001)));
    assert!(broker.advance(ms(30_000)).unwrap().is_empty());
    assert_eq!(broker.remaining(work.ticket), Ok(ms(0)));
    let failures = broker.advance(ms(30_001)).unwrap();
    assert_eq!(failures[0].error, BrokerError::TotalTimeout);
    assert_eq!(broker.remaining(work.ticket), Err(BrokerError::Stale));

    let mut broker = Broker::public();
    let work = open(&mut broker, "https://example.org/");
    let failures = broker.advance(ms(10_001)).unwrap();
    assert_eq!(failures[0].error, BrokerError::HeaderTimeout);
    assert_eq!(broker.remaining(work.ticket), Err(BrokerError::Stale));
}
