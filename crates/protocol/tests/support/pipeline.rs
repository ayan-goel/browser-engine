//! Drive the real broker, TLS client and renderer with a closed fixture manifest.
#[path = "../../../tls/tests/support/mod.rs"]
mod support;

use super::{HEIGHT, HTML, PICTURES, SHEET, WIDTH};
use protocol::{RasterRequest, Resource};
use resources::broker::{Broker, BrokerError, Completion, Intent, RequestId};
use resources::{MediaType, StaticError, Subresource, Url};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use support::{NAME, Peer};
use transport::{Error, Exchange};

pub(super) fn fetch() -> RasterRequest {
    // First verify the independent peer accepts the client's authenticated
    // handshake without the broker. Subsequent requests use fresh sessions.
    Peer::new(false, true).connect(NAME).unwrap();
    let mut broker = Broker::default();
    let url = Url::parse("https://fixture.test/color.html#sample").unwrap();
    assert_eq!(
        broker.navigate(None, Intent::Live, url.clone()),
        Err(BrokerError::Denied)
    );
    assert!(broker.dispatch().is_none());
    let doc = broker.navigate(None, Intent::Controlled, url).unwrap();
    let page = deliver(&mut broker, doc, "/color.html", "text/html", HTML).unwrap();
    assert_eq!(page.media, MediaType::Html);
    let id = doc.document();
    // Enqueue images first to verify the broker promotes critical CSS. Only
    // the fixture author identifies resources in this controlled experiment.
    let pictures = PICTURES.map(|(name, data)| {
        let request = broker.enqueue(id, Subresource::Image, name).unwrap();
        (request, name, data)
    });
    let missing = broker
        .enqueue(id, Subresource::Image, "absent.png")
        .unwrap();
    let style = broker
        .enqueue(id, Subresource::Style, "./color.css")
        .unwrap();
    let css = deliver(
        &mut broker,
        style,
        "/color.css",
        "text/css",
        SHEET.as_bytes(),
    )
    .unwrap();
    assert_eq!(css.media, MediaType::Css);
    let sheet = Resource::Sheet(String::from_utf8(css.body).unwrap());
    let mut resources = BTreeMap::from([("./color.css".into(), sheet)]);
    for ((request, name, bytes), (mime, media)) in pictures.into_iter().zip([
        ("image/png", MediaType::Png),
        ("image/jpeg", MediaType::Jpeg),
        ("image/gif", MediaType::Gif),
    ]) {
        let image = deliver(&mut broker, request, &format!("/{name}"), mime, bytes).unwrap();
        assert_eq!(image.media, media);
        resources.insert(name.into(), Resource::Image(image.body));
    }
    assert!(matches!(
        deliver(&mut broker, missing, "/absent.png", "image/png", b""),
        Err(Error::Broker(BrokerError::Response(StaticError::Status(
            404
        ))))
    ));
    assert!(broker.dispatch().is_none());
    let count = HTML.len() + SHEET.len() + PICTURES.iter().map(|(_, b)| b.len()).sum::<usize>();
    assert_eq!(broker.decoded_bytes(id).unwrap(), count);
    broker.close(id).unwrap();
    println!("Controlled HTTPS delivered {count} document bytes and one localized 404");
    RasterRequest {
        width: WIDTH,
        height: HEIGHT,
        html: page.body,
        resources,
    }
}

fn deliver(
    broker: &mut Broker,
    expected: RequestId,
    path: &str,
    mime: &str,
    body: &[u8],
) -> Result<resources::broker::Resource, Error> {
    let work = broker.dispatch().unwrap();
    assert_eq!(work.ticket.request(), expected);
    let mut peer = Peer::new(false, true);
    // A numeric answer is test data only. All bytes flow through memory,
    // and the signed worker is never given TLS state or a network handle.
    let (mut client, hello) = Exchange::start(
        broker,
        work.ticket,
        &["93.184.216.34".parse().unwrap()],
        &peer.root,
    )?;
    peer.deliver(&hello);
    for chunk in peer.outgoing().concat().chunks(17) {
        peer.deliver(&client.feed(broker, chunk)?);
    }
    let mut request = [0; 1024];
    let n = peer.server.reader().read(&mut request).unwrap();
    let wire = std::str::from_utf8(&request[..n]).unwrap();
    assert!(wire.starts_with(&format!("GET {path} HTTP/1.1\r\nHost: {NAME}\r\n")));
    assert!(wire.ends_with("\r\n\r\n") && !wire.contains('#'));
    let status = if body.is_empty() {
        "404 Not Found"
    } else {
        "200 OK"
    };
    write!(
        peer.server.writer(),
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .unwrap();
    peer.server.writer().write_all(body).unwrap();
    peer.server.send_close_notify();
    for chunk in peer.outgoing().concat().chunks(61) {
        peer.deliver(&client.feed(broker, chunk)?);
    }
    let Completion::Loaded(resource) = client.eof(broker)? else {
        panic!("unexpected redirect")
    };
    assert_eq!(resource.request, expected);
    Ok(resource)
}
