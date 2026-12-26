//! A page in the shape of the first live candidate: a heading table with
//! one picture, three paragraphs and one sheet. Its text and its sheet are
//! original, because the real contents were never read into a fixture.
use super::*;
use engine::{html::NodeKind, styled::Picture};

const SHEET: &str = "body{margin:12px;color:#22302c}h1{font-size:24px;margin:0}\
    p{margin:10px 0}#top{background:#dfe6dc}#top td,#top c{padding:4px}a{color:#835031}";

const REST: &str = "<p>This page is served with a test certificate.</p>\
    <p>Your browser: <script>document.write('no')</script></p>\
    <p><a href=again>Load it again</a></p>";

fn scene(html: &str, width: f64) -> Scene {
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|name| (name == "main.css").then_some(SHEET));
    styled::with_images(
        &doc,
        &styles,
        width,
        &|text, _| text.chars().count() as f64 * 8.,
        &|id| {
            let image =
                matches!(&doc.get(id)?.kind, NodeKind::Element { name, .. } if name == "img");
            image.then_some(Picture {
                index: 0,
                width: 72,
                height: 48,
            })
        },
    )
}

#[test]
fn the_logo_and_heading_share_one_centered_row() {
    let head = "<!DOCTYPE html><title>Test</title><link rel=stylesheet href=main.css>";
    let plain = format!(
        "{head}<table id=top><tr><td><img src=logo alt=Logo></td><td><h1>Trust test</h1></td></tr></table>{REST}"
    );
    let explicit = format!(
        "{head}{EXPLICIT}<t id=top><r><c><img src=logo alt=Logo></c><c><h1>Trust test</h1></c></r></t>{REST}"
    );
    for width in [320., 640., 1024.] {
        let actual = scene(&plain, width);
        let expected = scene(&explicit, width);
        assert_eq!(actual.runs, expected.runs, "{width}");
        assert_eq!(actual.items, expected.items, "{width}");
        assert_eq!(actual.links, expected.links);
        assert_eq!(actual.height, expected.height);
        assert!(actual.runs.iter().all(|run| !run.text.contains("write")));
    }
    // 12 px of body margin, 2 px of spacing and 4 px of padding precede the
    // picture. A second gap and paddings separate it from the heading.
    let wide = scene(&plain, 640.);
    let heading = &wide.runs[0];
    assert_eq!(heading.text, "Trust test");
    assert_eq!(heading.x, 18. + 72. + 4. + 2. + 4.);
    let line = heading.height;
    // The logo stands on a baseline, so its cell also holds the descender.
    let middle = 18. + (48. + 3.6015625) / 2.;
    assert!(
        (heading.y + line / 2. - middle).abs() < 1e-9,
        "{}",
        heading.y
    );
}
