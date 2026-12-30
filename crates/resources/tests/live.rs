//! Public scheduling with supplied answers and bytes. No lookup or socket.
use resources::broker::{Broker, BrokerError, Completion, Dispatch, Intent, Ticket};
use resources::{Delivery, RequestError, Subresource, Url, UrlError};
use std::net::IpAddr;
use std::time::Duration;

const PAGE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 1\r\n\r\nx";
const SHEET: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 0\r\n\r\n";
const PICTURE: &[u8] =
    b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 6\r\n\r\nGIF89a";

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
    // Files commonly live on a second host. Each is its own hop, and its
    // redirects may leave that host again but never leave public HTTPS.
    for (foreign, host) in [
        ("//cdn.example.net/a.css", "cdn.example.net"),
        ("http://www.example.org/a.css", "www.example.org"),
    ] {
        broker
            .enqueue(document, Subresource::Style, foreign)
            .unwrap();
        let work = broker.dispatch().unwrap();
        assert_eq!(broker.unresolved_host(work.ticket), Ok(host));
        let away = b"HTTP/1.1 302 Found\r\nLocation: https://b.example.com/a.css\r\nContent-Length: 0\r\n\r\n";
        reply(&mut broker, work.ticket, away).unwrap();
        let work = broker.dispatch().unwrap();
        assert_eq!(broker.unresolved_host(work.ticket), Ok("b.example.com"));
        assert!(reply(&mut broker, work.ticket, SHEET).is_ok());
    }
    for (foreign, error) in [
        (
            "https://10.0.0.1/a.css",
            RequestError::Url(UrlError::ForbiddenAddress),
        ),
        ("https://93.184.216.34/a.css", RequestError::LiteralHost),
        ("https://a.test:25/a.css", RequestError::BlockedPort),
        (
            "ftp://a.test/a.css",
            RequestError::Url(UrlError::UnsupportedScheme),
        ),
    ] {
        assert_eq!(
            broker.enqueue(document, Subresource::Style, foreign),
            Err(BrokerError::Request(error))
        );
    }
    assert!(broker.dispatch().is_none());
}

#[test]
fn a_document_that_moves_to_another_origin_ends_instead_of_following() {
    let mut broker = Broker::public();
    for (location, moved) in [
        ("https://www.example.org/", Some("https://www.example.org/")),
        (
            "http://example.net/x?y=1",
            Some("https://example.net/x?y=1"),
        ),
        (
            "https://example.org:8443/",
            Some("https://example.org:8443/"),
        ),
        ("http://example.org/same", None),
    ] {
        let work = open(&mut broker, "https://example.org/");
        let wire =
            format!("HTTP/1.1 301 Moved\r\nLocation: {location}\r\nContent-Length: 0\r\n\r\n");
        let result = reply(&mut broker, work.ticket, wire.as_bytes()).unwrap();
        let document = work.ticket.request().document();
        match (result, moved) {
            (Completion::Moved(url), Some(expected)) => {
                assert_eq!(url.as_str(), expected);
                assert!(broker.dispatch().is_none());
                assert_eq!(broker.style_blocks(document), Err(BrokerError::Stale));
            }
            (Completion::Redirect(url), None) => {
                assert_eq!(url.as_str(), "https://example.org/same");
                assert_eq!(broker.dispatch().unwrap().url, url);
                broker.close(document).unwrap();
            }
            _ => panic!("{location}"),
        }
    }
    let work = open(&mut broker, "https://example.org/");
    let inside =
        b"HTTP/1.1 302 Found\r\nLocation: https://192.168.0.1/\r\nContent-Length: 0\r\n\r\n";
    assert!(reply(&mut broker, work.ticket, inside).is_err());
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

#[test]
fn a_part_gets_less_time_than_the_page_that_waits_for_it() {
    let ms = Duration::from_millis;
    let mut broker = Broker::public();
    let work = open(&mut broker, "https://example.org/");
    let document = work.ticket.request().document();
    reply(&mut broker, work.ticket, PAGE).unwrap();
    broker
        .enqueue(document, Subresource::Image, "a.png")
        .unwrap();
    let work = broker.dispatch().unwrap();
    assert_eq!(broker.remaining(work.ticket), Ok(ms(5_000)));
    broker.pin(work.ticket, &public()).unwrap();
    let head = b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 9\r\n\r\n";
    broker.push(work.ticket, head).unwrap();
    assert!(broker.advance(ms(10_000)).unwrap().is_empty());
    let failures = broker.advance(ms(10_001)).unwrap();
    assert_eq!(failures[0].error, BrokerError::TotalTimeout);
    // The page itself is untouched and may still ask for something else.
    broker
        .enqueue(document, Subresource::Image, "b.png")
        .unwrap();
}
