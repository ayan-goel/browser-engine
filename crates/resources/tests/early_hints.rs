//! Supplied HTTP bytes only. No socket is opened for the test peer.
use resources::broker::{Broker, BrokerError, Completion, Intent, Ticket};
use resources::{HttpError, ResponseDecoder, StaticError, Subresource, Url};
use std::time::Duration;

const HINT: &str =
    "HTTP/1.1 103 Early Hints\r\nLink: <https://elsewhere.test/app>; rel=preload\r\n\r\n";
const PAGE: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\nok";

fn start() -> (Broker, Ticket) {
    let mut broker = Broker::public();
    broker
        .navigate(
            None,
            Intent::Live,
            Url::parse("https://example.org/").unwrap(),
        )
        .unwrap();
    let ticket = broker.dispatch().unwrap().ticket;
    broker
        .pin(ticket, &["93.184.216.34".parse().unwrap()])
        .unwrap();
    (broker, ticket)
}

fn framed(reason: HttpError) -> BrokerError {
    BrokerError::Response(StaticError::Framing(reason))
}

#[test]
fn only_the_final_response_can_release_a_body_or_queue_work() {
    let wire = format!("{HINT}{HINT}{PAGE}");
    for split in 0..=wire.len() {
        let (mut broker, ticket) = start();
        assert_eq!(
            broker.push(ticket, &wire.as_bytes()[..split]),
            Ok(split == wire.len())
        );
        assert!(broker.dispatch().is_none());
        assert_eq!(broker.push(ticket, &wire.as_bytes()[split..]), Ok(true));
        let Completion::Loaded(page) = broker.finish(ticket).unwrap() else {
            panic!("unexpected redirect")
        };
        assert_eq!(page.body, b"ok");
        assert_eq!(page.url.as_str(), "https://example.org/");
        assert!(broker.dispatch().is_none());
    }
}

#[test]
fn no_override_of_the_final_policy() {
    let (mut broker, ticket) = start();
    let final_page = PAGE.replace(
        "200 OK",
        "200 OK\r\nContent-Security-Policy: img-src 'none'",
    );
    for b in format!("{HINT}{final_page}").bytes() {
        broker.push(ticket, &[b]).unwrap();
    }
    broker.finish(ticket).unwrap();
    assert_eq!(
        broker.enqueue(ticket.request().document(), Subresource::Image, "logo.png"),
        Err(BrokerError::Forbidden)
    );
    assert!(broker.dispatch().is_none());
}

#[test]
fn no_hint_changes_the_final_message_and_no_switch_is_accepted() {
    for line in [
        "Content-Length: 0",
        "Transfer-Encoding: chunked",
        "Content-Encoding: gzip",
        "Location: /moved",
        "Set-Cookie: id=1",
    ] {
        // An ignored field must not frame, decode or redirect what follows.
        let (mut broker, ticket) = start();
        let bytes = format!("HTTP/1.1 103 Test\r\n{line}\r\n\r\n{PAGE}");
        assert_eq!(broker.push(ticket, bytes.as_bytes()), Ok(true), "{line}");
        assert!(matches!(broker.finish(ticket), Ok(Completion::Loaded(_))));
        assert!(broker.dispatch().is_none());
    }
    for line in ["Bad name: yes", "Link: a\nLink: b", ": none"] {
        let (mut broker, ticket) = start();
        let bytes = format!("HTTP/1.1 103 Test\r\n{line}\r\n\r\n{PAGE}");
        assert!(broker.push(ticket, bytes.as_bytes()).is_err(), "{line}");
        assert_eq!(
            broker.push(ticket, PAGE.as_bytes()),
            Err(BrokerError::Stale)
        );
    }
    for code in [100, 101, 102, 104, 199] {
        let (mut broker, ticket) = start();
        assert_eq!(
            broker.push(ticket, HINT.replace("103", &code.to_string()).as_bytes()),
            Err(framed(HttpError::InvalidStatus))
        );
    }
    for mut decoder in [ResponseDecoder::new(), ResponseDecoder::security_file()] {
        assert_eq!(decoder.push(HINT.as_bytes()), Err(HttpError::InvalidStatus));
    }
}

#[test]
fn hints_cannot_reset_the_header_deadline_or_complete_a_response() {
    let (mut broker, ticket) = start();
    broker.advance(Duration::from_secs(9)).unwrap();
    assert_eq!(broker.push(ticket, HINT.as_bytes()), Ok(false));
    let failures = broker.advance(Duration::from_millis(10_001)).unwrap();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].error, BrokerError::HeaderTimeout);
    let (mut broker, ticket) = start();
    broker.push(ticket, HINT.as_bytes()).unwrap();
    assert_eq!(
        broker.finish(ticket).unwrap_err(),
        framed(HttpError::Truncated)
    );
    let (mut broker, ticket) = start();
    broker.push(ticket, HINT.as_bytes()).unwrap();
    broker.cancel(ticket.request()).unwrap();
    assert_eq!(
        broker.push(ticket, PAGE.as_bytes()),
        Err(BrokerError::Stale)
    );
}

#[test]
fn limits_are_cumulative_even_across_empty_blocks() {
    let empty = "HTTP/1.1 103 Hints\r\n\r\n";
    for count in [4, 5] {
        let (mut broker, ticket) = start();
        let result = broker.push(ticket, format!("{}{PAGE}", empty.repeat(count)).as_bytes());
        if count == 4 {
            assert_eq!(result, Ok(true))
        } else {
            assert_eq!(result, Err(framed(HttpError::InvalidStatus)))
        }
    }
    for count in [254, 255] {
        let (mut broker, ticket) = start();
        let wire = format!(
            "HTTP/1.1 103 Hints\r\n{}\r\n{PAGE}",
            "Link: </a>\r\n".repeat(count)
        );
        let result = broker.push(ticket, wire.as_bytes());
        if count == 254 {
            assert_eq!(result, Ok(true))
        } else {
            assert_eq!(result, Err(framed(HttpError::FieldLimit)))
        }
    }
    let (mut broker, ticket) = start();
    let wire = format!(
        "HTTP/1.1 103 Hints\r\nLink: {}\r\n\r\n{PAGE}",
        "x".repeat((1 << 20) - 36)
    );
    assert_eq!(
        broker.push(ticket, wire.as_bytes()),
        Err(framed(HttpError::MetadataLimit))
    );
    let (mut broker, ticket) = start();
    assert_eq!(
        broker.push(ticket, format!("{PAGE}{HINT}").as_bytes()),
        Err(framed(HttpError::Surplus))
    );
}
