//! Original offline cases. Each row checks a complete, hand-computed border rectangle.
use engine::{
    css, html,
    layout::{Paint, Scene},
    styled::{self, Picture},
};
use std::cell::Cell;

fn draw(html: &str, width: f64, loaded: bool) -> Scene {
    let doc = html::parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let calls = Cell::new(0);
    // No font or decoder uncertainty in the geometry oracle. A second
    // lookup would let the measurement and placement passes disagree.
    let scene = styled::with_images(&doc, &styles, width, &|s, _| s.len() as f64 * 8., &|_| {
        calls.set(calls.get() + 1);
        loaded.then_some(Picture {
            index: 3,
            width: 40,
            height: 20,
        })
    });
    assert_eq!(calls.get(), usize::from(html.contains("<img")));
    scene
}

fn bounds(scene: &Scene, paint: Paint) -> [f64; 4] {
    let mut items = scene.items.iter().filter(|item| item.paint == paint);
    let rect = items.next().unwrap().bounds;
    assert!(items.next().is_none());
    [rect.x, rect.y, rect.width, rect.height]
}

const RED: Paint = Paint::Fill { color: 0xff0000ff };
const IMAGE: Paint = Paint::Image { index: 3 };

#[test]
fn authored_border_rectangles() {
    // Each source targets exactly one red box. Keep the denominator
    // independent of viewport replays, guest masks and the pinned corpus.
    let cases = [
        ("default", "<div id=x></div>", [0, 0, 92, 36]),
        (
            "reset",
            "<div id=x style='box-sizing:border-box;box-sizing:content-box'></div>",
            [0, 0, 92, 36],
        ),
        (
            "form",
            "<form id=x style='box-sizing:border-box;width:100%'></form>",
            [0, 0, 320, 24],
        ),
        (
            "field",
            "<form style='width:75%'><input id=x style='display:block;box-sizing:border-box;width:100%'></form>",
            [0, 0, 240, 24],
        ),
        (
            "card",
            "<article id=x style='box-sizing:border-box;width:50%;margin:6px auto'></article>",
            [80, 6, 160, 24],
        ),
        (
            "panel",
            "<aside style='height:96px;padding:8px;box-sizing:border-box'><div id=x style='width:100%;height:50%;box-sizing:inherit'></div></aside>",
            [8, 8, 304, 40],
        ),
        (
            "local",
            "<section style='box-sizing:border-box'><div id=x></div></section>",
            [0, 0, 92, 36],
        ),
        (
            "floor",
            "<div id=x style='box-sizing:border-box;width:1px;height:0;padding:3px 7px 5px 9px'></div>",
            [0, 0, 20, 12],
        ),
        (
            "border",
            "<div id=x style='box-sizing:border-box;width:3px;padding:0'></div>",
            [0, 0, 4, 24],
        ),
        (
            "padding",
            "<div id=x style='box-sizing:border-box;border:none;height:1px;padding:5%'></div>",
            [0, 0, 80, 32],
        ),
        (
            "auto",
            "<div id=x style='box-sizing:border-box;width:auto;height:auto;margin:0 7px'><div style='height:11px'></div></div>",
            [7, 0, 306, 23],
        ),
        (
            "indefinite",
            "<div id=x style='box-sizing:border-box;height:50%'><div style='height:8px'></div></div>",
            [0, 0, 80, 20],
        ),
        (
            "relative",
            "<div id=x style='box-sizing:border-box;font-size:12px;width:8em;height:2rem'></div>",
            [0, 0, 96, 32],
        ),
        (
            "atomic",
            "<span id=x style='display:inline-block;box-sizing:border-box'></span>",
            [0, 0, 80, 24],
        ),
        (
            "shrink-wrap",
            "<span id=x style='display:inline-block;width:auto;height:auto'><div style='box-sizing:border-box;width:60px;height:18px;padding:3px'></div></span>",
            [0, 0, 72, 30],
        ),
        (
            "flex",
            "<main style='display:flex;width:200px;padding:10px;box-sizing:border-box'><a id=x style='box-sizing:border-box;width:50%'></a></main>",
            [10, 10, 90, 24],
        ),
        (
            "flex-shrink",
            "<main style='display:flex;width:100px'><i style='width:68px'></i><a id=x style='box-sizing:border-box'></a></main>",
            [44, 0, 56, 24],
        ),
        (
            "grid",
            "<main style='display:grid;box-sizing:border-box;height:80px;padding:10px'><a id=x style='width:100%;height:auto;box-sizing:border-box'></a></main>",
            [10, 10, 300, 60],
        ),
        (
            "grid-track",
            "<main style='display:grid;width:60px'><div id=x style='width:auto'></div><i style='box-sizing:border-box;width:100px;padding:7px'></i></main>",
            [0, 0, 100, 36],
        ),
        (
            "float",
            "<div id=x style='float:right;box-sizing:border-box;margin:0 5px'></div>",
            [235, 0, 80, 24],
        ),
        (
            "position",
            "<div id=x style='position:absolute;box-sizing:border-box;width:25%'></div>",
            [0, 0, 80, 24],
        ),
        (
            "table",
            "<div id=x style='display:table;box-sizing:border-box'><div style='display:table-cell'></div></div>",
            [0, 0, 80, 24],
        ),
        (
            "cell",
            "<div style='display:table'><div id=x style='display:table-cell;box-sizing:border-box'></div></div>",
            [0, 0, 80, 24],
        ),
        (
            "fallback",
            "<img id=x style='display:block;box-sizing:border-box' alt='icon'>",
            [0, 0, 80, 24],
        ),
    ];
    assert_eq!(cases.len(), 24);
    let mut names = std::collections::HashSet::new();
    let mut sources = std::collections::HashSet::new();
    let mut failures = Vec::new();
    for (name, fragment, expected) in cases {
        assert!(names.insert(name) && sources.insert(fragment));
        let page = format!(
            "<style>body{{margin:0;line-height:0}}#x{{background:red;width:80px;height:24px;\
             padding:4px;border:2px solid black}}</style>{fragment}"
        );
        let actual = bounds(&draw(&page, 320., false), RED);
        if actual != expected.map(f64::from) {
            failures.push((name, expected, actual));
        }
    }
    println!(
        "Local box sizing selected={}, passed={}, failed={}, skipped=0",
        cases.len(),
        cases.len() - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[path = "box_sizing/replay.rs"]
mod replay;
