mod support;
use protocol::{PageRequest, Window};
use resources::MediaType;
use session::{Effect, Event, Reason};
use support::effects::{broker, failure, kinds};
use support::{Host, LARGE, received, size};

fn open(host: &mut Host, bits: u8, bytes: usize) -> Vec<Effect> {
    host.go("/a");
    let mut page = received(
        "https://fixture.test/a",
        MediaType::Html,
        &vec![b'x'; bytes],
    );
    page.style_blocks = bits;
    let effects = host.send(broker(host, 1, Ok(page)));
    host.waiting.remove(0);
    effects
}

#[test]
fn a_mask_belongs_to_the_document_across_discovery_scroll_and_resize() {
    for bits in 0..=3 {
        let mut host = Host::new();
        let mut effects = open(&mut host, bits, PageRequest::MAX_HTML);
        effects.extend(host.settle());
        let document = host.rules.page().unwrap();
        effects.extend(host.send(Event::Scroll {
            document,
            offset: 10,
        }));
        effects.extend(host.settle());
        effects.extend(host.send(Event::Resize(size(LARGE))));
        effects.extend(host.settle());
        let mut operations = vec![];
        for effect in effects {
            let (ticket, packet) = match effect {
                Effect::Scan { ticket, packet, .. } => (ticket, packet),
                Effect::Raster {
                    ticket,
                    packet,
                    band,
                } => {
                    assert_eq!(
                        packet.request().window,
                        Window {
                            width: band.viewport.width(),
                            height: band.viewport.height(),
                            offset: band.offset,
                        }
                    );
                    (ticket, packet)
                }
                _ => continue,
            };
            assert_eq!(packet.request().style_blocks, bits);
            operations.push(ticket.operation);
        }
        assert_eq!(operations, [91, 92, 93, 94, 95, 96]);
    }
}

#[test]
fn only_a_document_can_supply_known_policy_bits() {
    for bits in [4, 255] {
        let mut host = Host::new();
        let effects = open(&mut host, bits, 1);
        assert_eq!(kinds(&effects), ["cancel", "fail"]);
        assert_eq!(failure(&effects).0, Reason::Unavailable);
    }
    let mut host = Host::new();
    open(&mut host, 3, 1);
    host.answer(true, 0, true);
    let mut css = received("https://fixture.test/s.css", MediaType::Css, b"p{}");
    css.style_blocks = 1;
    let effects = host.send(broker(&host, 2, Ok(css)));
    assert_eq!(kinds(&effects), ["cancel", "fail"]);
    assert_eq!(failure(&effects).0, Reason::Unavailable);
}

#[test]
fn discovery_keeps_its_window_but_paint_uses_the_new_view_and_launcher_number() {
    use protocol::{Phase, References};
    use session::{Counter, Tab};
    use support::SMALL;

    let renders = Counter::after(400);
    let mut tab = Tab::new(11, size(SMALL), Counter::default(), renders.clone()).unwrap();
    let url = "https://fixture.test/a";
    let opened = tab.handle(Event::Navigate {
        address: url.into(),
    });
    let Effect::Open { ticket, .. } = opened[0] else {
        panic!("missing open")
    };
    let mut page = received(url, MediaType::Html, b"<p>");
    page.style_blocks = 2;
    let mut effects = tab.handle(Event::Broker {
        ticket,
        result: Ok(page),
    });

    for (expected, number) in [(Phase::Sheets, 401), (Phase::Images, 403)] {
        let [
            Effect::Scan {
                ticket,
                phase,
                packet,
            },
        ] = &effects[..]
        else {
            panic!("missing scan")
        };
        assert_eq!((*phase, ticket.operation), (expected, number));
        let request = packet.request();
        assert_eq!(request.style_blocks, 2);
        assert_eq!((request.window.width, request.window.height), SMALL);
        assert_eq!(request.window.offset, 0);
        // Simulate another tab issuing work on the same launcher connection.
        assert_eq!(renders.allocate(), Some(number + 1));
        assert!(tab.handle(Event::Resize(size(LARGE))).is_empty());
        effects = tab.handle(Event::Scanned {
            ticket: *ticket,
            result: Ok(References::default()),
        });
    }

    let [
        Effect::Raster {
            ticket,
            band,
            packet,
        },
    ] = &effects[..]
    else {
        panic!("missing raster")
    };
    assert_eq!(ticket.operation, 405);
    assert_eq!(band.viewport, size(LARGE));
    assert_eq!(packet.request().style_blocks, 2);
    let window = packet.request().window;
    assert_eq!((window.width, window.height), LARGE);
}

#[test]
fn search_permission_never_enters_the_render_packet() {
    for bits in 0..=3 {
        let mut host = Host::new();
        let effects = open(&mut host, 0x40 | bits, 8);
        let [Effect::Scan { packet, .. }] = effects.as_slice() else {
            panic!()
        };
        assert_eq!(packet.request().style_blocks, bits);
    }
}
