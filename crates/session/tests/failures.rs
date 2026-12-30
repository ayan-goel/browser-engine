mod support;
use protocol::{Phase, References};
use resources::MediaType;
use session::{BrokerFailure, Counter, Effect, Event, Reason, Tab};
use support::effects::{broker, failure, kinds};
use support::{Host, SMALL, received, size};

#[test]
fn a_refused_address_replaces_the_load_without_repeating_the_text() {
    for (address, shown) in [
        ("two words", None),
        ("ftp://fixture.test/", None),
        ("https://me@fixture.test/", None),
        ("https://127.0.0.1/", None),
        (
            "fixture://reader/index.html",
            Some("fixture://reader/index.html"),
        ),
        (
            "https://fixture.test:25/x?private#y",
            Some("https://fixture.test:25/x"),
        ),
    ] {
        let mut host = Host::new();
        host.load("/a");
        host.go("/b");
        let effects = host.send(Event::Navigate {
            address: address.into(),
        });
        assert_eq!(kinds(&effects), ["cancel", "fail"], "{address}");
        assert_eq!(failure(&effects), (Reason::Address, shown, None));
        assert_eq!(host.url(), "https://fixture.test/a");
    }
}

#[test]
fn each_broker_failure_has_one_reason_and_only_some_offer_a_retry() {
    use BrokerFailure as F;
    for (cause, reason, retry) in [
        (F::Denied, Reason::Address, false),
        (F::Dns, Reason::Dns, true),
        (F::Transport, Reason::Connection, true),
        (F::Protocol, Reason::Connection, true),
        (F::Certificate, Reason::Certificate, false),
        (F::Status(503), Reason::Status(503), true),
        (F::Policy, Reason::Unsupported, false),
        (F::Limit, Reason::TooLarge, false),
        (F::Timeout, Reason::TimedOut, true),
        (F::Lost, Reason::Unavailable, true),
    ] {
        let mut host = Host::new();
        host.load("/a");
        host.go("/b?private#x");
        let effects = host.send(broker(&host, 1, Err(cause)));
        assert_eq!(kinds(&effects), ["cancel", "fail"]);
        let (found, shown, offer) = failure(&effects);
        assert_eq!((found, offer.is_some()), (reason, retry));
        assert_eq!(shown, Some("https://fixture.test/b"));
        assert_eq!(host.url(), "https://fixture.test/a");
    }
}

#[test]
fn a_failed_resource_is_left_out_unless_the_broker_has_stopped() {
    let html = || received("https://fixture.test/a", MediaType::Html, b"");
    let outcomes = [
        (Err(BrokerFailure::Status(404)), Ok(Reason::Status(404))),
        (Err(BrokerFailure::Certificate), Ok(Reason::Certificate)),
        (Ok((MediaType::Png, "a.css")), Ok(Reason::Unsupported)),
        (
            Ok((MediaType::Css, "a.css#fragment")),
            Err(Reason::Unavailable),
        ),
        (Err(BrokerFailure::Timeout), Ok(Reason::TimedOut)),
        (Err(BrokerFailure::Protocol), Ok(Reason::Connection)),
        (Err(BrokerFailure::Limit), Err(Reason::TooLarge)),
        (Err(BrokerFailure::Lost), Err(Reason::Unavailable)),
        (
            Ok((MediaType::Css, "https://93.184.216.34/a")),
            Err(Reason::Unavailable),
        ),
    ];
    for (reply, expected) in outcomes {
        let mut host = Host::new();
        host.go("/a");
        host.send(broker(&host, 1, Ok(html())));
        host.waiting.remove(0);
        host.answer(true, 0, true);
        let reply = reply.map(|(media, name)| {
            let base = html().final_url;
            let url = base.join(name).unwrap();
            received(url.as_str(), media, b"p{}")
        });
        let effects = host.send(broker(&host, 2, reply));
        match expected {
            Ok(reason) => {
                assert_eq!(kinds(&effects), ["omit", "scan"]);
                assert!(matches!(&effects[0], Effect::Omit { reason: r, .. } if *r == reason));
            }
            Err(reason) => {
                assert_eq!(kinds(&effects), ["cancel", "fail"]);
                assert_eq!(failure(&effects).0, reason);
            }
        }
    }
}

