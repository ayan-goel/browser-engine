//! Every page through a confirming pool, before any signing.
use super::site::{LOGO, ORIGIN, PAGE, SHEET};
use broker::ipc::{Budget, Error, LeaseState};
use broker::pool::Pool;
use resources::Subresource::{Image, Style};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

extern "C" fn accept(pid: i32) -> bool {
    pid > 0
}

pub fn run() {
    let pool = Pool::confirmed(&std::env::current_exe().unwrap(), accept).unwrap();
    let stop = AtomicBool::new(false);
    let mut tab = pool.client(1).unwrap();
    let mut document = 0;
    for first in ["/", "/moved"] {
        document += 1;
        let page = tab.navigate(document, &address(first), &stop).unwrap();
        assert_eq!(page.final_url.as_str(), address("/"));
        assert!(page.body == PAGE);
        let sheet = tab.fetch(document, Style, "style.css", &stop).unwrap();
        assert!(sheet.body == SHEET);
        let logo = tab.fetch(document, Image, "logo.png", &stop).unwrap();
        assert!(logo.body == LOGO);
        tab.close().unwrap();
    }
    for (path, expected) in [
        ("/away", Error::Policy),
        ("/plain", Error::Policy),
        ("/loop", Error::Policy),
        ("/private", Error::Policy),
        ("/peer", Error::Policy),
        ("/certificate", Error::Certificate),
        ("/expired", Error::Certificate),
        ("/large", Error::Limit),
        ("/refresh", Error::Policy),
        ("/unknown", Error::Policy),
        ("/partial", Error::Policy),
        ("/status", Error::HttpStatus(503)),
    ] {
        document += 1;
        let result = tab.navigate(document, &address(path), &stop);
        assert_eq!(result.err(), Some(expected), "{path}");
        assert!(tab.terminal(document).is_some() && !tab.occupied());
    }

    document += 1;
    tab.navigate(document, &address("/heavy"), &stop).unwrap();
    let sheet = tab.fetch(document, Style, "style.css", &stop);
    assert_eq!(sheet.err(), Some(Error::Oversize));
    assert!(tab.fetch(document, Image, "logo.png", &stop).is_ok());
    tab.close().unwrap();

    document += 1;
    tab.navigate(document, &address("/foreign"), &stop).unwrap();
    for name in ["https://other.test/a.css", "http://fixture.test/c.css"] {
        let refused = tab.fetch(document, Style, name, &stop);
        assert_eq!(refused.err(), Some(Error::Denied));
    }
    let moved = tab.fetch(document, Style, "moved.css", &stop);
    assert_eq!(moved.err(), Some(Error::Policy));
    assert!(tab.fetch(document, Image, "logo.png", &stop).is_ok());
    tab.close().unwrap();

    slow(&mut tab, document + 1);
    // A repeated part and an unplanned one end the child without a reply,
    // and the pool admits nothing more. This proves that the ledger counts.
    for (first, repeat) in [("/", "style.css"), ("/extra", "logo.png")] {
        let pool = Pool::confirmed(&std::env::current_exe().unwrap(), accept).unwrap();
        let mut tab = pool.client(1).unwrap();
        tab.navigate(1, &address(first), &stop).unwrap();
        if first == "/" {
            tab.fetch(1, Style, repeat, &stop).unwrap();
        }
        let kind = if first == "/" { Style } else { Image };
        let end = tab.fetch(1, kind, repeat, &stop).err().unwrap();
        assert!(matches!(end, Error::Cleanup { .. }), "{end:?}");
        assert_eq!(tab.terminal(1).unwrap().status.code(), Some(90));
        let next = tab.navigate(2, &address("/"), &stop);
        assert_eq!(next.err(), Some(Error::Untrusted));
    }
}

fn slow(tab: &mut broker::pool::Client<'_>, document: u64) {
    let stop = AtomicBool::new(false);
    let start = Instant::now();
    let result = tab.navigate(document, &address("/trickle"), &stop);
    assert_eq!(result.err(), Some(Error::Timeout));
    let took = start.elapsed();
    assert!((Duration::from_secs(9)..Duration::from_secs(13)).contains(&took));

    let start = Instant::now();
    let caller = |_| {
        if start.elapsed() > Duration::from_millis(100) {
            LeaseState::Stopped
        } else {
            LeaseState::Live
        }
    };
    let budget = Budget::leased_public(&stop, &caller);
    let held = tab.navigate_with(document + 1, &address("/hold"), budget);
    assert_eq!(held.err(), Some(Error::Cancelled));
    assert!(start.elapsed() < Duration::from_secs(1) && !tab.occupied());
}

fn address(path: &str) -> String {
    format!("{ORIGIN}{path}")
}
