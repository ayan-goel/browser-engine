use super::contract::{Contract, TOTAL};
use super::wire::Id;
use super::{Error, serve_public};
use crate::Outcome;
use resources::{Subresource, Url};

#[test]
fn html_carries_policy_and_refused_parts_never_dispatch() {
    let page = Url::parse("https://fixture.test/").unwrap();
    let id = Id::first(Contract::Public, 1, 2).unwrap();
    let part = id.next().unwrap();
    let mut input = vec![];
    id.write_request(&mut input, None, page.as_str()).unwrap();
    part.write_request(&mut input, Some(Subresource::Image), "img")
        .unwrap();
    let mut output = vec![];
    serve_public(1, 2, &input[..], &mut output, |broker, work, _| {
        assert!(work.kind.is_none());
        broker.pin(work.ticket, &["93.184.216.34".parse().unwrap()]).unwrap();
        broker.push(work.ticket, b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 1\r\nContent-Security-Policy: default-src 'none'; style-src-attr 'unsafe-inline'\r\n\r\nx").unwrap();
        Outcome { result: broker.finish(work.ticket).map_err(Into::into), other_timeouts: vec![] }
    }).unwrap();
    let mut replies = &output[..];
    let (html, blocks) = id
        .read_receipt(&mut replies, None, TOTAL, page.origin())
        .unwrap();
    assert_eq!(html.body, b"x");
    assert_eq!(blocks, 1);
    assert_eq!(
        part.read_reply(replies, Some(Subresource::Image), TOTAL, page.origin())
            .err(),
        Some(Error::Policy)
    );
    for bad in [4, 25, 63] {
        output[3] = 0x40 | bad;
        assert_eq!(
            id.read_reply(&output[..], None, TOTAL, page.origin()).err(),
            Some(Error::Malformed)
        );
    }
}
