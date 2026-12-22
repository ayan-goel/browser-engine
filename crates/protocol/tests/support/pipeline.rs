//! Drive the real broker, TLS client and renderer with isolated reference discovery.
#[path = "../../../tls/tests/support/mod.rs"]
mod support;

use super::{HEIGHT, HTML, PICTURES, SHEET, WIDTH};
use protocol::{Discovery, DiscoveryTab, Operation, Phase, RasterRequest, Resource};
use resources::broker::{Broker, BrokerError, Completion, Intent, RequestId};
use resources::{MediaType, StaticError, Subresource, Url};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::Path;
use support::{NAME, Peer};
use transport::{Error, Exchange};

pub(super) fn fetch(worker: &Path) -> RasterRequest {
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
    // Only the child parses the document. Even references found there are
    // untrusted input to the broker, which rechecks each destination and role.
    let mut packet = RasterRequest {
        width: WIDTH,
        height: HEIGHT,
        html: page.body,
        resources: BTreeMap::new(),
    };
    let mut count = 0;
    for (sequence, phase) in [(1, Phase::Sheets), (2, Phase::Images)] {
        let mut tab = DiscoveryTab::new(11, worker).unwrap();
        let op = Operation::new(11, 1, sequence).unwrap();
        let scan = RasterRequest {
            width: WIDTH,
            height: HEIGHT,
            html: packet.html.clone(),
            resources: packet
                .resources
                .iter()
                .map(|(name, sheet)| {
                    let Resource::Sheet(css) = sheet else {
                        panic!("images cannot precede discovery")
                    };
                    (name.clone(), Resource::Sheet(css.clone()))
                })
                .collect(),
        };
        tab.start(
            op,
            Discovery {
                phase,
                request: scan,
            },
        )
        .unwrap();
        tab.finish(op).unwrap();
        let role = if phase == Phase::Sheets {
            Subresource::Style
        } else {
            Subresource::Image
        };
        for name in &tab.frame().unwrap().names {
            let request = broker.enqueue(id, role, name).unwrap();
            let path = page.url.join(name).unwrap().request_target().to_owned();
            let (mime, body): (&str, &[u8]) = match path.as_str() {
                "/color.css" => ("text/css", SHEET.as_bytes()),
                "/pattern.png" => ("image/png", PICTURES[0].1),
                "/pattern.jpg" => ("image/jpeg", PICTURES[1].1),
                "/pattern.gif" => ("image/gif", PICTURES[2].1),
                "/absent.png" => ("image/png", b""),
                _ => panic!("unexpected synthetic resource"),
            };
            count += 1;
            let result = deliver(&mut broker, request, &path, mime, body);
            if path == "/absent.png" {
                assert!(matches!(
                    result,
                    Err(Error::Broker(BrokerError::Response(StaticError::Status(
                        404
                    ))))
                ));
                continue;
            }
            let response = result.unwrap();
            let resource = match (role, response.media) {
                (Subresource::Style, MediaType::Css) => {
                    Resource::Sheet(String::from_utf8(response.body).unwrap())
                }
                (Subresource::Image, MediaType::Png | MediaType::Jpeg | MediaType::Gif) => {
                    Resource::Image(response.body)
                }
                _ => panic!("wrong resource destination"),
            };
            assert!(packet.resources.insert(name.clone(), resource).is_none());
        }
    }
    assert_eq!(count, 5);
    assert!(broker.dispatch().is_none());
    let count = HTML.len() + SHEET.len() + PICTURES.iter().map(|(_, b)| b.len()).sum::<usize>();
    assert_eq!(broker.decoded_bytes(id).unwrap(), count);
    broker.close(id).unwrap();
    println!("Controlled HTTPS delivered {count} document bytes and one localized 404");
    packet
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
    // Each controlled hop has a separate synthetic DNS pair. No resolver
    // or socket is used. The client verifies the original name over TLS.
    let questions = broker.questions(work.ticket, 0x124a, 0x947b)?;
    let mut a = questions.a().to_vec();
    let mut aaaa = questions.aaaa().to_vec();
    a[2..4].copy_from_slice(&[0x81, 0x80]);
    aaaa[2..4].copy_from_slice(&[0x81, 0x80]);
    a[7] = 1;
    a.extend([0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 30, 0, 4, 93, 184, 216, 34]);
    let (mut client, hello) = Exchange::from_dns(
        broker,
        work.ticket,
        &a,
        &aaaa,
        tls::Trust::Explicit(&peer.root),
    )?;
    assert_eq!(client.peer().to_string(), "93.184.216.34:443");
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
