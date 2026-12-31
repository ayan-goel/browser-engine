mod support;

use resources::{MediaType, page::SEARCH};
use session::{Effect, Event, Ticket};
use support::effects::{broker, failure, kinds};
use support::{Host, Work, painted, received};

fn form(flags: u8, target: &str) -> (Host, Ticket) {
    let mut host = Host::new();
    host.go("/dir/start");
    let mut body = received("https://fixture.test/dir/start", MediaType::Html, b"<form>");
    body.style_blocks = flags;
    host.send(broker(&host, 1, Ok(body)));
    host.waiting.remove(0);
    for _ in 0..4 {
        host.answer(true, 0, true);
    }
    let (ticket, Work::Raster(band)) = host.waiting.remove(0) else {
        panic!()
    };
    let mut page = painted(band);
    page.hits[0].target = Some(target.into());
    let reply = host.send(Event::Painted {
        ticket,
        result: Ok(page),
    });
    assert_eq!(kinds(&reply), ["commit"]);
    (host, ticket)
}

fn submit(ticket: Ticket) -> Event {
    Event::Search {
        ticket,
        x: 15,
        y: 0,
        text: "a+b & c".into(),
    }
}

#[test]
fn clicks_do_not_submit_and_a_replaced_frame_cannot_send() {
    let (mut host, ticket) = form(SEARCH, "\u{1f}get:q://index.example.org/");
    assert_eq!(
        host.tab.recipient(ticket, 15, 0).as_deref(),
        Some("https://index.example.org")
    );
    assert!(host.tab.recipient(ticket, 0, 0).is_none());
    assert!(
        host.send(Event::Activate {
            document: ticket.document,
            operation: ticket.operation,
            x: 15,
            y: 0
        })
        .is_empty()
    );
    assert!(
        host.send(submit(Ticket {
            operation: ticket.operation + 1,
            ..ticket
        }))
        .is_empty()
    );
    host.send(Event::Scroll {
        document: ticket.document,
        offset: 1,
    });
    assert!(host.send(submit(ticket)).is_empty());
    host.go("/b");
    host.settle();
    assert!(host.send(submit(ticket)).is_empty());
}

#[test]
fn a_renderer_cannot_authorize_a_search() {
    for (bits, target) in [
        (0, "\u{1f}get:q:/find"),
        (SEARCH, "\u{1f}get:password:/find"),
        (SEARCH, "\u{1f}get:q://localhost/"),
        (SEARCH, "next"),
    ] {
        let (mut host, ticket) = form(bits, target);
        assert!(host.tab.recipient(ticket, 15, 0).is_none());
        assert!(host.send(submit(ticket)).is_empty());
    }
}

#[test]
fn failed_search_never_offers_retry_or_includes_text_in_an_error() {
    let (mut host, ticket) = form(SEARCH, "\u{1f}get:q:find");
    let effects = host.send(submit(ticket));
    let [Effect::Open { url, .. }] = effects.as_slice() else {
        panic!()
    };
    assert_eq!(url.as_str(), "https://fixture.test/dir/find?q=a%2Bb+%26+c");
    assert!(host.send(submit(ticket)).is_empty());
    assert_eq!(host.tab.pending().unwrap(), "https://fixture.test/dir/find");
    let fail = host.answer(true, 0, false);
    let (_, label, retry) = failure(&fail);
    assert_eq!(label, Some("https://fixture.test/dir/find"));
    assert_eq!(retry, None);
}

#[test]
fn a_result_returns_from_memory_and_is_never_submitted_again() {
    for end in [None, Some("https://fixture.test/results")] {
        let (mut host, ticket) = form(SEARCH, "\u{1f}get:query:search");
        host.send(submit(ticket));
        if let Some(end) = end {
            host.send(broker(
                &host,
                1,
                Ok(received(end, MediaType::Html, b"<p>Results")),
            ));
            host.waiting.remove(0);
        }
        host.settle();
        let result = host.url().to_owned();
        assert!(host.send(Event::Reload).is_empty());
        host.load("/b");
        // Only a raster runs, so no words leave a second time.
        assert_eq!(kinds(&host.send(Event::Back)), ["raster"]);
        host.settle();
        assert_eq!(host.url(), result);
        host.load("/c");
        host.send(Event::Back);
        // Giving up the copy gives up the entry as well.
        assert_eq!(kinds(&host.send(Event::Stop)), ["cancel"]);
        assert_eq!(kinds(&host.send(Event::Back)), ["raster"]);
        host.settle();
        assert_eq!(host.url(), "https://fixture.test/dir/start");
    }
}

#[test]
fn a_result_that_left_memory_leaves_history() {
    let (mut host, ticket) = form(SEARCH, "\u{1f}get:query:search");
    host.send(submit(ticket));
    host.settle();
    for n in 0..8 {
        host.load(&format!("/{n}"));
    }
    while host.tab.can_go_back() {
        host.send(Event::Back);
        host.settle();
        assert!(!host.url().contains("query="));
    }
    assert_eq!(host.url(), "https://fixture.test/dir/start");
}

#[test]
fn a_result_link_opens_its_destination_but_never_a_private_one() {
    let wrapper = "https://duckduckgo.com/l/?uddg=https%3A%2F%2F127.0.0.1%2Fpage&rut=1";
    for (link, opened) in [
        (
            "//duckduckgo.com/l/?uddg=https%3A%2F%2Fa.example.org%2Fpage&rut=1",
            "https://a.example.org/page",
        ),
        // A destination this browser refuses leaves the public wrapper.
        (wrapper, wrapper),
    ] {
        let (mut host, ticket) = form(0, link);
        let effects = host.send(Event::Activate {
            document: ticket.document,
            operation: ticket.operation,
            x: 15,
            y: 0,
        });
        let [Effect::Open { url, .. }] = &effects[..] else {
            panic!("{:?}", kinds(&effects))
        };
        assert_eq!(url.as_str(), opened);
    }
}
