//! Local geometry observations. Each row owns one fragment and all its runs.
use engine::{css, html::parse, layout::Scene, styled};
use std::collections::HashSet;

type Run = (&'static str, f64, f64, f64);
type Case = (&'static str, &'static str, &'static [Run]);

// A 100 px content width, 20 px strut and 10 px advances make the expected
// text, x, y and width independent of the renderer and installed fonts.
const CASES: [Case; 24] = [
    ("default", " AB  ", &[("AB", 0., 0., 20.)]),
    (
        "start",
        "<main style='text-align:end'><div style='text-align:start'>A</div></main>",
        &[("A", 0., 0., 10.)],
    ),
    (
        "left",
        "<main style='text-align:center'><div style='text-align:left'>AB</div></main>",
        &[("AB", 0., 0., 20.)],
    ),
    (
        "fraction",
        "<div style='width:91px;text-align:center'>ABC</div>",
        &[("ABC", 30.5, 0., 30.)],
    ),
    (
        "right",
        "<div style='text-align:right'> A   B  </div>",
        &[("A B", 70., 0., 30.)],
    ),
    (
        "end",
        "<div style='text-align:end;margin-left:3px;padding:2px 4px;border:1px solid red;width:50%'>AB</div>",
        &[("AB", 38., 3., 20.)],
    ),
    (
        "inherit",
        "<main style='text-align:right'><span style='display:contents'><div style='width:60%'>X</div></span>Y</main>",
        &[("X", 50., 0., 10.), ("Y", 90., 20., 10.)],
    ),
    (
        "inline",
        "<div style='text-align:center'>A<b style='text-align:end'>BC</b></div>",
        &[("A", 35., 0., 10.), ("BC", 45., 0., 20.)],
    ),
    (
        "wrap",
        "<div style='text-align:right;width:65px'>AA BBB CCCC D EE</div>",
        &[
            ("AA BBB", 5., 0., 60.),
            ("CCCC D", 5., 20., 60.),
            ("EE", 45., 40., 20.),
        ],
    ),
    (
        "break",
        "<div style='text-align:center'>ABC<br><br>D</div>",
        &[("ABC", 35., 0., 30.), ("D", 45., 40., 10.)],
    ),
    (
        "pre-line",
        "<div style='white-space:pre-line;text-align:end'> A  \n  BC </div>",
        &[("A", 90., 0., 10.), ("BC", 80., 20., 20.)],
    ),
    (
        "nowrap",
        "<div style='white-space:nowrap;text-align:center;width:30px'> A  BC </div>",
        &[("A BC", 0., 0., 40.)],
    ),
    (
        "tabs",
        "<div style='white-space:pre;text-align:right'>A\tB</div>",
        &[
            ("A", 10., 0., 10.),
            (" ", 20., 0., 70.),
            ("B", 90., 0., 10.),
        ],
    ),
    (
        "hang",
        "<div style='white-space:pre-wrap;text-align:center;width:50px'>A  BBB</div>",
        &[("A  ", 20., 0., 30.), ("BBB", 10., 20., 30.)],
    ),
    (
        "preserve",
        "<div style='white-space:pre-wrap;text-align:right'>A  \nB </div>",
        &[("A  ", 70., 0., 30.), ("B ", 80., 20., 20.)],
    ),
    (
        "spaces",
        "<div style='white-space:break-spaces;text-align:end;width:35px'>A  B</div>",
        &[("A  ", 5., 0., 30.), ("B", 25., 20., 10.)],
    ),
    (
        "mixed",
        "<div style='white-space:pre-wrap;text-align:right;width:40px'><span style='white-space:break-spaces'>A </span> BCD</div>",
        &[("A  ", 20., 0., 30.), ("BCD", 10., 20., 30.)],
    ),
    (
        "float",
        "<div style='text-align:center'><i style='float:left;width:30px;height:40px'></i><i style='float:right;width:20px;height:20px'></i>AAA BBBB CCCC</div>",
        &[
            ("AAA", 40., 0., 30.),
            ("BBBB", 45., 20., 40.),
            ("CCCC", 30., 40., 40.),
        ],
    ),
    (
        "inside-float",
        "<div style='text-align:right'><div style='float:left;width:40px'>A</div>B</div>",
        &[("A", 30., 0., 10.), ("B", 90., 0., 10.)],
    ),
    (
        "outside",
        "<div style='display:list-item;margin-left:30px;text-align:right'>A</div>",
        &[("•", 12., 0., 10.), ("A", 90., 0., 10.)],
    ),
    (
        "inside",
        "<div style='text-align:center'><span style='display:inline list-item'>AB</span></div>",
        &[("• ", 30., 0., 20.), ("AB", 50., 0., 20.)],
    ),
    (
        "table",
        "<div style='display:table;width:100px;text-align:end'><b style='display:table-cell'>A</b><b style='display:table-cell;text-align:center'>B</b></div>",
        &[("A", 40., 0., 10.), ("B", 70., 0., 10.)],
    ),
    (
        "atom",
        "<div style='text-align:right'><span style='display:inline-block;width:50px;text-align:center'>XY</span>Z</div>",
        &[("XY", 55., 0., 20.), ("Z", 90., 0., 10.)],
    ),
    (
        "recovery",
        "<div style='text-align:right;text-align:center left!important;width:60px'>AB</div>",
        &[("AB", 40., 0., 20.)],
    ),
];

fn render(fragment: &str, width: f64) -> Scene {
    let html = format!("<body style='margin:0;line-height:20px'>{fragment}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, width, &|s, _| 10. * s.chars().count() as f64)
}

#[test]
fn authored_line_matrix() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = 0;
    for (name, input, expected) in CASES {
        assert!(names.insert(name) && sources.insert(input));
        let scene = render(input, 100.);
        let actual: Vec<_> = scene
            .runs
            .iter()
            .map(|r| (r.text.as_str(), r.x, r.y, r.width))
            .collect();
        if actual != expected {
            eprintln!("{name}: expected {expected:?}, got {actual:?}");
            failed += 1;
        }
    }
    eprintln!(
        "authored text-align: {}/24 passed, {failed} failed, 0 skipped",
        CASES.len() - failed
    );
    assert_eq!(failed, 0);
}

#[path = "text_align/controls.rs"]
mod controls;
