//! One observation is every text run of one original spanning table, in
//! reading order, plus the document height. Expectations are literals.
use engine::{css, layout::Scene, styled};
use std::collections::HashSet;

#[path = "table_spans/controls.rs"]
mod controls;
#[path = "table_spans/limits.rs"]
mod limits;
#[path = "support/loose.rs"]
mod loose;

type Case = (
    &'static str,
    &'static str,
    &'static [(&'static str, f64, f64)],
    f64,
);

// These cases predate the HTML table defaults. Undo each default so that the
// coordinates below still count only the lengths written in a case.
const STYLE: &str = "<!doctype html><style>body{margin:0;line-height:20px}table{display:table}\
    table{border-spacing:inherit;box-sizing:content-box}td,th{padding:0;vertical-align:top}th{text-align:start}\
    thead{display:table-header-group}tbody{display:table-row-group}tfoot{display:table-footer-group}\
    tr{display:table-row}td,th{display:table-cell}col{display:table-column}\
    colgroup{display:table-column-group}</style>";

// Every glyph advances 10 px and every line is 20 px tall, so column and
// row boundaries follow by hand from CSS 2.2 §17.5 and the HTML clamps.
const CASES: [Case; 24] = [
    (
        "colspan",
        "<table><tr><td colspan=2>AB</td></tr></table>",
        &[("AB", 0., 0.)],
        20.,
    ),
    (
        "colspan fits",
        "<table><tr><td colspan=2>AB</td><td>C</td></tr><tr><td>DD</td><td>EE</td><td>F</td></tr></table>",
        &[
            ("AB", 0., 0.),
            ("C", 40., 0.),
            ("DD", 0., 20.),
            ("EE", 20., 20.),
            ("F", 40., 20.),
        ],
        40.,
    ),
    (
        "colspan widens",
        "<table><tr><td colspan=2>ABCDEF</td><td>G</td></tr><tr><td>H</td><td>I</td><td>J</td></tr></table>",
        &[
            ("ABCDEF", 0., 0.),
            ("G", 60., 0.),
            ("H", 0., 20.),
            ("I", 30., 20.),
            ("J", 60., 20.),
        ],
        40.,
    ),
    (
        "equal deficit",
        "<table><tr><td colspan=2>ABCDEFGH</td></tr><tr><td>IJK</td><td>L</td></tr></table>",
        &[("ABCDEFGH", 0., 0.), ("IJK", 0., 20.), ("L", 50., 20.)],
        40.,
    ),
    (
        "narrow spans first",
        "<table><tr><td colspan=3>ABCDEFGHI</td></tr><tr><td colspan=2>JKLMNO</td><td>P</td></tr>\
         <tr><td>Q</td><td>R</td><td>S</td></tr></table>",
        &[
            ("ABCDEFGHI", 0., 0.),
            ("JKLMNO", 0., 20.),
            ("P", 60. + 40. / 3., 20.),
            ("Q", 0., 40.),
            ("R", 30. + 20. / 3., 40.),
            ("S", 60. + 40. / 3., 40.),
        ],
        60.,
    ),
    (
        "rowspan",
        "<table><tr><td rowspan=2>AB</td><td>C</td></tr><tr><td>D</td></tr></table>",
        &[("AB", 0., 0.), ("C", 20., 0.), ("D", 20., 20.)],
        40.,
    ),
    (
        "rowspan middle",
        "<table><tr><td>A</td><td rowspan=2>BB</td><td>C</td></tr><tr><td>D</td><td>E</td></tr></table>",
        &[
            ("A", 0., 0.),
            ("BB", 10., 0.),
            ("C", 30., 0.),
            ("D", 0., 20.),
            ("E", 30., 20.),
        ],
        40.,
    ),
    (
        "tall rowspan",
        "<table><tr><td rowspan=2><div style='height:70px'>A</div></td><td>B</td></tr><tr><td>C</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 0.), ("C", 10., 35.)],
        70.,
    ),
    (
        "definite row keeps height",
        "<table><tr style='height:30px'><td rowspan=2><div style='height:70px'>A</div></td><td>B</td></tr><tr><td>C</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 0.), ("C", 10., 30.)],
        70.,
    ),
    (
        "rest of group",
        "<table><tbody><tr><td rowspan=0>A</td><td>B</td></tr><tr><td>C</td></tr></tbody><tbody><tr><td>D</td><td>E</td></tr></tbody></table>",
        &[
            ("A", 0., 0.),
            ("B", 10., 0.),
            ("C", 10., 20.),
            ("D", 0., 40.),
            ("E", 10., 40.),
        ],
        60.,
    ),
    (
        "clipped to group",
        "<table><thead><tr><th rowspan=9>A</th><th>B</th></tr></thead><tbody><tr><td>C</td><td>D</td></tr></tbody></table>",
        &[
            ("A", 0., 0.),
            ("B", 10., 0.),
            ("C", 0., 20.),
            ("D", 10., 20.),
        ],
        40.,
    ),
    (
        "both axes",
        "<table><tr><td colspan=2 rowspan=2>AAAA</td><td>B</td></tr><tr><td>C</td></tr><tr><td>D</td><td>E</td><td>F</td></tr></table>",
        &[
            ("AAAA", 0., 0.),
            ("B", 40., 0.),
            ("C", 40., 20.),
            ("D", 0., 40.),
            ("E", 20., 40.),
            ("F", 40., 40.),
        ],
        60.,
    ),
    (
        "overlap",
        "<table><tr><td>A</td><td rowspan=2>B</td></tr><tr><td colspan=2>CCCC</td></tr></table>",
        &[("A", 0., 0.), ("B", 20., 0.), ("CCCC", 0., 20.)],
        40.,
    ),
    (
        "after overlap",
        "<table><tr><td>A</td><td rowspan=2>B</td><td>C</td></tr><tr><td colspan=2>DDDD</td><td>E</td></tr></table>",
        &[
            ("A", 0., 0.),
            ("B", 20., 0.),
            ("C", 40., 0.),
            ("DDDD", 0., 20.),
            ("E", 40., 20.),
        ],
        40.,
    ),
    (
        "zero colspan",
        "<table><tr><td colspan=0>AB</td><td>C</td></tr></table>",
        &[("AB", 0., 0.), ("C", 20., 0.)],
        20.,
    ),
    (
        "negative",
        "<table><tr><td colspan=-2 rowspan=-1>AB</td><td>C</td></tr><tr><td>D</td></tr></table>",
        &[("AB", 0., 0.), ("C", 20., 0.), ("D", 0., 20.)],
        40.,
    ),
    (
        "trailing text",
        "<table><tr><td colspan=' +2x9'>ABCD</td><td>E</td></tr><tr><td>F</td><td>G</td></tr></table>",
        &[
            ("ABCD", 0., 0.),
            ("E", 40., 0.),
            ("F", 0., 20.),
            ("G", 20., 20.),
        ],
        40.,
    ),
    (
        "malformed",
        "<table><tr><td colspan=two rowspan=''>AB</td><td>C</td></tr><tr><td>D</td></tr></table>",
        &[("AB", 0., 0.), ("C", 20., 0.), ("D", 0., 20.)],
        40.,
    ),
    (
        "huge tiny",
        "<table><tr><td colspan=99999999999999999999 rowspan=99999999999999999999>AB</td></tr></table>",
        &[("AB", 0., 0.)],
        20.,
    ),
    (
        "huge above two",
        "<table><tr><td colspan=1000>ABCD</td></tr><tr><td>E</td><td>F</td></tr></table>",
        &[("ABCD", 0., 0.), ("E", 0., 20.), ("F", 20., 20.)],
        40.,
    ),
    (
        "column widths",
        "<table><col style='width:50px'><col><tr><td colspan=2>A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table>",
        &[
            ("A", 0., 0.),
            ("B", 60., 0.),
            ("C", 0., 20.),
            ("D", 50., 20.),
        ],
        40.,
    ),
    (
        "wrapped",
        "<table style='width:40px'><tr><td colspan=2>AAA BBB</td></tr><tr><td>C</td><td>D</td></tr></table>",
        &[
            ("AAA", 0., 0.),
            ("BBB", 0., 20.),
            ("C", 0., 40.),
            ("D", 20., 40.),
        ],
        60.,
    ),
    (
        "visual groups",
        "<table><tfoot><tr><td colspan=2>FFFF</td></tr></tfoot><tbody><tr><td rowspan=0>A</td><td>B</td></tr><tr><td>C</td></tr></tbody></table>",
        &[
            ("A", 0., 0.),
            ("B", 20., 0.),
            ("C", 20., 20.),
            ("FFFF", 0., 40.),
        ],
        60.,
    ),
    (
        "not a cell",
        "<x-table><x-tr><p style='display:table-cell' colspan=2>A</p><x-td>B</x-td></x-tr><x-tr><x-td>C</x-td><x-td>D</x-td></x-tr></x-table>",
        &[
            ("A", 0., 0.),
            ("B", 10., 0.),
            ("C", 0., 20.),
            ("D", 10., 20.),
        ],
        40.,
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
fn authored_spans() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for (name, source, runs, height) in CASES {
        assert!(names.insert(name) && sources.insert(source), "{name}");
        let scene = render(source, 320.);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let matches =
            scene.height == height
                && scene.runs.len() == runs.len()
                && scene.runs.iter().zip(runs).all(|(run, &(text, x, y))| {
                    run.text == text && near(run.x, x) && near(run.y, y)
                });
        if !matches {
            let actual: Vec<_> = scene.runs.iter().map(|r| (&r.text, r.x, r.y)).collect();
            failed.push(format!("{name}: {actual:?} height {}", scene.height));
        }
    }
    println!("{} of {} matched", CASES.len() - failed.len(), CASES.len());
    assert!(failed.is_empty(), "{failed:#?}");
}
