use super::*;

fn measure(text: &str, font: Font) -> f64 {
    // Fixed advances keep line breaks independent of installed system fonts.
    text.chars().count() as f64 * font.size * 0.52
}

fn open() -> Reader {
    let mut reader = Reader::new().unwrap();
    reader.event("resize", 360., 350., &measure);
    reader
}

#[test]
fn native_pipeline_excludes_metadata_and_reflows_without_reparsing() {
    let mut reader = open();
    let old = reader.doc.root();
    let narrow = reader.scene.height;
    let frame = reader.snapshot();
    assert_eq!(frame.title, "Reading the web");
    let visible: String = frame
        .scene
        .runs
        .iter()
        .map(|run| run.text.as_str())
        .collect();
    assert!(!visible.contains("unrendered"));
    assert!(visible.contains("world"));
    reader.event("resize", 1100., 700., &measure);
    assert!(reader.scene.height < narrow);
    assert_eq!(reader.doc.root(), old);
}

#[test]
fn wrapped_link_only_responds_inside_visible_fragments() {
    let mut reader = open();
    let rects: Vec<_> = reader
        .scene
        .runs
        .iter()
        .filter(|run| run.link == Some(0))
        .map(|r| (r.x, r.y, r.width))
        .collect();
    assert!(rects.len() >= 2);
    for (x, y, width) in rects {
        reader.event("scroll", y - reader.snapshot().scroll - 20., 0., &measure);
        let scroll = reader.snapshot().scroll;
        reader.event("click", x, -1., &measure);
        reader.event("click", x + width + 1., y - scroll, &measure);
        assert!(!reader.snapshot().can_back);
        reader.event("click", x + 1., y - scroll + 1., &measure);
        assert_eq!(reader.snapshot().title, "Where the line breaks");
        reader.event("back", 0., 0., &measure);
        assert_eq!(reader.snapshot().scroll, scroll);
        assert!(reader.snapshot().can_forward);
    }
}

#[test]
fn keyboard_fragment_reuses_document_and_failure_preserves_position() {
    let mut reader = open();
    let doc = reader.doc.root();
    for command in ["next", "next", "activate"] {
        reader.event(command, 0., 0., &measure);
    }
    assert!(reader.snapshot().url.ends_with("#navigation"));
    assert_eq!(reader.doc.root(), doc);
    assert!(reader.snapshot().scroll > 0.);
    reader.event("previous", 0., 0., &measure);
    reader.event("previous", 0., 0., &measure);
    let prior = reader.snapshot().scroll;
    reader.event("activate", 0., 0., &measure);
    assert!(reader.snapshot().error.is_some());
    assert_eq!(reader.snapshot().scroll, prior);
    reader.event("back", 0., 0., &measure);
    assert!(reader.snapshot().error.is_none());
    assert_eq!(reader.doc.root(), doc);
}

#[test]
fn showing_the_error_banner_cannot_clear_its_own_error() {
    let mut reader = open();
    for command in ["previous", "previous", "activate"] {
        reader.event(command, 0., 0., &measure);
    }
    assert!(reader.snapshot().error.is_some());
    reader.event("resize", 360., 324., &measure);
    assert!(reader.snapshot().error.is_some());
}

#[test]
fn zoom_reflows_and_inverts_pointer_coordinates_without_reparsing() {
    let mut reader = open();
    let root = reader.doc.root();
    let narrow = reader.scene.height;
    for _ in 0..10 {
        reader.event("zoom-in", 0., 0., &measure);
    }
    assert!(reader.scene.height > narrow);
    assert_eq!(reader.doc.root(), root);
    let run = reader
        .scene
        .runs
        .iter()
        .find(|r| r.link == Some(0))
        .unwrap();
    let (x, y) = (run.x + 2., run.y + 2.);
    reader.event("scroll", (y - 10.) * 2., 0., &measure);
    assert_eq!(reader.snapshot().scroll, y - 10.);
    reader.event("click", x * 2., -1., &measure);
    assert_eq!(reader.doc.root(), root);
    reader.event("click", x * 2., 20., &measure);
    assert_eq!(reader.snapshot().title, "Where the line breaks");
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().scroll, y - 10.);
    reader.event("zoom-reset", 0., 0., &measure);
    assert_eq!(reader.scene.height, narrow);
}

#[test]
fn typed_references_commit_once_and_denied_navigation_keeps_forward_history() {
    let mut reader = open();
    reader.event("open: guide.html ", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, "fixture://reader/guide.html");
    reader.event("back", 0., 0., &measure);
    let doc = reader.doc.root();
    for text in [
        "",
        "back",
        "forward",
        "https://example.com",
        "guide.\nhtml",
        "file:///index.html",
        "fixture://user@reader/guide.html",
        "guide.html?q=1",
        &format!("guide.html#{}", "a".repeat(4096)),
    ] {
        reader.event(&format!("open:{text}"), 0., 0., &measure);
        assert!(reader.snapshot().error.is_some(), "{text}");
        assert!(reader.snapshot().can_forward);
        assert_eq!(reader.doc.root(), doc);
    }
    reader.event(
        "open:fixture://reader/index.html#navigation",
        0.,
        0.,
        &measure,
    );
    assert_eq!(reader.doc.root(), doc);
    assert!(reader.snapshot().scroll > 0.);
    assert!(!reader.snapshot().can_forward);
}

#[test]
fn typed_authority_cannot_disappear_into_a_bundled_path() {
    let mut reader = open();
    let home = reader.document();
    for input in [
        "example.org/../guide.html",
        "user@example.org/%2e%2e/color.html",
        "127.0.0.1/../guide.html",
        "bad..host/../guide.html",
        "example.org:25/../guide.html",
        "two words",
    ] {
        reader.event(&format!("open:{input}"), 0., 0., &measure);
        assert_eq!(reader.fixture_counts(), (0, 0), "{input}");
        assert_eq!(reader.document(), home);
        assert!(reader.snapshot().error.is_some());
        assert!(reader.pending().is_none());
    }
    reader.event("open:./section/../guide.html", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, crate::site::GUIDE);
    assert_eq!(reader.fixture_counts(), (1, 1));
}
