use broker::ipc::{Error, Tab};
use resources::{MediaType, Subresource};
use std::sync::atomic::AtomicBool;

#[path = "lease.rs"]
mod lease;

pub fn run() {
    let path = std::env::current_exe().unwrap();
    let mut tab = Tab::new(7, &path).unwrap();
    let stop = AtomicBool::new(false);
    let url = "https://FIXTURE.test:443/old/start#sample";
    let marker = super::marker::Marker::arm();
    let page = tab.navigate(8, url, &stop).unwrap();
    marker.check();
    assert_eq!(page.media, MediaType::Html);
    assert_eq!((page.tab, page.document, page.sequence), (7, 8, 1));
    assert_eq!(page.role, None);
    assert_eq!(page.final_url.as_str(), "https://fixture.test/color.html");
    assert!(page.body == include_bytes!("../../../../tests/fixtures/color.html"));
    assert!(matches!(
        tab.fetch(7, Subresource::Style, "color.css", &stop),
        Err(Error::Stale)
    ));
    // The synthetic redirect lands at /color.html. Only its final directory
    // contains the fixtures, so a caller-supplied or initial base would fail.
    let sheet = tab
        .fetch(8, Subresource::Style, "./color.css", &stop)
        .unwrap();
    assert_eq!(sheet.media, MediaType::Css);
    assert_eq!(sheet.final_url.as_str(), "https://fixture.test/color.css");
    assert_eq!(sheet.role, Some(Subresource::Style));
    assert!(sheet.body == include_bytes!("../../../../tests/fixtures/color.css"));
    for name in [
        "https://other.test/pattern.png",
        "//fixture.test:8443/x",
        "file:///tmp/x",
        "pattern.png?private",
        "#local",
    ] {
        assert!(matches!(
            tab.fetch(8, Subresource::Image, name, &stop),
            Err(Error::Denied)
        ));
    }
    let moved = tab
        .fetch(8, Subresource::Style, "old/sheet#sample", &stop)
        .unwrap();
    assert_eq!(moved.final_url, sheet.final_url);
    assert_eq!(moved.sequence, sheet.sequence + 1);
    assert!(moved.body == sheet.body);
    assert!(matches!(
        tab.fetch(8, Subresource::Style, "pattern.png", &stop),
        Err(Error::Policy)
    ));
    assert!(matches!(
        tab.fetch(8, Subresource::Image, "absent.png", &stop),
        Err(Error::Missing)
    ));
    for (name, media, bytes) in [
        (
            "pattern.png",
            MediaType::Png,
            &include_bytes!("../../../../tests/fixtures/pattern.png")[..],
        ),
        (
            "pattern.gif",
            MediaType::Gif,
            include_bytes!("../../../../tests/fixtures/pattern.gif"),
        ),
        (
            "pattern.jpg",
            MediaType::Jpeg,
            include_bytes!("../../../../tests/fixtures/pattern.jpg"),
        ),
    ] {
        let image = tab.fetch(8, Subresource::Image, name, &stop).unwrap();
        assert_eq!(image.media, media);
        assert_eq!(image.final_url.request_target(), format!("/{name}"));
        assert!(image.body == bytes);
    }
    assert!(matches!(tab.navigate(8, url, &stop), Err(Error::Stale)));
    assert!(matches!(
        tab.navigate(9, "https://other.test/", &stop),
        Err(Error::Denied)
    ));
    assert!(matches!(
        tab.fetch(8, Subresource::Style, "color.css", &stop),
        Err(Error::Stale)
    ));
    assert!(tab.terminal(8).is_some());
    assert!(tab.terminal(9).is_none());
    tab.navigate(10, "https://fixture.test/color.html", &stop)
        .unwrap();
    tab.close().unwrap();
    cancellation(&mut tab);
    failures(&mut tab);
    redirect_peers();
    lease::check();
}

fn cancellation(tab: &mut Tab) {
    let url = "https://fixture.test/color.html";
    let stop = AtomicBool::new(false);
    tab.navigate(11, url, &stop).unwrap();
    assert!(matches!(
        tab.fetch(11, Subresource::Image, "cancel.png", &stop),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        tab.fetch(11, Subresource::Image, "pattern.gif", &stop),
        Err(Error::Stale)
    ));
    tab.navigate(12, url, &stop).unwrap();
    let stopped = AtomicBool::new(true);
    assert!(matches!(
        tab.fetch(12, Subresource::Style, "color.css", &stopped),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        tab.fetch(12, Subresource::Style, "color.css", &stop),
        Err(Error::Stale)
    ));
    tab.navigate(13, url, &stop).unwrap();
    for _ in 0..128 {
        assert!(matches!(
            tab.fetch(13, Subresource::Image, "https://other.test/x", &stop),
            Err(Error::Denied)
        ));
    }
    assert!(matches!(
        tab.fetch(13, Subresource::Image, "pattern.jpg", &stop),
        Err(Error::Limit)
    ));
    tab.close().unwrap();
}

fn failures(tab: &mut Tab) {
    let stop = AtomicBool::new(false);
    let mut document = 14;
    for (path, error) in [
        ("wrong-cert", Error::Certificate),
        ("status", Error::HttpStatus(503)),
        ("transport", Error::Transport),
        ("policy", Error::Policy),
        ("protocol", Error::Protocol),
        ("cross-origin", Error::Policy),
        ("query-redirect", Error::Policy),
        ("color.html?private", Error::Denied),
    ] {
        let target = format!("https://fixture.test/{path}");
        assert_eq!(tab.navigate(document, &target, &stop).err(), Some(error));
        assert_eq!(
            tab.fetch(document, Subresource::Image, "pattern.png", &stop)
                .err(),
            Some(Error::Stale)
        );
        document += 1;
    }

    tab.navigate(document, "https://fixture.test/color.html", &stop)
        .unwrap();
    assert_eq!(
        tab.fetch(document, Subresource::Image, "stall.png", &stop)
            .err(),
        Some(Error::Timeout)
    );
    assert_eq!(
        tab.fetch(document, Subresource::Image, "pattern.png", &stop)
            .err(),
        Some(Error::Stale)
    );
}

fn redirect_peers() {
    let mut tab = Tab::new(9, &std::env::current_exe().unwrap()).unwrap();
    let stop = AtomicBool::new(false);
    let valid = "https://fixture.test/recheck/valid#local";
    for (document, path) in [(1, "mixed"), (3, "mismatch")] {
        let target = format!("https://fixture.test/recheck/{path}");
        assert_eq!(
            tab.navigate(document, &target, &stop).err(),
            Some(Error::Policy),
            "{path}"
        );
        assert_eq!(
            tab.fetch(document, Subresource::Style, "color.css", &stop)
                .err(),
            Some(Error::Stale)
        );
        // A different, valid URL cannot revive a failed generation.
        assert_eq!(
            tab.navigate(document, valid, &stop).err(),
            Some(Error::Stale)
        );

        let page = tab.navigate(document + 1, valid, &stop).unwrap();
        assert_eq!(
            (page.tab, page.document, page.sequence),
            (9, document + 1, 1)
        );
        assert_eq!(page.role, None);
        assert_eq!(page.media, MediaType::Html);
        assert_eq!(page.final_url.as_str(), "https://fixture.test/color.html");
        assert!(page.body == include_bytes!("../../../../tests/fixtures/color.html"));
    }
    tab.close().unwrap();
}
