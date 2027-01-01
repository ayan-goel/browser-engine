//! Wire 3 policy with supplied HTTP bytes, the C session and native v4.
//! No driver, clock, connection, child, or service participates.
use super::Host;
use protocol::Operation;
use protocol::render::{self, Mode};
use resources::broker::{Broker, BrokerError, Completion, Intent, Resource};
use resources::{MediaType, Subresource, Url};
use session::ffi::{ACCEPTED, Record};

const PAGE: &[u8] = b"<!doctype html><link rel=stylesheet href=ignored integrity=sha256-AAAA>\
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
    let request = String::from_utf8(pin.serialize()).unwrap();
    assert!(request.starts_with(&format!("GET {path} HTTP/1.1\r\nHost: fixture.test\r\n")));
    let names: Vec<_> = request
        .lines()
        .skip(1)
        .filter_map(|line| Some(line.split_once(": ")?.0))
        .collect();
    assert_eq!(
        names,
        [
            "Host",
            "User-Agent",
            "Accept",
            "Accept-Language",
            "Accept-Encoding",
            "Connection"
        ]
    );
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
        MediaType::Svg => 6,
        MediaType::Webp => 7,
        MediaType::Script => 8,
        MediaType::Json => 9,
        MediaType::Text => 10,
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
    // A lost connection costs one picture, not the page.
    let lost = tab.take(3);
    assert_eq!((lost.role, tab.text().as_str()), (2, "bad"));
    broker
        .enqueue(doc, Subresource::Image, &tab.text())
        .unwrap();
    let work = broker.dispatch().unwrap();
    broker.transport_failed(work.ticket).unwrap();
    let key = (lost.document, lost.operation);
    assert_eq!(tab.answer(key, (4, 0), (0, 0), b"", b"").0, ACCEPTED);
    assert_eq!(tab.take(9).reason, 3);
    assert_eq!(tab.text(), "bad");

    let image = tab.take(3);
    assert_eq!((image.role, tab.text().as_str()), (2, "ok"));
    broker
        .enqueue(doc, Subresource::Image, &tab.text())
        .unwrap();
    // The bytes choose the decoder even when the label names another one.
    let Completion::Loaded(part) =
        response(&mut broker, "/v/ok", 200, "Content-Type: image/png", gif)
    else {
        panic!("missing image")
    };
    deliver(&mut tab, image, part, 0);
    assert_eq!(
        broker.decoded_bytes(doc),
        Ok(3 + PAGE.len() + css.len() + gif.len())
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
fn late_metadata_changes_names_or_nothing_and_never_adds_a_load() {
    let mut tab = Host::new(1);
    for (tag, names) in [
        ("<meta hidden charset=utf-16>", ["x", "y"]),
        ("<meta http-equiv=refresh content='0;url=/z'>", ["x", "y"]),
        ("<base href=/d/>", ["/d/x", "/d/y"]),
    ] {
        tab.navigate();
        let open = tab.take(1);
        let html = format!("<link rel=stylesheet href=x>{tag}<img src=y>");
        let key = (open.document, open.operation);
        assert_eq!(
            tab.answer(key, (0, 0), (1, 0), tab.text().as_bytes(), html.as_bytes())
                .0,
            ACCEPTED
        );
        for (mode, name) in (1..).zip(names) {
            render_next(&mut tab, mode, 0);
            let part = tab.take(3);
            assert_eq!(tab.text(), name, "{tag}");
            let key = (part.document, part.operation);
            assert_eq!(tab.answer(key, (6, 404), (0, 0), b"", b"").0, ACCEPTED);
            tab.take(9);
        }
        // Stop before the raster. The next address starts from nothing.
        tab.take(4);
        tab.command(5);
        assert_eq!(tab.take(10).document, open.document);
        tab.empty();
    }
}
