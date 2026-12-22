use broker::ipc::{Error, Tab};
use resources::{MediaType, Subresource};
use std::sync::atomic::AtomicBool;

pub fn run() {
    let path = std::env::current_exe().unwrap();
    let mut tab = Tab::new(7, &path).unwrap();
    let stop = AtomicBool::new(false);
    let url = "https://FIXTURE.test:443/old/start#sample";
    let page = tab.navigate(8, url, &stop).unwrap();
    assert_eq!(page.media, MediaType::Html);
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
    assert!(sheet.body == include_bytes!("../../../../tests/fixtures/color.css"));
    for name in [
        "https://other.test/pattern.png",
        "//fixture.test:8443/x",
        "file:///tmp/x",
    ] {
        assert!(matches!(
            tab.fetch(8, Subresource::Image, name, &stop),
            Err(Error::Denied)
        ));
    }
    assert!(matches!(
        tab.fetch(8, Subresource::Style, "pattern.png", &stop),
        Err(Error::Failed)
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
    tab.navigate(10, "https://fixture.test/color.html", &stop)
        .unwrap();
    tab.close().unwrap();
    cancellation(&mut tab);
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
    for _ in 0..64 {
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
