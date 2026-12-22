use protocol::{Error, Failure, Operation, RasterRequest, RasterTab, Resource};
use std::path::Path;

fn tab() -> RasterTab {
    RasterTab::new(8, Path::new(env!("CARGO_BIN_EXE_fixture-worker"))).unwrap()
}

fn id(n: u64) -> Operation {
    Operation::new(8, n, 100 + n).unwrap()
}

fn request(html: &str) -> RasterRequest {
    RasterRequest {
        width: 96,
        height: 64,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    }
}

#[test]
fn sheet_and_image_names_are_exact_and_typed() {
    let mut tab = tab();
    let html = "<link rel=stylesheet href='./s'><body><a href='p#x'><img src=i></a>";
    let mut req = request(html);
    req.resources.insert(
        "./s".into(),
        Resource::Sheet("body{margin:0}html{height:64px;background:#123456}".into()),
    );
    req.resources.insert(
        "i".into(),
        Resource::Image(include_bytes!("../../../tests/fixtures/pattern.png").to_vec()),
    );
    tab.start(id(1), req).unwrap();
    tab.finish(id(1)).unwrap();
    let frame = tab.frame().unwrap();
    assert_eq!(frame.hit_test(95, 59), Some("p#x"));
    assert_eq!(frame.hit_test(95, 60), None);
    assert_eq!(&frame.rgba[60 * 96 * 4..][..4], &[0x12, 0x34, 0x56, 255]);
    assert_ne!(&frame.rgba[..4], &[0x12, 0x34, 0x56, 255]);

    let mut req = request(html);
    req.resources.insert(
        "s".into(),
        Resource::Sheet("html{height:64px;background:red}".into()),
    );
    req.resources.insert(
        "i".into(),
        Resource::Sheet("html{height:64px;background:blue}".into()),
    );
    tab.start(id(2), req).unwrap();
    tab.finish(id(2)).unwrap();
    let frame = tab.frame().unwrap();
    assert_eq!(frame.hit_test(0, 0), None);
    assert!(frame.rgba.iter().all(|&b| b == 255));
}

#[test]
fn unsafe_targets_are_inert_and_bad_images_preserve_alt_text() {
    let mut tab = tab();
    for (n, href) in ["javascript:run", "//host", "file:///x", "a&#10;b", "#ok"]
        .iter()
        .enumerate()
    {
        let mut req = request(&format!(
            "<body style='margin:0'><a href='{href}'><img src=x alt=ok></a>"
        ));
        req.resources
            .insert("x".into(), Resource::Image(vec![1, 2, 3]));
        let op = id(n as u64 + 1);
        tab.start(op, req).unwrap();
        tab.finish(op).unwrap();
        let frame = tab.frame().unwrap();
        assert!(frame.rgba.iter().any(|&b| b != 255));
        let expected = (*href == "#ok").then_some("#ok");
        assert_eq!(frame.hit_test(1, 1), expected);
        assert!(
            frame
                .hits
                .iter()
                .all(|hit| hit.target.as_deref() == expected)
        );
    }
}

#[test]
fn single_use_identity_preserves_prior_pixels_through_stop_and_failure() {
    let mut tab = tab();
    tab.start(id(1), request("obsolete")).unwrap();
    tab.start(id(2), request("new")).unwrap();
    assert_eq!(tab.finish(id(1)), Err(Error::Unauthorized));
    let mut bad = request("");
    bad.height = 2049;
    assert_eq!(tab.start(id(3), bad), Err(Error::Limit));
    tab.finish(id(2)).unwrap();
    let first = tab.frame().unwrap().rgba.clone();
    tab.start(id(3), request("cancel")).unwrap();
    tab.cancel(id(3)).unwrap();
    assert_eq!(tab.finish(id(3)), Err(Error::Unauthorized));
    assert_eq!(tab.start(id(3), request("reuse")), Err(Error::Unauthorized));
    tab.start(id(4), request(&"<div>".repeat(257))).unwrap();
    assert_eq!(tab.finish(id(4)), Err(Error::Rejected(Failure::Document)));
    assert_eq!(tab.frame().unwrap().rgba, first);
    tab.start(id(5), request("recovered")).unwrap();
    tab.finish(id(5)).unwrap();
    assert_ne!(tab.frame().unwrap().rgba, first);
}

#[test]
fn repeated_styles_are_charged_at_each_lookup() {
    let mut tab = tab();
    for n in 1..=3 {
        let mut req = request(
            "<link rel=stylesheet href=x><link rel=stylesheet href=x><link rel=stylesheet href=y>",
        );
        req.resources
            .insert("x".into(), Resource::Sheet(" ".repeat(32767)));
        req.resources
            .insert("y".into(), Resource::Sheet(" ".repeat(n)));
        let op = id(n as u64);
        tab.start(op, req).unwrap();
        let result = tab.finish(op);
        if n == 3 {
            assert_eq!(result, Err(Error::Rejected(Failure::Layout)));
        } else {
            result.unwrap();
        }
    }
}

#[test]
fn largest_viewport_and_failed_layout_do_not_publish_partial_results() {
    let mut tab = tab();
    let mut req = request("<body style='margin:0;height:2048px;background:#123456'>");
    req.width = 2048;
    req.height = 2048;
    tab.start(id(1), req).unwrap();
    tab.finish(id(1)).unwrap();
    let pixels = &tab.frame().unwrap().rgba;
    assert_eq!(pixels.len(), 16 * 1024 * 1024);
    assert_eq!(&pixels[pixels.len() - 4..], &[0x12, 0x34, 0x56, 255]);

    // One long target per line fills the metadata budget well before the
    // region count. The worker must report an empty failure, never pixels.
    let mut req = request(&format!(
        "<body style='margin:0;font-size:2px;line-height:3px'><a href='{}'>{}",
        "a".repeat(256),
        "x<br>".repeat(300)
    ));
    req.height = 1024;
    tab.start(id(2), req).unwrap();
    assert_eq!(tab.finish(id(2)), Err(Error::Rejected(Failure::Layout)));
    assert_eq!(tab.frame().unwrap().width, 2048);
}

#[test]
fn unsupported_document_policy_cannot_replace_a_checked_frame() {
    let mut tab = tab();
    tab.start(id(1), request("<body>good")).unwrap();
    tab.finish(id(1)).unwrap();
    let previous = tab.frame().unwrap().rgba.clone();
    for (i, source) in [
        "<meta charset=iso-8859-1>",
        "<meta http-equiv=Content-Security-Policy content=none>",
        "<base href='/other/'>",
    ]
    .into_iter()
    .enumerate()
    {
        let op = id(i as u64 + 2);
        tab.start(op, request(source)).unwrap();
        assert_eq!(tab.finish(op), Err(Error::Rejected(Failure::Document)));
        assert!(tab.frame().unwrap().rgba == previous);
    }
}
