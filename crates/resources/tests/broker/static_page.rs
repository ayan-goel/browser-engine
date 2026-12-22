use super::*;
use std::net::SocketAddr;

#[derive(Default)]
struct FakeTransport {
    sent: Vec<(SocketAddr, Vec<u8>)>,
}

impl FakeTransport {
    fn exchange(
        &mut self,
        broker: &mut Broker,
        answer: IpAddr,
        response: &[u8],
    ) -> Result<Completion, BrokerError> {
        let dispatch = broker.dispatch().unwrap();
        let pin = broker.pin(dispatch.ticket, &[answer])?;
        assert_eq!(pin.request().url(), &dispatch.url);
        assert_eq!(pin.request().kind(), dispatch.kind);
        self.sent.push((pin.peer(), pin.serialize()));
        // Irregular reads exercise boundaries independently of a real clock.
        for bytes in response.chunks(7) {
            broker.push(dispatch.ticket, bytes)?;
        }
        broker.finish(dispatch.ticket)
    }
}

fn wire(mime: &str, body: &[u8]) -> Vec<u8> {
    let mut wire = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes();
    wire.extend_from_slice(body);
    wire
}

#[test]
fn redirected_static_page_rechecks_peers_and_localizes_a_missing_image() {
    let mut broker = Broker::default();
    let mut fake = FakeTransport::default();
    let id = start(&mut broker, "a");
    let changed = IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8));
    let page = b"<link rel=stylesheet href=site.css><img src=bad><img src=ok>";
    let css = b"p { color: green }";
    let png = include_bytes!("../../../../tests/fixtures/pattern.png");
    assert!(matches!(
        fake.exchange(&mut broker, ANSWER, MOVED),
        Ok(Completion::Redirect(_))
    ));
    let Completion::Loaded(html) = fake
        .exchange(&mut broker, changed, &wire("text/html", page))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(html.request, id);
    assert_eq!(html.media, MediaType::Html);
    assert_eq!(html.url.as_str(), "https://a.example.org/v2/home");
    assert_eq!(html.body, page);
    let doc = id.document();
    broker.enqueue(doc, Subresource::Image, "bad").unwrap();
    let good = broker.enqueue(doc, Subresource::Image, "ok").unwrap();
    let sheet = broker.enqueue(doc, Subresource::Style, "site.css").unwrap();
    let Completion::Loaded(style) = fake
        .exchange(&mut broker, ANSWER, &wire("text/css", css))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(style.request, sheet);
    assert_eq!(style.body, css);
    let missing = b"HTTP/1.1 404 Missing\r\nContent-Length: 1\r\n\r\n!";
    assert_eq!(
        fake.exchange(&mut broker, ANSWER, missing).unwrap_err(),
        BrokerError::Response(StaticError::Status(404))
    );
    let Completion::Loaded(image) = fake
        .exchange(&mut broker, ANSWER, &wire("image/png", png))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(image.request, good);
    assert_eq!(image.body, png);
    assert_eq!(
        broker.decoded_bytes(doc).unwrap(),
        page.len() + css.len() + 1 + png.len()
    );
    assert!(broker.dispatch().is_none());
    assert_eq!(fake.sent.len(), 5);
    let paths = ["/start", "/v2/home", "/v2/site.css", "/v2/bad", "/v2/ok"];
    for (i, (peer, bytes)) in fake.sent.iter().enumerate() {
        let expected = format!(
            "GET {} HTTP/1.1\r\nHost: a.example.org\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n",
            paths[i]
        );
        assert_eq!(
            *peer,
            SocketAddr::new(if i == 1 { changed } else { ANSWER }, 443)
        );
        assert_eq!(bytes, expected.as_bytes());
    }
}

#[test]
fn framing_media_and_policy_errors_do_not_replay_or_cache() {
    let mut broker = Broker::default();
    let mut fake = FakeTransport::default();
    let doc = ready(&mut broker, "a");
    for (message, error) in [
        (wire("text/html", b"x"), StaticError::MediaType),
        (
            wire("text/css\r\nContent-Security-Policy: sandbox", b"y"),
            StaticError::Policy,
        ),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nz".to_vec(),
            StaticError::Framing(HttpError::Truncated),
        ),
        (
            [HTML, b"x"].concat(),
            StaticError::Framing(HttpError::Surplus),
        ),
    ] {
        broker.enqueue(doc, Subresource::Style, "site.css").unwrap();
        assert_eq!(
            fake.exchange(&mut broker, ANSWER, &message).unwrap_err(),
            BrokerError::Response(error)
        );
        assert!(broker.dispatch().is_none());
    }
    for _ in 0..2 {
        broker.enqueue(doc, Subresource::Style, "site.css").unwrap();
        fake.exchange(&mut broker, ANSWER, &wire("text/css", b"p{}"))
            .unwrap();
    }
    assert_eq!(fake.sent.len(), 6);
    assert_eq!(broker.decoded_bytes(doc), Ok(9));
}

