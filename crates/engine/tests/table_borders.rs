//! One observation is every run, each distinct background rectangle and
//! the height of one table with `border-spacing`.
use engine::{
    css,
    layout::{Paint, Scene},
    styled,
};
use std::collections::HashSet;

#[path = "table_borders/collapse.rs"]
mod collapse;
#[path = "table_borders/controls.rs"]
mod controls;
#[path = "table_borders/limits.rs"]
mod limits;
#[path = "support/loose.rs"]
mod loose;

struct Case {
    name: &'static str,
    source: &'static str,
    runs: &'static [(&'static str, f64, f64)],
    size: (f64, f64),
}

// These cases predate the HTML table defaults. Undo each default so that the
// coordinates below still count only the lengths written in a case.
const STYLE: &str = "<!doctype html><style>body{margin:0;line-height:20px}table{display:table;background:red}\
    table{border-spacing:inherit;border-collapse:inherit;box-sizing:content-box}td,th{padding:0;vertical-align:top}\
    thead{display:table-header-group}tbody{display:table-row-group}tr{display:table-row}\
    td{display:table-cell}col{display:table-column}</style>";

const fn case(
    name: &'static str,
    source: &'static str,
    runs: &'static [(&'static str, f64, f64)],
    size: (f64, f64),
) -> Case {
    Case {
        name,
        source,
        runs,
        size,
    }
}

// The size is the table's red background. Glyphs advance 10 px and lines
// are 20 px, so spacing is the only other contribution.
const SPACING: [Case; 16] = [
    case(
        "one value",
        "<table style='border-spacing:4px'><tr><td>A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table>",
        &[
            ("A", 4., 4.),
            ("B", 18., 4.),
            ("C", 4., 28.),
            ("D", 18., 28.),
        ],
        (32., 52.),
    ),
    case(
        "two values",
        "<table style='border-spacing:2px 6px'><tr><td>A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table>",
        &[
            ("A", 2., 6.),
            ("B", 14., 6.),
            ("C", 2., 32.),
            ("D", 14., 32.),
        ],
        (26., 58.),
    ),
    case(
        "horizontal only",
        "<table style='border-spacing:5px 0'><tr><td>A</td><td>B</td></tr></table>",
        &[("A", 5., 0.), ("B", 20., 0.)],
        (35., 20.),
    ),
    case(
        "relative",
        "<table style='font-size:20px;border-spacing:.5em .1em'><tr><td>A</td></tr></table>",
        &[("A", 10., 2.)],
        (30., 24.),
    ),
    case(
        "inherited",
        "<main style='border-spacing:3px'><div><table><tr><td>A</td></tr></table></div></main>",
        &[("A", 3., 3.)],
        (16., 26.),
    ),
    case(
        "reset",
        "<main style='border-spacing:3px'><table style='border-spacing:initial'><tr><td>A</td></tr></table></main>",
        &[("A", 0., 0.)],
        (10., 20.),
    ),
    case(
        "unset inherits",
        "<main style='border-spacing:3px'><table style='border-spacing:9px;border-spacing:unset'><tr><td>A</td></tr></table></main>",
        &[("A", 3., 3.)],
        (16., 26.),
    ),
    case(
        "sibling scope",
        "<div style='border-spacing:8px'></div><table><tr><td>A</td></tr></table>",
        &[("A", 0., 0.)],
        (10., 20.),
    ),
    case(
        "through a nested cell",
        "<table style='border-spacing:2px'><tr><td><table style='background:none'><tr><td>A</td></tr></table></td></tr></table>",
        &[("A", 4., 4.)],
        (18., 28.),
    ),
    case(
        "rejected",
        "<table style='border-spacing:4px;border-spacing:-1px;border-spacing:10%;border-spacing:1px 2px 3px;border-spacing:5;border-spacing:1px auto'><tr><td>A</td></tr></table>",
        &[("A", 4., 4.)],
        (18., 28.),
    ),
    case(
        "colspan crosses gaps",
        "<table style='border-spacing:4px'><tr><td colspan=2>ABCD</td></tr><tr><td>E</td><td>F</td></tr></table>",
        &[("ABCD", 4., 4.), ("E", 4., 28.), ("F", 26., 28.)],
        (48., 52.),
    ),
    case(
        "rowspan crosses gaps",
        "<table style='border-spacing:4px'><tr><td rowspan=2><div style='height:54px'>A</div></td><td>B</td></tr><tr><td>C</td></tr></table>",
        &[("A", 4., 4.), ("B", 18., 4.), ("C", 18., 33.)],
        (32., 62.),
    ),
    case(
        "unused span adds no gap",
        "<table style='border-spacing:4px'><tr><td colspan=1000>AB</td></tr></table>",
        &[("AB", 4., 4.)],
        (28., 28.),
    ),
    case(
        "definite width",
        "<table style='width:100px;border-spacing:10px'><tr><td>A</td><td>B</td></tr></table>",
        &[("A", 10., 10.), ("B", 55., 10.)],
        (100., 40.),
    ),
    case(
        "row groups",
        "<table style='border-spacing:1px 3px'><tbody><tr><td>A</td></tr></tbody><thead><tr><td>B</td></tr></thead></table>",
        &[("B", 1., 3.), ("A", 1., 26.)],
        (12., 49.),
    ),
    case(
        "columns",
        "<table style='border-spacing:4px'><col style='width:30px'><tr><td>A</td><td>B</td></tr></table>",
        &[("A", 4., 4.), ("B", 38., 4.)],
        (52., 28.),
    ),
];

fn render(source: &str, width: f64) -> Scene {
    let html = format!("{STYLE}{source}");
    let doc = loose::document(&html);
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, width, &|text, _| {
        text.chars().count() as f64 * 10.
    })
}

#[test]
fn authored_spacing() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for c in &SPACING {
        assert!(names.insert(c.name) && sources.insert(c.source));
        let scene = render(c.source, 320.);
        let runs: Vec<_> = scene
            .runs
            .iter()
            .map(|r| (r.text.as_str(), r.x, r.y))
            .collect();
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let text = runs.len() == c.runs.len()
            && runs
                .iter()
                .zip(c.runs)
                .all(|(a, b)| a.0 == b.0 && near(a.1, b.1) && near(a.2, b.2));
        let red = scene
            .items
            .iter()
            .find(|i| i.paint == Paint::Fill { color: 0xff0000ff })
            .map(|i| (i.bounds.width, i.bounds.height));
        if !text || !red.is_some_and(|s| near(s.0, c.size.0) && near(s.1, c.size.1)) {
            failed.push(format!("{}: {runs:?} {red:?}", c.name));
        }
    }
    println!(
        "{} of {} matched",
        SPACING.len() - failed.len(),
        SPACING.len()
    );
    assert!(failed.is_empty(), "{failed:#?}");
}
