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
    // A query added by a redirect is subject to the same exclusion.
    host.load("/after");
    assert!(!host.tab.can_go_back());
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
fn leaving_a_query_never_creates_a_replayable_address() {
    let mut host = Host::new();
    host.load("/first");
    host.load("/middle?private=1");
    assert_eq!(host.url(), "https://fixture.test/middle?private=1");
    let reload = host.send(Event::Reload);
    let Effect::Open { url, .. } = &reload[0] else {
        panic!("missing reload")
    };
    assert_eq!(url.request_target(), "/middle?private=1");
    host.settle();
    host.load("/last");
    host.send(Event::Back);
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/first");
    assert!(!host.tab.can_go_back());
    host.send(Event::Forward);
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/last");
}

#[test]
fn branching_from_a_sensitive_page_forgets_both_it_and_the_old_future() {
    let mut host = Host::new();
    host.load("/a");
    host.load("/b?");
    host.load("/c");
    host.send(Event::Back);
    host.settle();
    assert_eq!(host.url(), "https://fixture.test/a");
    host.load("/d?new");
    assert!(!host.tab.can_go_forward());
    host.send(Event::Back);
    host.settle();
    assert!(!host.tab.can_go_forward());
    host.load("/x?current");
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