#[test]
fn a_document_must_match_the_request_and_fit() {
    let long = vec![b' '; protocol::PageRequest::MAX_HTML + 1];
    for (url, media, body, reason) in [
        (
            "https://93.184.216.34/a",
            MediaType::Html,
            &b""[..],
            Reason::Unavailable,
        ),
        (
            "https://fixture.test/a#x",
            MediaType::Html,
            b"",
            Reason::Unavailable,
        ),
        (
            "https://fixture.test/a",
            MediaType::Css,
            b"",
            Reason::Unsupported,
        ),
        (
            "https://fixture.test/a",
            MediaType::Html,
            &long,
            Reason::TooLarge,
        ),
    ] {
        let mut host = Host::new();
        host.go("/a");
        let effects = host.send(broker(&host, 1, Ok(received(url, media, body))));
        assert_eq!(failure(&effects).0, reason);
    }
    for (names, reason) in [
        (
            (0..129).map(|n| format!("{n}.css")).collect(),
            Reason::TooLarge,
        ),
        (vec!["a.css".into(), "a.css".into()], Reason::Renderer),
        (vec!["javascript:x".into()], Reason::Renderer),
        (vec!["a\nb.css".into()], Reason::Renderer),
    ] {
        let mut host = Host::new();
        host.go("/a");
        host.answer(true, 0, true);
        let ticket = host.waiting[0].0;
        let effects = host.send(Event::Scanned {
            ticket,
            result: Ok(References { names }),
        });
        assert_eq!(kinds(&effects), ["cancel", "fail"]);
        assert_eq!(failure(&effects).0, reason);
    }
}

#[test]
fn tabs_share_both_counters_and_exhaustion_refuses_work() {
    let (documents, renders) = (Counter::default(), Counter::after(u64::MAX - 1));
    let open = || Tab::new(1, size(SMALL), documents.clone(), renders.clone()).unwrap();
    let mut tabs = [open(), open()];
    let mut scans = vec![];
    for (index, tab) in tabs.iter_mut().enumerate() {
        let address = "https://fixture.test/a".to_owned();
        let effects = tab.handle(Event::Navigate { address });
        let Effect::Open { ticket, .. } = effects[0] else {
            panic!("expected an open")
        };
        assert_eq!(ticket.document, index as u64 + 1);
        let page = received("https://fixture.test/a", MediaType::Html, b"");
        scans.push(tab.handle(Event::Broker {
            ticket,
            result: Ok(page),
        }));
    }
    assert!(matches!(
        scans[0][0],
        Effect::Scan { ticket, phase: Phase::Sheets, .. } if ticket.operation == u64::MAX
    ));
    assert_eq!(failure(&scans[1]).0, Reason::Unavailable);

    let mut last = Tab::new(1, size(SMALL), Counter::after(u64::MAX), Counter::default()).unwrap();
    let address = "https://fixture.test/a".to_owned();
    let effects = last.handle(Event::Navigate { address });
    assert_eq!(kinds(&effects), ["fail"]);
}

#[test]
fn a_sheet_query_reaches_the_broker_but_never_the_omission_notice() {
    let mut tab = Tab::new(1, size(SMALL), Counter::default(), Counter::default()).unwrap();
    let address = "https://fixture.test/a";
    let actions = tab.handle(Event::Navigate {
        address: address.into(),
    });
    let Effect::Open { ticket, .. } = actions[0] else {
        panic!("expected open")
    };
    let page = received(
        address,
        MediaType::Html,
        b"<link rel=stylesheet href='a.css?v=abc'>",
    );
    let actions = tab.handle(Event::Broker {
        ticket,
        result: Ok(page),
    });
    let Effect::Scan { ticket, .. } = actions[0] else {
        panic!("expected scan")
    };
    let effects = tab.handle(Event::Scanned {
        ticket,
        result: Ok(References {
            names: vec!["a.css?v=abc".into()],
        }),
    });
    let Effect::Fetch {
        ticket, ref name, ..
    } = effects[0]
    else {
        panic!("expected sheet")
    };
    assert_eq!(name, "a.css?v=abc");
    let effects = tab.handle(Event::Broker {
        ticket,
        result: Err(BrokerFailure::Status(404)),
    });
    assert!(matches!(&effects[0], Effect::Omit{name,..} if name=="a.css"));
}

#[test]
fn a_moved_document_commits_and_resolves_under_its_last_address() {
    let mut host = Host::new();
    host.go("/a#part");
    let page = received("https://www.other.test/b", MediaType::Html, b"");
    let effects = host.send(broker(&host, 1, Ok(page)));
    assert_eq!(kinds(&effects), ["scan"]);
    host.waiting.remove(0);
    host.settle();
    assert_eq!(host.url(), "https://www.other.test/b#part");
}
