//! Vertical margins of a box, its first and last child and its siblings. One
//! observation is a page whose lines and height must land on coordinates
//! that follow from CSS 2.2 section 8.3.1.
use engine::{css, html::parse, layout::Scene, paint::Painter, styled};
use std::collections::HashSet;

#[path = "margin_joining/cases.rs"]
mod cases;

type Case = (
    &'static str,
    &'static str,
    &'static [(&'static str, f64)],
    f64,
);

const BASE: &str =
    "<!doctype html><style>*{line-height:20px;font-size:16px}body{margin:8px}</style>";

fn render(body: &str) -> Scene {
    let html = format!("{BASE}{body}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let painter = Painter::new().unwrap();
    styled::layout(&doc, &styles, 600., &painter.line_measure())
}

#[test]
fn authored_margins() {
    let mut names = HashSet::new();
    let mut failed = Vec::new();
    for (name, body, lines, height) in cases::CASES {
        assert!(names.insert(name) && !lines.is_empty(), "{name}");
        let scene = render(body);
        let same = scene.runs.len() == lines.len()
            && std::iter::zip(&scene.runs, lines)
                .all(|(run, (text, y))| run.text == *text && (run.y - y).abs() < 1e-6)
            && (scene.height - height).abs() < 1e-6;
        if !same {
            failed.push(name);
        }
    }
    println!("{} of {} matched", names.len() - failed.len(), names.len());
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn everything_placed_before_the_first_line_shares_its_top() {
    let scene = render(
        "<div id=top style='background:lime'><i style='float:right;width:9px;height:9px;background:red'></i>\
        <div id=inner><ul style='margin:0'><li><p style='margin:40px 0'>x</ul></div></div>",
    );
    let line = scene.runs.iter().find(|run| run.text == "x").unwrap().y;
    assert_eq!(line, 40.);
    assert_eq!((scene.anchors["top"], scene.anchors["inner"]), (line, line));
    let marker = scene.runs.iter().find(|run| run.text != "x").unwrap();
    assert_eq!(marker.y, line);
    // Both fills start at the line, and the box ends at its text.
    let fills: Vec<_> = scene
        .items
        .iter()
        .filter(|item| item.bounds.height == 9. || item.bounds.width == 584.)
        .map(|item| (item.bounds.y, item.bounds.height))
        .collect();
    assert_eq!(fills, [(40., 20.), (40., 9.)]);
}

#[test]
fn a_path_of_first_children_is_read_once() {
    // Reading ahead again at each level would need 200 × 30,000 steps.
    let page = format!("{}{}x", "<div>".repeat(200), "<p></p>".repeat(30_000));
    let start = std::time::Instant::now();
    let scene = render(&page);
    assert_eq!(scene.runs[0].y, 16.);
    let deep = start.elapsed();
    let start = std::time::Instant::now();
    render(&format!("{}x", "<p></p>".repeat(30_000)));
    // Loose enough for a busy machine, far below the quadratic factor.
    assert!(deep < start.elapsed() * 20 + std::time::Duration::from_millis(200));
}

#[test]
fn hostile_margins_stay_finite() {
    for margin in ["1e300px", "-1e300px", "99999999%", "-99999999%"] {
        let nest = format!("<div style='margin:{margin} 0'>").repeat(60);
        let scene = render(&format!("{nest}x"));
        assert!(
            scene.height.is_finite() && scene.runs[0].y.is_finite(),
            "{margin}"
        );
    }
}
