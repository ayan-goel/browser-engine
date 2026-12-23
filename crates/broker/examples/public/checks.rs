//! The app's pool against this executable, before any signing.
use broker::ipc::{Budget, Error, LeaseState};
use broker::pool::Pool;
use resources::{MediaType, Subresource};
use std::sync::Barrier;
use std::sync::atomic::{AtomicBool, Ordering};

const PAGE: &str = "https://fixture.test/color.html";

pub fn run() {
    let pool = Pool::public(&std::env::current_exe().unwrap()).unwrap();
    let stop = AtomicBool::new(false);
    let mut tab = pool.client(3).unwrap();
    let page = tab
        .navigate(5, "https://fixture.test/old/start#sample", &stop)
        .unwrap();
    assert_eq!(page.media, MediaType::Html);
    assert_eq!(page.final_url.as_str(), PAGE);
    let sheet = tab
        .fetch(5, Subresource::Style, "color.css", &stop)
        .unwrap();
    assert_eq!(sheet.media, MediaType::Css);
    // This wire follows a redirect that adds a query. No peer answers there,
    // so the refusal comes from the child and not from the host.
    let mut other = pool.client(4).unwrap();
    let error = other.navigate(6, "https://fixture.test/query-redirect", &stop);
    assert_eq!(error.err(), Some(Error::Denied));
    for (document, url, expected) in [
        (7, "https://absent.test/", Error::Dns),
        (8, "https://fixture.test/wrong-cert", Error::Certificate),
        (9, "https://fixture.test/status", Error::HttpStatus(503)),
        (10, "https://fixture.test/transport", Error::Transport),
        (11, "http://fixture.test/", Error::Denied),
    ] {
        assert_eq!(other.navigate(document, url, &stop).err(), Some(expected));
        assert!(!other.occupied());
    }
    other
        .navigate(12, "https://fixture.test/csp", &stop)
        .unwrap();
    assert_eq!(other.style_blocks(12), Ok(3));
    assert_eq!(other.style_blocks(11), Err(Error::Stale));
    assert_eq!(
        other
            .fetch(12, Subresource::Style, "color.css", &stop)
            .err(),
        Some(Error::Policy)
    );
    assert!(other.terminal(12).is_none());
    other.close().unwrap();
    assert!(other.terminal(12).unwrap().peak_bytes > 0);
    assert!(tab.terminal(5).is_none());
    assert_eq!(other.style_blocks(12), Err(Error::Stale));
    concurrent(&pool);
    // The first tab kept its child through all of that.
    assert!(
        tab.fetch(5, Subresource::Image, "pattern.png", &stop)
            .is_ok()
    );
    tab.close().unwrap();
}

/// Stalled loads in six tabs must not delay another tab.
fn concurrent(pool: &Pool) {
    let (release, ready) = (&AtomicBool::new(false), &Barrier::new(7));
    std::thread::scope(|scope| {
        let stalled: Vec<_> = (0..6)
            .map(|n| {
                scope.spawn(move || {
                    let stop = AtomicBool::new(false);
                    let mut tab = pool.client(20 + n).unwrap();
                    tab.navigate(1, PAGE, &stop).unwrap();
                    let caller = |_| {
                        if release.load(Ordering::Acquire) {
                            LeaseState::Stopped
                        } else {
                            LeaseState::Live
                        }
                    };
                    ready.wait();
                    let budget = Budget::leased_public(&stop, &caller);
                    let held = tab.fetch_with(1, Subresource::Image, "held.png", budget);
                    assert_eq!(held.err(), Some(Error::Cancelled));
                    assert!(!tab.occupied());
                })
            })
            .collect();
        ready.wait();
        let stop = AtomicBool::new(false);
        let mut free = pool.client(40).unwrap();
        free.navigate(1, "https://fixture.test:8443/color.html", &stop)
            .unwrap();
        assert!(stalled.iter().all(|worker| !worker.is_finished()));
        release.store(true, Ordering::Release);
    });
}
