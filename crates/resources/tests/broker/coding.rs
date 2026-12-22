use super::*;

const GZIP: &[u8] = &[
    31, 139, 8, 0, 0, 0, 0, 0, 2, 3, 75, 76, 74, 78, 196, 64, 0, 113, 187, 218, 43, 21, 0, 0, 0,
];
const ZLIB: &[u8] = &[120, 156, 75, 76, 74, 78, 196, 64, 0, 88, 117, 8, 11];

fn coded(status: u16, fields: &str, coding: &str, body: &[u8]) -> Vec<u8> {
    let length = body.len();
    let mut wire = format!(
        "HTTP/1.1 {status} Test\r\n{fields}\r\n\
         Content-Encoding: {coding}\r\nContent-Length: {length}\r\n\r\n"
    )
    .into_bytes();
    wire.extend(body);
    wire
}

#[test]
fn redirect_and_final_content_spend_the_same_decoded_balance() {
    let mut broker = Broker::default();
    let doc = start(&mut broker, "a").document();
    let first = dispatch(&mut broker);
    let redirect = coded(302, "Location: /final", "gzip", GZIP);
    assert!(broker.push(first, &redirect).unwrap());
    assert_eq!(broker.decoded_bytes(doc), Ok(21));
    assert!(matches!(broker.finish(first), Ok(Completion::Redirect(_))));
    let second = dispatch(&mut broker);
    let page = coded(200, "Content-Type: text/html", "deflate", ZLIB);
    for byte in page.chunks(1) {
        broker.push(second, byte).unwrap();
    }
    let Completion::Loaded(resource) = broker.finish(second).unwrap() else {
        panic!()
    };
    assert_eq!(resource.body, b"abc".repeat(7));
    assert_eq!(resource.media, MediaType::Html);
    assert_eq!(broker.decoded_bytes(doc), Ok(42));
}

#[test]
fn incomplete_and_invalid_output_stays_charged_but_cannot_redirect() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    let mut wire = coded(302, "Location: /other", "gzip", GZIP);
    let last = wire.pop().unwrap();
    for cancel in [true, false] {
        let id = broker.enqueue(doc, Subresource::Style, "sheet").unwrap();
        let ticket = dispatch(&mut broker);
        assert!(!broker.push(ticket, &wire).unwrap());
        assert_eq!(broker.decoded_bytes(doc), Ok(if cancel { 21 } else { 42 }));
        if cancel {
            broker.cancel(id).unwrap();
            assert_eq!(broker.push(ticket, &[last]), Err(BrokerError::Stale));
        } else {
            assert_eq!(
                broker.push(ticket, &[last ^ 1]),
                Err(BrokerError::Response(StaticError::Framing(
                    HttpError::InvalidEncoding
                )))
            );
        }
        assert_eq!(broker.finish(ticket).unwrap_err(), BrokerError::Stale);
        assert!(broker.dispatch().is_none());
    }
    let invalid = coded(
        200,
        "Content-Type: text/css\r\nSet-Cookie: key=value",
        "deflate",
        ZLIB,
    );
    broker.enqueue(doc, Subresource::Style, "sheet").unwrap();
    let ticket = dispatch(&mut broker);
    assert!(broker.push(ticket, &invalid).unwrap());
    assert_eq!(
        broker.finish(ticket).unwrap_err(),
        BrokerError::Response(StaticError::Policy)
    );
    assert_eq!(broker.decoded_bytes(doc), Ok(63));
}

#[test]
fn compressed_http_error_preserves_status_and_releases_the_slot() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    broker.enqueue(doc, Subresource::Style, "missing").unwrap();
    let ticket = dispatch(&mut broker);
    let wire = coded(404, "Content-Type: text/css", "gzip", GZIP);
    assert!(broker.push(ticket, &wire).unwrap());
    assert_eq!(
        broker.finish(ticket).unwrap_err(),
        BrokerError::Response(StaticError::Status(404))
    );
    assert_eq!(broker.decoded_bytes(doc), Ok(21));
    assert_eq!(broker.check_pinned(ticket), Err(BrokerError::Stale));
    assert!(broker.dispatch().is_none());
}
