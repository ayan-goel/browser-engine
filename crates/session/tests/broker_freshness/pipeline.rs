//! Wire 3 policy with supplied HTTP bytes, the C session and native v4.
//! No driver, clock, connection, child, or service participates.
use super::Host;
use protocol::Operation;
use protocol::render::{self, Mode};
use resources::broker::{Broker, BrokerError, Completion, Intent, Resource};
use resources::{MediaType, Subresource, Url};
use session::ffi::{ACCEPTED, Record};

const PAGE: &[u8] = b"<!doctype html><link rel=stylesheet href=ignored integrity=required>\
    <link rel=stylesheet href=site.css><style>body{background:red}#bad{display:none}</style>\
    <body style='background:blue'><img hidden src=hidden><img class=gone src=gone>\
    <img style='display:none' src=blocked><img id=bad src=bad><img src=ok><img src=ok>";

fn response(broker: &mut Broker, path: &str, status: u16, fields: &str, body: &[u8]) -> Completion {
    let work = broker.dispatch().unwrap();
    assert_eq!(work.url.request_target(), path);
    // The address is input to a pure destination check. Compare the exact
    // serialized request to catch inherited cookies, hints or referrers.
    let pin = broker
        .pin(work.ticket, &["93.184.216.34".parse().unwrap()])
        .unwrap();
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: fixture.test\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
    );
    assert_eq!(pin.serialize(), request.as_bytes());
    let head = format!(
        "HTTP/1.1 {status} Test\r\n{fields}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    for bytes in head.as_bytes().chunks(7) {
        broker.push(work.ticket, bytes).unwrap();
    }
    assert!(broker.push(work.ticket, body).unwrap());
    broker.finish(work.ticket).unwrap()
}

fn deliver(tab: &mut Host, work: Record, resource: Resource, mask: u8) {
    let media = match resource.media {
        MediaType::Html => 1,
        MediaType::Css => 2,
        MediaType::Png => 3,
        MediaType::Gif => 5,
        MediaType::Jpeg => 4,
    };
    let key = (work.document, work.operation);
    let url = resource.url.document_key().as_bytes();
    assert_eq!(
        tab.answer(key, (0, 0), (media, mask), url, &resource.body)
            .0,
        ACCEPTED
    );
}

fn render_next(tab: &mut Host, mode: u8, mask: u8) -> (Operation, Vec<u8>) {
    let effect = tab.take(if mode == 3 { 4 } else { 2 });
    assert_eq!(effect.mode, mode);
    let id = Operation::new(1, effect.document, effect.operation).unwrap();
    let packet = tab.data();
    assert_eq!(packet[40], mask);
    let stage = [Mode::PageSheets, Mode::PageImages, Mode::Page][usize::from(mode - 1)];
    let mut reply = vec![];
    render::serve(stage, id, &packet[..], &mut reply).unwrap();
    tab.respond(effect, &reply);
    (id, packet)
}

