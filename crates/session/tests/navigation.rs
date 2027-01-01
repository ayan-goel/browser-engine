mod support;
use resources::MediaType;
use session::{Effect, Event};
use support::effects::{broker, failure, kinds};
use support::{Host, received};

#[test]
fn a_load_runs_in_order_and_commits_the_final_address_with_its_fragment() {
    let mut host = Host::new();
    let opened = host.go("/old?q=1#part");
    let Effect::Open { url, .. } = &opened[0] else {
        panic!("expected an open")
    };
    assert_eq!(url.document_key(), "https://fixture.test/old?q=1");
    assert_eq!(host.tab.pending().unwrap(), "https://fixture.test/old");
    let page = received("https://fixture.test/new?x", MediaType::Html, b"<p>");
    let mut effects = host.send(broker(&host, 1, Ok(page)));
    host.waiting.remove(0);
    effects.extend(host.settle());
    assert_eq!(
        kinds(&effects),
        ["scan", "fetch", "scan", "fetch", "raster", "commit"]
    );
    let Some(Effect::Commit {
        url, title, view, ..
    }) = effects.last()
    else {
        panic!("expected a commit")
    };
    assert_eq!(url.as_str(), "https://fixture.test/new?x#part");
    assert_eq!(
        (title.as_str(), view.scroll, view.height),
        ("Fixture", 0, 35)
    );
    assert_eq!(host.tab.pending(), None);
    // The address after a redirect is the one that Back returns to.
    host.load("/after");
    host.send(Event::Back);
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/new?x#part");
}

#[test]
fn only_a_sheet_that_names_another_costs_a_further_scan() {
    let mut host = Host::new();
    host.sheet = b"/* */ @IMPORT 's.css';";
    // The host names the same sheet again, which is never fetched twice.
    let effects = kinds(&host.load("/a"));
    let scans = |kind: &str| effects.iter().filter(|k| **k == kind).count();
    assert_eq!((scans("scan"), scans("fetch"), scans("commit")), (3, 2, 1));
}

#[test]
fn stop_and_replacement_keep_the_page_and_ignore_late_replies() {
    let mut host = Host::new();
    host.load("/a");
    host.go("/b");
    assert_eq!(kinds(&host.send(Event::Stop)), ["cancel"]);
    assert!(host.send(Event::Stop).is_empty());
    assert!(host.answer(false, 0, true).is_empty());
    host.go("/b");
    assert_eq!(kinds(&host.go("/c")), ["cancel", "open"]);
    assert!(host.answer(false, 0, false).is_empty());
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/c");
    host.send(Event::Back);
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/a");
    assert!(!host.tab.can_go_back() && host.tab.can_go_forward());
}

#[test]
fn retry_repeats_a_failed_back_once_and_keeps_forward() {
    let mut host = Host::new();
    host.load("/a");
    host.load("/b");
    host.send(Event::Back);
    // With its pictures first and then without them.
    assert_eq!(kinds(&host.answer(true, 0, false)), ["raster"]);
    let effects = host.answer(true, 0, false);
    let offer = failure(&effects).2.unwrap();
    assert!(host.send(Event::Retry { offer: offer + 1 }).is_empty());
    // Reading on or resizing for the error banner keeps the offer.
    let document = host.rules.page().unwrap();
    host.send(Event::Scroll {
        document,
        offset: 5,
    });
    host.settle();
    assert_eq!(kinds(&host.send(Event::Retry { offer })), ["open"]);
    assert!(host.send(Event::Retry { offer }).is_empty());
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/a");
    assert!(host.tab.can_go_forward() && !host.tab.can_go_back());

    host.send(Event::Forward);
    host.answer(true, 0, false);
    let offer = failure(&host.answer(true, 0, false)).2.unwrap();
    host.send(Event::Stop);
    assert!(host.send(Event::Retry { offer }).is_empty());
}