#[test]
fn one_document_cannot_exceed_its_total_or_spend_another_balance() {
    let mut broker = Broker::default();
    let doc = ready(&mut broker, "a");
    let other = ready(&mut broker, "b");
    let body = vec![b'a'; 8 * 1024 * 1024];
    let head = b"HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 8388608\r\n\r\n";
    for index in 0..8 {
        let id = broker.enqueue(doc, Subresource::Style, "a").unwrap();
        let ticket = dispatch(&mut broker);
        broker.push(ticket, head).unwrap();
        broker.push(ticket, &body).unwrap();
        if index == 0 {
            broker.cancel(id).unwrap();
        } else {
            broker.finish(ticket).unwrap();
        }
    }
    broker.enqueue(doc, Subresource::Style, "b").unwrap();
    let ticket = dispatch(&mut broker);
    assert_eq!(
        broker.push(ticket, &wire("text/css", b"a")),
        Err(BrokerError::Response(StaticError::Framing(
            HttpError::DocumentLimit
        )))
    );
    assert_eq!(broker.finish(ticket).unwrap_err(), BrokerError::Stale);
    assert_eq!(broker.decoded_bytes(doc), Ok(64 * 1024 * 1024));
    broker.enqueue(other, Subresource::Style, "a").unwrap();
    FakeTransport::default()
        .exchange(&mut broker, ANSWER, &wire("text/css", b"a"))
        .unwrap();
    assert_eq!(broker.decoded_bytes(other), Ok(1));
}

#[test]
fn only_explicit_controlled_navigation_can_reach_the_fake_transport() {
    let mut broker = Broker::default();
    let mut fake = FakeTransport::default();
    let id = start(&mut broker, "a");
    let local = IpAddr::V4(Ipv4Addr::LOCALHOST);
    assert_eq!(
        fake.exchange(&mut broker, local, HTML).unwrap_err(),
        BrokerError::Request(RequestError::Url(UrlError::ForbiddenAddress))
    );
    assert!(fake.sent.is_empty());
    assert_eq!(broker.close(id.document()), Err(BrokerError::Stale));
    let next = start(&mut broker, "a");
    let unsupported = wire("application/octet-stream", b"x");
    assert_eq!(
        fake.exchange(&mut broker, ANSWER, &unsupported)
            .unwrap_err(),
        BrokerError::Response(StaticError::MediaType)
    );
    assert_eq!(
        broker.enqueue(next.document(), Subresource::Image, "x"),
        Err(BrokerError::Stale)
    );
    assert!(broker.dispatch().is_none());
    assert_eq!(fake.sent.len(), 1);
}

#[test]
fn metadata_cannot_supply_referrers_validators_or_cached_results() {
    let mut broker = Broker::default();
    let mut fake = FakeTransport::default();
    let doc = start(&mut broker, "a").document();
    let fields =
        "\r\nCache-Control: max-age=600\r\nETag: \"sample\"\r\nReferrer-Policy: same-origin";
    let html = wire(&format!("text/html{fields}"), b"page");
    fake.exchange(&mut broker, ANSWER, &html).unwrap();
    let sheet = wire(&format!("text/css{fields}"), b"p{}");
    let id = broker.enqueue(doc, Subresource::Style, "a.css").unwrap();
    let ticket = dispatch(&mut broker);
    // A complete wire message remains revocable until broker finish.
    assert!(broker.push(ticket, &sheet).unwrap());
    broker.cancel(id).unwrap();
    assert_eq!(broker.finish(ticket).unwrap_err(), BrokerError::Stale);

    for _ in 0..2 {
        let id = broker.enqueue(doc, Subresource::Style, "a.css").unwrap();
        let Completion::Loaded(style) = fake.exchange(&mut broker, ANSWER, &sheet).unwrap() else {
            panic!("expected stylesheet");
        };
        assert_eq!(style.request, id);
        assert_eq!(style.body, b"p{}");
        assert!(broker.dispatch().is_none());
    }
    assert_eq!(broker.decoded_bytes(doc), Ok(13));
    assert_eq!(fake.sent.len(), 3);
    for (_, bytes) in &fake.sent[1..] {
        assert_eq!(
            bytes,
            b"GET /a.css HTTP/1.1\r\nHost: a.example.org\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
        );
    }
}
