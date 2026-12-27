//! In-memory transport. No live requests, OS handles or VM are involved.
#[path = "../src/public/document.rs"]
mod document;
#[path = "../src/public/handoff.rs"]
mod handoff;
#[path = "../src/public/wire.rs"]
mod wire;

use handoff::{Destination, Offer, Pending};
use resources::broker::{Broker, Completion, Intent, RequestId, Ticket};
use resources::{Subresource, Url};
use wire::{Binding, HEADER, View};

const BODY: &[u8] = b"<p>card</p><script>let x = 7;</script>";

fn view() -> View {
    View::new(7, 12, 320, 240, 2).unwrap()
}
fn url() -> Url {
    Url::parse("https://docs.example.org/card?private").unwrap()
}
fn start(b: &mut Broker) -> RequestId {
    b.navigate(None, Intent::Live, url()).unwrap()
}

fn supply(b: &mut Broker, code: u16, fields: &str, body: &[u8]) -> Ticket {
    let ticket = b.dispatch().unwrap().ticket;
    b.pin(ticket, &["93.184.216.34".parse().unwrap()]).unwrap();
    let head = format!(
        "HTTP/1.1 {code} Test\r\n{fields}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    let bytes = [head.as_bytes(), body].concat();
    b.push(ticket, &bytes).unwrap();
    ticket
}

fn candidate(b: &mut Broker, body: &[u8]) -> (Destination, RequestId, Offer) {
    let id = start(b);
    let (target, p) = Pending::start(view(), id);
    let ticket = supply(
        b,
        200,
        "Content-Type: text/html\r\nContent-Security-Policy: style-src-attr 'none'",
        body,
    );
    (target, id, p.finish(b, ticket).unwrap())
}

fn packet(body: &[u8]) -> (Binding, Vec<u8>) {
    let mut b = Broker::public();
    let (_target, _, offer) = candidate(&mut b, body);
    let binding = offer.binding();
    let mut message = Vec::new();
    offer.send(&b, &binding.ready(), &mut message).unwrap();
    (binding, message)
}

#[test]
fn only_document_bytes_follow_an_exact_opening() {
    let (binding, packet) = packet(BODY);
    assert_eq!(&packet[HEADER..], BODY);
    assert_eq!(&packet[..4], b"BJO1");
    assert_eq!(
        binding.launch_fields(),
        [7, 12, 320, 240, 2, 2, BODY.len() as u64]
    );
    assert_eq!(&binding.ready()[..4], b"BJR1");
    let page = binding.receive(&packet[..]).unwrap();
    assert_eq!(page.scripts, ["let x = 7;"]);
    assert!(!page.styles.block_elements && page.styles.block_attributes);
    assert!(page.document.get(page.document.root()).is_some());
}

#[test]
fn readiness_is_exact_and_stale_offers_send_nothing() {
    for index in 0..HEADER {
        let mut b = Broker::public();
        let (_target, _, offer) = candidate(&mut b, BODY);
        let mut ready = offer.binding().ready();
        ready[index] ^= 1;
        let mut sent = Vec::new();
        assert!(offer.send(&b, &ready, &mut sent).is_none(), "{index}");
        assert!(sent.is_empty());
    }
    let mut b = Broker::public();
    let (_target, id, offer) = candidate(&mut b, BODY);
    let ready = offer.binding().ready();
    let next = b
        .navigate(Some(id.document()), Intent::Live, url())
        .unwrap();
    let mut sent = Vec::new();
    assert!(offer.send(&b, &ready, &mut sent).is_none());
    assert!(sent.is_empty());
    b.cancel(next).unwrap();
}

#[test]
fn the_receiver_refuses_every_changed_header_byte_and_any_length_mismatch() {
    let (binding, packet) = packet(BODY);
    for index in 0..HEADER {
        let mut changed = packet.clone();
        changed[index] ^= 1;
        assert!(binding.receive(&changed[..]).is_none(), "{index}");
    }
    for size in 0..packet.len() {
        assert!(binding.receive(&packet[..size]).is_none());
    }
    let mut surplus = packet;
    surplus.push(0);
    assert!(binding.receive(&surplus[..]).is_none());
    for bytes in [
        b"<script>ok()</script><meta http-equiv=refresh>".as_slice(),
        b"<script src=x></script>",
        b"<script>lost",
    ] {
        let (run, bytes) = self::packet(bytes);
        assert!(run.receive(&bytes[..]).is_none());
    }
}

fn eligible(b: &mut Broker, request: RequestId, ticket: Ticket) -> bool {
    let (_target, pending) = Pending::start(view(), request);
    pending.finish(b, ticket).is_some()
}

#[test]
fn permissions_do_not_transfer_between_responses_or_hops() {
    let mut b = Broker::public();
    let id = start(&mut b);
    let other = start(&mut b);
    let ticket = supply(&mut b, 200, "Content-Type: text/html", BODY);
    assert!(!eligible(&mut b, other, ticket));
    let (_target, pending) = Pending::start(view(), id);
    let offer = pending.finish(&mut b, ticket).unwrap();
    let denied = supply(
        &mut b,
        200,
        "Content-Type: text/html\r\nContent-Security-Policy: script-src 'none'",
        BODY,
    );
    assert!(!eligible(&mut b, other, denied));
    let sheet = b
        .enqueue(id.document(), Subresource::Style, "a.css")
        .unwrap();
    let css = supply(&mut b, 200, "Content-Type: text/css", BODY);
    assert!(!eligible(&mut b, sheet, css));
    let ready = offer.binding().ready();
    assert!(offer.send(&b, &ready, &mut Vec::new()).is_some());
    let third = start(&mut b);
    let first = supply(&mut b, 302, "Location: /new", b"");
    assert!(matches!(b.finish(first), Ok(Completion::Redirect(_))));
    assert!(!eligible(&mut b, third, first));
    let last = supply(&mut b, 200, "Content-Type: text/html", BODY);
    assert!(eligible(&mut b, third, last));
}

#[test]
fn invalid_view_and_policy_never_offer_an_opening() {
    for (tab, doc, w, h, scale) in [
        (0, 1, 1, 1, 1),
        (1, 0, 1, 1, 1),
        (1, 1, 0, 1, 1),
        (1, 1, 1, 0, 1),
        (1, 1, 2049, 1, 1),
        (1, 1, 1, 2049, 1),
        (1, 1, 1, 1, 0),
        (1, 1, 1, 1, 4),
    ] {
        assert!(View::new(tab, doc, w, h, scale).is_none());
    }
    for mask in 0..=255 {
        assert_eq!(Binding::new(view(), mask, BODY.len()).is_some(), mask <= 3);
    }
    for size in [0, 1, 65535, 65536, 65537] {
        let mut b = Broker::public();
        let req = start(&mut b);
        let ticket = supply(&mut b, 200, "Content-Type: text/html", &vec![b'x'; size]);
        let candidate = eligible(&mut b, req, ticket);
        assert_eq!(candidate, (1..=65536).contains(&size), "{size}");
    }
}

#[test]
fn a_new_length_cannot_substitute_a_different_complete_program() {
    let (binding, _) = packet(BODY);
    let (_, other) = packet(b"<script>other()</script>");
    assert!(binding.receive(&other[..]).is_none());
}

#[test]
fn an_unexpected_redirect_is_retired_and_does_not_start_a_new_hop() {
    let mut b = Broker::public();
    let request = start(&mut b);
    let hop = supply(&mut b, 302, "Location: /next", b"");
    assert!(!eligible(&mut b, request, hop));
    assert!(b.dispatch().is_none());
}

#[path = "inline_handoff/frames.rs"]
mod frames;

#[path = "inline_handoff/stop.rs"]
mod stop;

#[path = "inline_handoff/destination.rs"]
mod destination;
