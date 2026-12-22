use super::*;
use engine::layout::Paint;

fn measure(text: &str, font: Font) -> f64 {
    // Fixed advances make a foreign font installation irrelevant to this oracle.
    text.chars().count() as f64 * font.size * 0.5
}

#[test]
fn color_page_uses_only_typed_fixtures_and_reflows_from_cached_inputs() {
    let mut reader = Reader::new().unwrap();
    reader.event("resize", 320., 240., &measure);
    reader.event("open:color.html", 0., 0., &measure);
    assert_eq!(reader.snapshot().title, "The color of a pixel");
    let doc = reader.doc.root();
    let mut sizes = Vec::new();
    for w in [320., 1024., 320.] {
        reader.event("resize", w, 240., &measure);
        assert_eq!(reader.doc.root(), doc);
        let scene = &reader.scene;
        sizes.push(scene.height);
        let images: Vec<_> = scene
            .items
            .iter()
            .filter(|i| matches!(i.paint, Paint::Image { .. }))
            .collect();
        assert_eq!(images.len(), 3);
        assert_eq!(images[0].bounds.width, 120.);
        assert_eq!(images[0].bounds.height, 60.);
        assert_eq!(images[1].bounds.width, 90.);
        assert_eq!(images[2].bounds.width, 64.);
        assert!(
            scene
                .runs
                .iter()
                .any(|r| r.text.contains("A missing swatch"))
        );
        assert!(!scene.runs.iter().any(|r| r.text.contains("hidden-marker")));
        assert!(
            scene
                .items
                .iter()
                .any(|i| matches!(i.paint, Paint::Fill { color: 0x174e56ff }))
        );
        assert!(scene.items.iter().any(|i| matches!(
            i.paint,
            Paint::Text {
                color: Some(0x93502aff),
                ..
            }
        )));
        let fresh = Reader::new()
            .map(|mut r| {
                r.event("resize", w, 240., &measure);
                r.event("open:color.html", 0., 0., &measure);
                r.scene
            })
            .unwrap();
        assert_eq!(scene, &fresh);
    }
    assert!(sizes[0] > sizes[1]);
    assert_eq!(sizes[0], sizes[2]);
    for url in [
        "color.css",
        "pattern.png",
        "pattern.gif",
        "pattern.jpg",
        "https://example.com",
        "color.html?x",
    ] {
        reader.event(&format!("open:{url}"), 0., 0., &measure);
        assert!(reader.snapshot().error.is_some());
        assert_eq!(reader.doc.root(), doc);
        assert_eq!(reader.snapshot().url, "fixture://reader/color.html");
    }
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().title, "Reading the web");
    assert!(!reader.snapshot().can_back);
}
