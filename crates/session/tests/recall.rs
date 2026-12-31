//! Back and Forward draw recent pages from memory (ADR 320).
mod support;
use session::{Effect, Event};
use support::Host;
use support::effects::kinds;

fn cancelled(effects: &[Effect]) -> usize {
    kinds(effects).iter().filter(|k| **k == "cancel").count()
}

#[test]
fn back_and_forward_draw_again_without_a_request() {
    let mut host = Host::new();
    host.load("/a");
    let first = host.rules.page().unwrap();
    host.send(Event::Scroll {
        document: first,
        offset: 20,
    });
    host.settle();
    let left = host.load("/b");
    assert_eq!(cancelled(&left), 0);
    let second = host.rules.page().unwrap();
    assert_eq!(kinds(&host.send(Event::Back)), ["raster"]);
    let shown = host.settle();
    assert!(
        kinds(&shown)
            .iter()
            .all(|k| !matches!(*k, "open" | "scan" | "fetch"))
    );
    assert_eq!(host.url(), "https://fixture.test/a");
    assert_eq!(host.rules.page(), Some(first));
    // Two bands cover the restored place, which lies between them.
    assert_eq!(host.rules.view().unwrap().scroll, 20);
    assert_eq!(kinds(&host.send(Event::Forward)), ["raster"]);
    host.settle();
    assert_eq!(host.rules.page(), Some(second));
    // Asking for a page again asks its server again.
    assert_eq!(kinds(&host.send(Event::Reload)), ["open"]);
}

#[test]
fn a_page_drawn_at_another_size_is_laid_out_afresh() {
    let mut host = Host::new();
    host.load("/a");
    host.load("/b");
    host.send(Event::Resize(support::size(support::LARGE)));
    host.settle();
    assert_eq!(kinds(&host.send(Event::Back)), ["raster"]);
    host.settle();
    assert_eq!(host.rules.view().unwrap().height, 25);
}

#[test]
fn only_a_few_pages_stay_and_a_branch_drops_the_ones_it_cuts_off() {
    let mut host = Host::new();
    for n in 0..9 {
        host.load(&format!("/{n}"));
    }
    for _ in 0..6 {
        assert_eq!(kinds(&host.send(Event::Back)), ["raster"]);
        host.settle();
    }
    assert_eq!(kinds(&host.send(Event::Back)), ["open"]);
    host.settle();
    // Six pages wait in the future, less the one the limit pushed out.
    let effects = host.load("/new");
    assert_eq!(cancelled(&effects), 6);
    assert!(!host.tab.can_go_forward());
    assert_eq!(cancelled(&host.send(Event::Close)), 2);
}

#[test]
fn stopping_a_recalled_page_gives_up_the_copy_and_not_the_way_back() {
    let mut host = Host::new();
    host.load("/a");
    host.load("/c");
    host.send(Event::Back);
    assert_eq!(kinds(&host.send(Event::Stop)), ["cancel"]);
    assert_eq!(host.url(), "https://fixture.test/c");
    assert_eq!(kinds(&host.send(Event::Back)), ["open"]);
}

#[test]
fn a_section_opens_in_place_without_a_request() {
    let mut host = Host::new();
    host.go("/faq");
    host.send(support::effects::broker(
        &host,
        1,
        Ok(support::received(
            "https://fixture.test/faq",
            resources::MediaType::Html,
            b"<details><summary>Q</summary>A</details>",
        )),
    ));
    host.waiting.remove(0);
    for _ in 0..4 {
        host.answer(true, 0, true);
    }
    let (ticket, support::Work::Raster(band)) = host.waiting.remove(0) else {
        panic!("expected a raster")
    };
    let mut page = support::painted(band);
    page.hits[0].target = Some("\u{1f}open:0".into());
    host.send(Event::Painted {
        ticket,
        result: Ok(page),
    });
    let press = |operation| Event::Activate {
        document: ticket.document,
        operation,
        x: 15,
        y: 0,
    };
    let effects = host.send(press(ticket.operation));
    let [Effect::Raster { packet, .. }] = effects.as_slice() else {
        panic!("expected one raster: {:?}", kinds(&effects))
    };
    assert!(packet.request().html.starts_with(b"<details open>"));
    // The old frame stays on screen but no longer answers a press.
    assert_eq!(host.rules.frames().len(), 1);
    assert!(host.send(press(ticket.operation)).is_empty());
    let shown = host.settle();
    assert_eq!(kinds(&shown), ["show", "discard"]);
    assert_eq!(host.url(), "https://fixture.test/faq");
    assert!(!host.tab.can_go_back());
}
