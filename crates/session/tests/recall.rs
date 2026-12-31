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
fn a_page_that_cannot_be_reached_again_is_released_at_once() {
    let mut host = Host::new();
    host.load("/a?private=1");
    assert_eq!(cancelled(&host.load("/b")), 1);
    host.load("/c");
    // Stopping after going back gives up the copy, not the way back.
    host.send(Event::Back);
    assert_eq!(kinds(&host.send(Event::Stop)), ["cancel"]);
    assert_eq!(host.url(), "https://fixture.test/c");
    assert_eq!(kinds(&host.send(Event::Back)), ["open"]);
}