#[test]
fn fragments_move_within_the_document_and_back_restores_the_scroll() {
    let mut host = Host::new();
    host.load("/a");
    let document = host.rules.page().unwrap();
    host.send(Event::Scroll {
        document,
        offset: 7,
    });
    host.settle();
    host.go("/b");
    assert_eq!(kinds(&host.go("/a#x")), ["cancel", "move"]);
    host.send(Event::Scroll {
        document,
        offset: 20,
    });
    host.settle();
    let effects = host.send(Event::Back);
    let Effect::Move { url, view, .. } = &effects[0] else {
        panic!("expected a move")
    };
    assert_eq!((url.fragment(), view.scroll), (None, 7));
    assert_eq!(host.rules.page(), Some(document));
    host.settle();
    // The same address without a fragment asks for a fresh copy in place.
    assert_eq!(kinds(&host.go("/a")), ["open"]);
    host.settle();
    assert!(host.rules.page().unwrap() > document);
    assert!(!host.tab.can_go_back() && host.tab.can_go_forward());
}

#[test]
fn a_link_needs_a_frame_on_screen_and_an_open_hit() {
    let mut host = Host::new();
    host.load("/dir/a");
    let document = host.rules.page().unwrap();
    let (operation, _) = host.rules.frames()[0];
    let click = |operation, x, y| Event::Activate {
        document,
        operation,
        x,
        y,
    };
    assert!(host.send(click(operation, 4, 0)).is_empty(), "covered");
    assert!(host.send(click(operation, 15, 1)).is_empty(), "outside");
    assert!(host.send(click(operation + 1, 15, 0)).is_empty(), "unknown");
    host.go("/c");
    assert_eq!(
        kinds(&host.send(click(operation, 15, 0))),
        ["cancel", "open"]
    );
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/b");
    assert!(host.send(click(operation, 15, 0)).is_empty(), "retired");
}

#[test]
fn back_returns_to_a_page_with_a_query() {
    let mut host = Host::new();
    host.load("/first");
    host.load("/item?id=42");
    let reload = host.send(Event::Reload);
    let Effect::Open { url, .. } = &reload[0] else {
        panic!("missing reload")
    };
    assert_eq!(url.request_target(), "/item?id=42");
    host.settle();
    host.load("/last");
    for expected in ["/item?id=42", "/first"] {
        host.send(Event::Back);
        host.settle();
        assert_eq!(host.url(), format!("https://fixture.test{expected}"));
    }
    assert!(!host.tab.can_go_back());
}

#[test]
fn a_new_branch_forgets_the_old_future_and_close_forgets_everything() {
    let mut host = Host::new();
    host.load("/a");
    host.load("/b?");
    host.send(Event::Back);
    host.settle();
    host.load("/d?new");
    assert!(!host.tab.can_go_forward());
    host.send(Event::Close);
    assert!(host.tab.address().is_none());
    assert!(!host.tab.can_go_back() && !host.tab.can_go_forward());
}

#[test]
fn outbound_links_need_a_current_click_and_a_permitted_destination() {
    for (reference, expected) in [
        ("item?id=42", Some("https://fixture.test/dir/item?id=42")),
        (
            "https://docs.example.org/article",
            Some("https://docs.example.org/article"),
        ),
        ("https://localhost/private", None),
        ("https://example.org:25/mail", None),
    ] {
        let mut host = Host::new();
        host.go("/dir/start");
        for _ in 0..5 {
            host.answer(true, 0, true);
        }
        let (ticket, support::Work::Raster(band)) = host.waiting.remove(0) else {
            panic!("expected raster")
        };
        let mut page = support::painted(band);
        page.hits[0].target = Some(reference.to_owned());
        let received = host.send(Event::Painted {
            ticket,
            result: Ok(page),
        });
        assert_eq!(kinds(&received), ["commit"]);
        let press = |operation| Event::Activate {
            document: ticket.document,
            operation,
            x: 15,
            y: 0,
        };
        assert!(host.send(press(ticket.operation + 1)).is_empty());
        let result = host.send(press(ticket.operation));
        if let Some(address) = expected {
            let [Effect::Open { url, .. }] = result.as_slice() else {
                panic!("expected a single open")
            };
            assert_eq!(url.as_str(), address);
        } else {
            assert!(matches!(result.as_slice(), [Effect::Fail { .. }]));
        }
    }
}
