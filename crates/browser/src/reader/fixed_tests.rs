use super::*;
use engine::{css, styled};

fn scrolled() -> Reader {
    let mut reader = Reader::new().unwrap();
    reader.viewport.resize(200., 100.);
    for _ in 0..10 {
        reader.viewport.adjust("zoom-in");
    }
    // At 2× zoom a 20 CSS px fixed link covers 40 view points.
    // The document link below it must remain reachable outside that box.
    let source = b"<body style='margin:0'><a href=guide.html style='display:block;position:fixed;width:20px;height:20px;background:blue'></a>\
        <div style='height:100px'></div><a href=color.html style='display:block;height:40px;background:red'></a><div style='height:150px'></div>";
    let doc = html::parse([source.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    reader.scene = styled::layout(&doc, &styles, reader.viewport.width(), &|_, _| 10.);
    reader.scroll_to(100.);
    assert_eq!(reader.snapshot().scroll, 100.);
    reader
}

#[test]
fn fixed_click_uses_the_same_scroll_as_paint_at_zoom() {
    for (x, y, name) in [
        (39., 39., "guide.html"),
        (40., 39., "color.html"),
        (39., 40., "color.html"),
    ] {
        let mut reader = scrolled();
        let measure = |_: &str, _: Font| 10.;
        reader.event("click", x, -1., &measure);
        assert!(!reader.snapshot().can_back);
        reader.event("click", x, y, &measure);
        assert_eq!(reader.snapshot().url, format!("fixture://reader/{name}"));
    }
}

#[test]
fn fixed_focus_preserves_scroll_and_document_focus_still_reveals() {
    let mut reader = scrolled();
    let measure = |_: &str, _: Font| 10.;
    reader.event("next", 0., 0., &measure);
    assert_eq!(reader.snapshot().focus, Some(0));
    assert_eq!(reader.snapshot().scroll, 100.);
    reader.scroll_to(200.);
    reader.event("next", 0., 0., &measure);
    assert_eq!(reader.snapshot().focus, Some(1));
    assert_eq!(reader.snapshot().scroll, 87.5);
}
