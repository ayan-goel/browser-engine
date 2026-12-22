#[path = "../../../resources/tests/support/decoded.rs"]
pub(super) mod decoded;

use super::contract::{Contract, TOTAL};
use super::wire::Id;
use super::{Error, serve};
use crate::Outcome;
use resources::broker::BrokerError;
use resources::{HttpError, StaticError, Subresource::Image, Url};

#[test]
fn http_budgets_are_terminal_and_distinct_from_invalid_framing() {
    use HttpError::*;
    for (cause, expected) in [
        (BodyLimit, Error::Limit),
        (DecodedLimit, Error::Limit),
        (DocumentLimit, Error::Limit),
        (FieldLimit, Error::Limit),
        (MetadataLimit, Error::Limit),
        (Cancelled, Error::Cancelled),
        (InvalidEncoding, Error::Protocol),
        (Surplus, Error::Protocol),
    ] {
        let failure = BrokerError::Response(StaticError::Framing(cause));
        let error = Error::from(crate::Error::Broker(failure));
        let error = Contract::Fixture.report(false, error);
        assert_eq!(error, expected, "{cause:?}");
        assert!(!error.local());
    }
}

#[test]
fn decoded_image_limit_returns_no_bytes_and_stops_before_next_request() {
    let url = Url::parse("https://fixture.test/page").unwrap();
    let doc = Id::first(Contract::Fixture, 7, 11).unwrap();
    let image = doc.next().unwrap();
    let next = image.next().unwrap();
    let mut requests = vec![];
    doc.write_request(&mut requests, None, url.as_str())
        .unwrap();
    image
        .write_request(&mut requests, Some(Image), "large.png")
        .unwrap();
    next.write_request(&mut requests, Some(Image), "late.png")
        .unwrap();
    let mut input = &requests[..];
    let mut output = vec![];
    let page_body = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 1\r\n\r\nx";
    let payload = decoded::zeros(decoded::DECODED + 1);
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Encoding: deflate\r\n\
         Content-Length: {}\r\n\r\n",
        payload.len()
    );
    serve(7, 11, &mut input, &mut output, |broker, work, _| {
        let ticket = work.ticket;
        broker
            .pin(ticket, &["93.184.216.34".parse().unwrap()])
            .unwrap();
        let result = if work.kind.is_none() {
            broker.push(ticket, page_body).unwrap();
            broker.finish(ticket).map_err(Into::into)
        } else {
            assert_eq!(work.url.request_target(), "/large.png");
            broker.push(ticket, head.as_bytes()).unwrap();
            let cause = broker.push(ticket, &payload).unwrap_err();
            // Force the HTTP decoder boundary, not the much smaller IPC
            // ceiling that applies only after a complete response.
            assert_eq!(
                cause,
                BrokerError::Response(StaticError::Framing(HttpError::DecodedLimit))
            );
            assert_eq!(
                broker.decoded_bytes(ticket.request().document()).unwrap(),
                decoded::DECODED + 1
            );
            assert_eq!(broker.check_pinned(ticket), Err(BrokerError::Stale));
            Err(cause.into())
        };
        Outcome {
            result,
            other_timeouts: vec![],
        }
    })
    .unwrap();
    assert_eq!(next.read_request(input).unwrap().1, "late.png");
    let mut replies = &output[..];
    let page = doc
        .read_reply(&mut replies, None, TOTAL, url.origin())
        .unwrap();
    assert_eq!(page.body, b"x");
    assert_eq!(replies.len(), 32);
    assert_eq!(
        image
            .read_reply(&mut replies, Some(Image), TOTAL - 1, url.origin())
            .err(),
        Some(Error::Limit)
    );
    assert!(replies.is_empty());
}
