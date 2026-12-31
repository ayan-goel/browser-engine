use engine::{
    css::{self, InlinePolicy, Length},
    html::{self, Document, NodeId, NodeKind},
    image::Images,
    paint::{PaintError, Painter, View},
    styled,
};
use std::collections::HashSet;

// Each letter selects the compact, middle or wide viewport for an archive
// link. Keep expectations independent of the engine's query parser.
const QUERIES: [(&str, &str); 24] = [
    (" all", "cmw"),
    (" ScReEn", "cmw"),
    ("(width:320px)", "c"),
    (" (WIDTH: 640PX)", "m"),
    (" (width:64rem)", "w"),
    (" (min-width:0)", "cmw"),
    (" (min-width:320.5px)", "mw"),
    (" (min-width:40em)", "mw"),
    (" (min-width:1024px)", "w"),
    (" (min-width:1025px)", ""),
    (" (max-width:319.9px)", ""),
    (" (max-width:320px)", "c"),
    (" (max-width:40REM)", "cm"),
    (" (max-width:64em)", "cmw"),
    (" screen and (min-width:40em) and (max-width:640px)", "m"),
    (" ALL AND (MIN-WIDTH: 6.4e2PX)", "mw"),
    (" (min-width:321px) and (max-width:1023px)", "m"),
    (" (max-width:30em) and (min-width:40em)", ""),
    (" (width:20em), (width:1024px)", "cw"),
    (" print, screen and (width:40em)", "m"),
    (" (max-width:30%), (min-width:60rem)", "w"),
    (" (unknown:'x,y'), (max-width:640px)", "cm"),
    ("/**/(width/**/: 640px)", "m"),
    (" screen /* , */ and (width: 1024px)", "w"),
];

const ACCEPT: [(&str, &str); 3] = [
    (" (device-width:320px)", "c"),
    (" (min-width:-1px)", "cmw"),
    (" (min-width:0) or (width:320px)", "cmw"),
];

const REJECT: [&str; 9] = [
    " print",
    " not screen",
    " (prefers-color-scheme:dark)",
    " (width:320)",
    " (max-width:1000%)",
    " (max-width:1e999px)",
    " (max-width:1e308em)",
    " screen and (min-width:0) and",
    " screen and (min-width:0) and (orientation:portrait)",
];

fn limits() -> Vec<(String, &'static str)> {
    let mut rows = Vec::new();
    for (extra, expected) in [(0, "cmw"), (1, "cmw"), (2, "cmw")] {
        let choices = "screen, print".to_owned() + &", print".repeat(13 + extra);
        let features = "(min-width:0)".to_owned() + &" and (min-width:0)".repeat(6 + extra);
        let feature = "min-width:0/*é*/";
        let padded = format!("({feature}{})", " ".repeat(255 + extra - feature.len()));
        for condition in [choices, features, padded] {
            rows.push((format!("@media {condition}{{a{{width:240px}}}}"), expected));
        }
        let depth = 6 + extra;
        rows.push((
            format!(
                "{}a{{width:240px}}{}",
                "@media all{".repeat(depth),
                "}".repeat(depth)
            ),
            expected,
        ));
    }
    rows
}

fn link(doc: &Document, mut ids: impl Iterator<Item = NodeId>) -> NodeId {
    ids.find(
        |id| matches!(&doc.get(*id).unwrap().kind, NodeKind::Element { name, .. } if name == "a"),
    )
    .unwrap()
}

#[test]
fn archive_matrix() {
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    let cases = QUERIES
        .into_iter()
        .chain(ACCEPT)
        .chain(REJECT.map(|q| (q, "")))
        .map(|(q, hits)| (format!("@media{q}{{a{{width:240px}}}}"), hits));
    for (rule, hits) in cases.chain(limits()) {
        assert!(seen.insert(rule.clone()));
        let source = format!(
            "<style>html{{font-size:24px}}body{{margin:0;line-height:28px}}
            a{{display:block;width:120px;background:white;margin:0 auto}}{rule}a{{height:28px}}</style>
            <nav><a href=archive>Archive</a></nav>"
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let mut actual = String::new();
        let mut recovered = true;
        for (key, width) in [('c', 320.), ('m', 640.), ('w', 1024.)] {
            let (styles, _) =
                css::compute_for_width(&doc, &|_| panic!(), InlinePolicy::default(), width);
            let style = &styles[&link(&doc, styles.keys().copied())];
            // Fixed ASCII advances isolate the centered link from font metrics.
            let scene = styled::layout(&doc, &styles, width, &|text, _| text.len() as f64 * 8.);
            let expected = if hits.contains(key) { 240. } else { 120. };
            let left = (width - expected) / 2.;
            recovered &= style.height() == Length::Px(28.)
                && scene.height == 28.
                && scene.links == ["archive"]
                && scene.hit_test(left - 1., 27.).is_none()
                && scene.hit_test(left, 27.) == Some(0)
                && scene.hit_test(left + expected - 1., 27.) == Some(0)
                && scene.hit_test(left + expected, 27.).is_none();
            if style.width() == Length::Px(240.) {
                actual.push(key);
            } else {
                recovered &= style.width() == Length::Px(120.);
            }
        }
        if actual != hits || !recovered {
            failures.push((rule, hits, actual, recovered));
        }
    }
    assert_eq!(seen.len(), 48);
    println!(
        "media_width selected=48 passed={} failed={} skipped=0",
        48 - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn resizing_rebuilds_the_reading_rail_and_its_link() {
    let source = "<style>body{margin:0}a{display:block;width:100%;height:24px;background:blue}
        @media screen and (min-width:40em){
          a{width:280px}
          @media (min-width:64rem){a{width:336px;background:red}}
        }</style><nav><a href=guide></a></nav>";
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for (width, end, color) in [
        (320, 320, [0, 0, 255, 255]),
        (640, 280, [0, 0, 255, 255]),
        (1024, 336, [255, 0, 0, 255]),
        (639, 639, [0, 0, 255, 255]),
    ] {
        let (styles, dependent) =
            css::compute_for_width(&doc, &|_| None, InlinePolicy::default(), width as f64);
        assert!(dependent);
        let scene = styled::layout(&doc, &styles, width as f64, &|_, _| panic!("empty link"));
        assert_eq!(scene.height, 24.);
        assert_eq!(scene.links, ["guide"]);
        assert_eq!(scene.hit_test((end - 1) as f64, 23.), Some(0));
        assert_eq!(scene.hit_test(end as f64, 23.), None);
        let view = View {
            width,
            height: 25,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || true),
            Err(PaintError::Cancelled)
        );
        let pixels = painter.render(&scene, &images, view).unwrap();
        assert_eq!(pixels.len(), width * 25 * 4);
        for (i, pixel) in pixels.chunks_exact(4).enumerate() {
            let painted = i / width < 24 && i % width < end;
            assert_eq!(
                pixel,
                if painted { color } else { [255; 4] },
                "{width} at {i}"
            );
        }
    }
}
