//! One observation is every run and the height of one table whose cells
//! set `vertical-align`. Expectations are literals from CSS 2.2 §17.5.3.
use engine::{css, layout::Scene, styled};
use std::collections::HashSet;

#[path = "table_align/controls.rs"]
mod controls;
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
    table{border-spacing:inherit;box-sizing:content-box}td,th{padding:0;vertical-align:top}\
    tbody{display:table-row-group}tr{display:table-row}td{display:table-cell}\
    .t{vertical-align:top}.m{vertical-align:middle}.b{vertical-align:bottom}\
    .l{vertical-align:baseline}.h{height:60px}</style>";

// Doubling a 16 px serif face lowers its baseline by half the difference
// of the pinned hhea ascent and descent: 16 × (1825 − 443) ÷ 2048 ÷ 2.
const LOWER: f64 = 5.3984375;

// Inline middle puts a box's center half an x-height above the baseline,
// which itself lies half of LOWER × 2 below the line's center.
const HALF: f64 = LOWER - 16. * 940. / 2048. / 2.;

const CASES: [Case; 20] = [
    (
        "undeclared",
        "<table><tr><td class=h>A</td><td style='vertical-align:revert'>B</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 20.)],
        60.,
    ),
    (
        "top",
        "<table><tr><td class=h>A</td><td class=t>B</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 0.)],
        60.,
    ),
    (
        "middle",
        "<table><tr><td class=h>A</td><td class=m>B</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 20.)],
        60.,
    ),
    (
        "bottom",
        "<table><tr><td class=h>A</td><td class=b>B</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 40.)],
        60.,
    ),
    (
        "own height",
        "<table><tr><td class='h m'>A</td><td class='h b'>B</td></tr></table>",
        &[("A", 0., 20.), ("B", 10., 40.)],
        60.,
    ),
    (
        "padding",
        "<table><tr><td class=h></td><td class=b style='padding:3px 0 7px'>A</td>\
         <td class=m style='padding:3px 0 7px'>B</td></tr></table>",
        &[("A", 0., 33.), ("B", 10., 18.)],
        60.,
    ),
    (
        "baseline fonts",
        "<table><tr><td class=l>A</td><td class=l style='font-size:32px'>B</td></tr></table>",
        &[("A", 0., LOWER), ("B", 10., 0.)],
        20. + LOWER,
    ),
    (
        "baseline padding",
        "<table><tr><td class=l style='padding-top:15px'>A</td><td class=l>B</td><td>C</td></tr></table>",
        &[("A", 0., 15.), ("B", 10., 15.), ("C", 20., 0.)],
        35.,
    ),
    (
        "baseline grows row",
        "<table><tr><td class=l style='padding-top:15px'>A</td><td class=l>B B</td></tr>\
         <tr><td>C</td></tr></table>",
        &[("A", 0., 15.), ("B B", 10., 15.), ("C", 0., 35.)],
        55.,
    ),
    (
        "baseline first line",
        "<table><tr><td class=l>A<br>B</td><td class=l style='padding-top:5px'>C</td></tr></table>",
        &[("A", 0., 5.), ("B", 0., 25.), ("C", 10., 5.)],
        45.,
    ),
    (
        "no line box",
        "<table><tr><td class=l><div style='width:10px;height:50px'></div></td>\
         <td class=l style='line-height:0'>B</td></tr></table>",
        &[("B", 10., 50. - LOWER)],
        50.,
    ),
    (
        "initial",
        "<table><tr><td style='vertical-align:initial;padding-top:15px'>A</td>\
         <td style='vertical-align:unset'>B</td></tr></table>",
        &[("A", 0., 15.), ("B", 10., 15.)],
        35.,
    ),
    (
        "inherit from row",
        "<table><tr class=b><td class=h>A</td><td style='vertical-align:inherit'>B</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 40.)],
        60.,
    ),
    (
        "rows pass it down",
        "<table class=b><tbody class=b><tr class=b><td class=h>A</td>\
         <td style='vertical-align:revert'>B</td></tr></tbody></table>",
        &[("A", 0., 0.), ("B", 10., 40.)],
        60.,
    ),
    (
        "rejected values",
        "<table><tr><td class=h>A</td><td class=m style='vertical-align:above;vertical-align:5px 5px;\
         vertical-align:top bottom;vertical-align:text-middle'>B</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 20.)],
        60.,
    ),
    (
        "important",
        "<table><tr><td class=h>A</td><td style='vertical-align:bottom!important;vertical-align:top'>B</td></tr></table>",
        &[("A", 0., 0.), ("B", 10., 40.)],
        60.,
    ),
    (
        "spanning middle",
        "<table><tr><td rowspan=2 class=m>A</td><td>B</td></tr><tr><td>C</td></tr></table>",
        &[("A", 0., 10.), ("B", 10., 0.), ("C", 10., 20.)],
        40.,
    ),
    (
        "spanning bottom",
        "<table><tr style='height:30px'><td rowspan=2 class=b>A</td><td class=m>B</td></tr><tr><td>C</td></tr></table>",
        &[("A", 0., 30.), ("B", 10., 5.), ("C", 10., 30.)],
        50.,
    ),
    (
        "spanning baseline",
        "<table><tr><td rowspan=2 class=l>A</td><td class=l style='padding-top:15px'>B</td></tr><tr><td>C</td></tr></table>",
        &[("A", 0., 15.), ("B", 10., 15.), ("C", 10., 35.)],
        55.,
    ),
    (
        "inline boxes use the line",
        "<span class=b>A</span><b class=m>B</b>",
        &[("A", 0., 0.), ("B", 10., HALF)],
        20. + HALF,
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
fn authored_alignment() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for (name, source, runs, height) in CASES {
        assert!(names.insert(name) && sources.insert(source), "{name}");
        let scene = render(source, 320.);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let matches =
            near(scene.height, height)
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