#[test]
fn final_policy_governs_both_scans_fetches_and_pixels() {
    let mut tab = Host::new(1);
    tab.navigate();
    let open = tab.take(1);
    let mut broker = Broker::public();
    let url = Url::parse(&tab.text()).unwrap();
    let doc = broker.navigate(None, Intent::Live, url).unwrap().document();
    let moved = "Location: /v/page?test\r\nSet-Cookie: secret=a\r\n\
        Content-Security-Policy: default-src 'none'";
    assert!(matches!(
        response(&mut broker, "/page", 302, moved, b"x"),
        Completion::Redirect(_)
    ));
    let fields = "Content-Type: text/html\r\nLink: </unused>; rel=preload\r\n\
        Content-Security-Policy: style-src-elem https://fixture.test/v/site.css; img-src https://fixture.test/v/ok https://fixture.test/v/bad\r\n\
        Content-Security-Policy: style-src-attr 'none'";
    let Completion::Loaded(page) = response(&mut broker, "/v/page?test", 200, fields, PAGE) else {
        panic!("missing page")
    };
    let mask = broker.style_blocks(doc).unwrap();
    assert_eq!(mask, 3);
    deliver(&mut tab, open, page, mask);
    render_next(&mut tab, 1, mask);

    let sheet = tab.take(3);
    assert_eq!((sheet.role, tab.text().as_str()), (1, "site.css"));
    broker
        .enqueue(doc, Subresource::Style, &tab.text())
        .unwrap();
    assert!(matches!(
        response(&mut broker, "/v/site.css", 307, "Location: /theme", b"xx"),
        Completion::Redirect(_)
    ));
    let css = b"body{margin:0;height:30px;background:#0f0}.gone{display:none}";
    let Completion::Loaded(style) =
        response(&mut broker, "/theme", 200, "Content-Type: text/css", css)
    else {
        panic!("missing stylesheet")
    };
    deliver(&mut tab, sheet, style, 0);
    render_next(&mut tab, 2, mask);

    let blocked = tab.take(3);
    assert_eq!((blocked.role, tab.text().as_str()), (2, "blocked"));
    assert_eq!(
        broker.enqueue(doc, Subresource::Image, &tab.text()),
        Err(BrokerError::Forbidden)
    );
    assert!(broker.dispatch().is_none());
    // A matched policy denial consumes a session operation without a lookup.
    let key = (blocked.document, blocked.operation);
    assert_eq!(tab.answer(key, (7, 0), (0, 0), b"", b"").0, ACCEPTED);
    assert_eq!(tab.take(9).reason, 6);
    let gif = include_bytes!("../../../../tests/fixtures/pattern.gif");
    for (name, media) in [("bad", "image/png"), ("ok", "image/gif")] {
        let image = tab.take(3);
        assert_eq!((image.role, tab.text().as_str()), (2, name));
        broker
            .enqueue(doc, Subresource::Image, &tab.text())
            .unwrap();
        let fields = format!("Content-Type: {media}");
        let Completion::Loaded(part) =
            response(&mut broker, &format!("/v/{name}"), 200, &fields, gif)
        else {
            panic!("missing image")
        };
        deliver(&mut tab, image, part, 0);
        if name == "bad" {
            assert_eq!(tab.take(9).reason, 6);
            assert_eq!(tab.text(), name);
        }
    }
    assert_eq!(
        broker.decoded_bytes(doc),
        Ok(3 + PAGE.len() + css.len() + 2 * gif.len())
    );
    assert!(broker.dispatch().is_none());
    broker.close(doc).unwrap();
    let (id, packet) = render_next(&mut tab, 3, mask);
    let page = protocol::PageRequest::read(&packet[..], id).unwrap();
    assert_eq!(page.style_blocks, mask);
    assert_eq!(page.resources.len(), 2);
    assert_eq!(
        page.resources["ok"],
        protocol::Resource::Image(gif.to_vec())
    );
    assert_eq!(
        page.resources["site.css"],
        protocol::Resource::Sheet(String::from_utf8(css.to_vec()).unwrap())
    );
    assert_eq!(tab.take(5).document, open.document);
    assert_eq!(tab.text(), "https://fixture.test/v/page?test");
    assert_eq!(tab.data(), [0, 255, 0, 255]);
    tab.empty();
}

#[test]
fn late_metadata_stops_before_any_fetch_and_a_fresh_read_recovers() {
    let mut tab = Host::new(1);
    for tag in [
        "<meta hidden charset=utf-16>",
        "<meta http-equiv=refresh>",
        "<base href=x>",
    ] {
        tab.navigate();
        let open = tab.take(1);
        let html = format!("<link rel=stylesheet href=x><img src=y>{tag}");
        let key = (open.document, open.operation);
        assert_eq!(
            tab.answer(key, (0, 0), (1, 0), tab.text().as_bytes(), html.as_bytes())
                .0,
            ACCEPTED
        );
        render_next(&mut tab, 1, 0);
        assert_eq!(tab.take(10).document, open.document);
        let failure = tab.take(11);
        assert_eq!((failure.reason, failure.retry), (6, 0));
        tab.empty();
    }
    tab.navigate();
    let fresh = tab.take(1);
    tab.current(fresh);
    for mode in 1..=3 {
        render_next(&mut tab, mode, 0);
    }
    assert_eq!(tab.take(5).document, fresh.document);
    tab.empty();
}
