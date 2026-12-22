use super::*;
use engine::{
    css,
    html::NodeKind,
    image::Images,
    paint::{Painter, View},
    styled,
};

#[test]
fn denied_targets_cannot_read_document_bytes_or_change_history() {
    let mut reader = Reader::new().unwrap();
    let measure = |s: &str, _: Font| s.len() as f64;
    for target in [
        "https://example.com",
        "file:///a",
        "color.css",
        "missing.html",
    ] {
        reader.event(&format!("open:{target}"), 0., 0., &measure);
        assert!(reader.snapshot().error.is_some());
    }
    assert_eq!(reader.requests, 0);
    assert_eq!(reader.navigation_counts(), (0, 0));
    reader.event("open:color.html", 0., 0., &measure);
    assert_eq!(reader.navigation_counts(), (1, 1));
    for action in ["resize", "scroll", "zoom-in", "scroll", "zoom-reset"] {
        reader.event(action, 320., 200., &measure);
    }
    assert_eq!(reader.navigation_counts(), (1, 1));
    reader.event("open:#folio", 0., 0., &measure);
    assert_eq!(reader.requests, 1);
    assert_eq!(reader.navigation_counts(), (1, 2));
}

#[test]
fn pinned_widths_match_the_authored_header_and_link_fragments() {
    for width in [320usize, 1024] {
        let mut reader = Reader::new().unwrap();
        let mut painter = Painter::new().unwrap();
        let measure = |s: &str, f: Font| painter.measure(s, f);
        reader.event("resize", width as f64, 600., &measure);
        reader.event("open:color.html", 0., 0., &measure);
        let scene = &reader.scene;
        // Independent formula from color.css. Center the 86% block and
        // resolve the 7% padding against that block, then add 24 px at top.
        let main = width as f64 * 0.86;
        let left = (width as f64 - main) / 2.;
        let start = left + main * 0.07;
        let folio = &scene.runs[0];
        assert_eq!(folio.text, "FIELD NOTES / 03");
        assert!((folio.x - start).abs() < 1e-9);
        assert_eq!(folio.y, 56.);
        let heading = &scene.runs[1];
        assert!((heading.y - (56. + 13. * 1.45 + 16.)).abs() < 1e-9);
        assert_eq!(heading.font.size, 36.);
        assert!(heading.font.bold);
        let titles = scene
            .runs
            .iter()
            .filter(|r| r.font.size == 36.)
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>();
        let links = scene
            .runs
            .iter()
            .filter(|r| r.link == Some(0))
            .collect::<Vec<_>>();
        if width == 320 {
            assert_eq!(titles, ["The color of a", "pixel"]);
            assert_eq!(
                links.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
                ["Return to the navigation", "experiment →"]
            );
        } else {
            assert_eq!(titles, ["The color of a pixel"]);
            assert_eq!(links.len(), 1);
        }
        for link in links {
            assert!((link.x - start).abs() < 1e-9);
            assert_eq!(scene.hit_test(link.x + 1., link.y + 1.), Some(0));
            assert_eq!(scene.hit_test(link.x + link.width, link.y + 1.), None);
            assert!(link.x + link.width <= width as f64 - start);
        }
        let pixels = painter
            .render(
                scene,
                reader.images(),
                View {
                    width,
                    height: 600,
                    scale: 1.,
                    scroll: 0.,
                    focus: None,
                },
            )
            .unwrap();
        let pixel = |x: usize, y: usize| &pixels[(y * width + x) * 4..][..4];
        let boundary = (left - 0.5).ceil() as usize;
        assert_eq!(pixel(boundary - 1, 40), [247, 244, 236, 255]);
        assert_eq!(pixel(boundary, 40), [23, 78, 86, 255]);
        assert_eq!(pixel(boundary, 31), [247, 244, 236, 255]);
    }
}

fn render(doc: &Document, painter: &mut Painter, width: usize) -> (Scene, Vec<u8>) {
    let styles = css::compute(doc, &|_| None);
    let scene = styled::layout(doc, &styles, width as f64, &|text, font| {
        painter.measure(text, font)
    });
    let view = View {
        width,
        height: 180,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let pixels = painter.render(&scene, &Images::default(), view).unwrap();
    (scene, pixels)
}

#[test]
fn retained_document_recolor_and_text_edits_match_fresh_pages() {
    let source =
        |color: &str, text: &str| format!("<p style='color:{color}'>{text}</p><div>After</div>");
    let original = "Cafe\u{301} and a missing glyph 😀";
    let mut doc = html::parse([source("red", original).as_bytes()], None).unwrap();
    let mut pending = vec![doc.root()];
    let paragraph = loop {
        let id = pending.pop().unwrap();
        let node = doc.get(id).unwrap();
        if matches!(&node.kind,NodeKind::Element{name,..} if name=="p") {
            break id;
        }
        pending.extend(&node.children);
    };
    let mut painter = Painter::new().unwrap();
    let before = render(&doc, &mut painter, 320);
    assert!(doc.take_dirty());
    doc.set_attribute(paragraph, "style", "color:blue").unwrap();
    assert!(doc.take_dirty());
    let colored = render(&doc, &mut painter, 320);
    assert_eq!(colored.0.runs, before.0.runs);
    assert!(colored.1 != before.1);
    let longer =
        "A longer replacement changes the containing height and moves the following line down.";
    for text in [original, longer] {
        if text != original {
            doc.set_text_content(paragraph, text).unwrap();
            assert!(doc.take_dirty());
        }
        for width in [320, 1024] {
            let edited = render(&doc, &mut painter, width);
            let reference = html::parse([source("blue", text).as_bytes()], None).unwrap();
            let fresh = render(&reference, &mut Painter::new().unwrap(), width);
            assert_eq!(edited.0, fresh.0);
            assert!(edited.1 == fresh.1);
            if width == 320 && text == longer {
                assert!(edited.0.runs.last().unwrap().y > colored.0.runs.last().unwrap().y);
            }
        }
    }
}
