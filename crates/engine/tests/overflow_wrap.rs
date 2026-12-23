//! One observation is the complete sequence of lines of one original fragment.
use engine::{css, html::parse, layout::Scene, styled};
use std::collections::HashSet;

type Case = (&'static str, &'static str, &'static [&'static str]);

// The column fits three advances. Keep the expected lines literal and
// independent of the line builder, font tables and host rasterizer.
const CASES: [Case; 24] = [
    ("default", "ABCD", &["ABCD"]),
    (
        "normal",
        "<div style='overflow-wrap:normal'>ABCDEF</div>",
        &["ABCDEF"],
    ),
    (
        "anywhere",
        "<div style='overflow-wrap:anywhere'>ABCDEFG</div>",
        &["ABC", "DEF", "G"],
    ),
    (
        "break-word",
        "<div style='overflow-wrap:break-word'>ABCDEF</div>",
        &["ABC", "DEF"],
    ),
    (
        "alias",
        "<a href=note style='word-wrap:anywhere'>/read/7</a>",
        &["/re", "ad/", "7"],
    ),
    (
        "inherit",
        "<main style='overflow-wrap:anywhere'><span style='display:contents'><b>ABCD</b></span></main>",
        &["ABC", "D"],
    ),
    (
        "reset",
        "<div style='word-wrap:anywhere'><span style='overflow-wrap:initial'>ABCD</span></div>",
        &["ABCD"],
    ),
    (
        "important",
        "<div style='word-wrap:break-word!important;overflow-wrap:normal'>ABCDE</div>",
        &["ABC", "DE"],
    ),
    (
        "recovery",
        "<div style='overflow-wrap:anywhere;word-wrap:normal auto!important'>ABCDE</div>",
        &["ABC", "DE"],
    ),
    (
        "natural",
        "<div style='overflow-wrap:anywhere'>A BB CCC</div>",
        &["A", "BB", "CCC"],
    ),
    (
        "fresh",
        "<div style='overflow-wrap:anywhere'>A ABCD Z</div>",
        &["A", "ABC", "D Z"],
    ),
    (
        "forced",
        "<div style='word-wrap:break-word'>AA<br>BBBB</div>",
        &["AA", "BBB", "B"],
    ),
    (
        "nowrap",
        "<div style='white-space:nowrap;overflow-wrap:anywhere'>AB   CDEF</div>",
        &["AB CDEF"],
    ),
    (
        "pre",
        "<div style='white-space:pre;overflow-wrap:break-word'>A  B\nCDEF</div>",
        &["A  B", "CDEF"],
    ),
    (
        "pre-line",
        "<div style='overflow-wrap:anywhere;white-space:pre-line'> ABCD \n EFGH </div>",
        &["ABC", "D", "EFG", "H"],
    ),
    (
        "pre-wrap",
        "<div style='white-space:pre-wrap;overflow-wrap:anywhere'>ABC   DEFG</div>",
        &["ABC   ", "DEF", "G"],
    ),
    (
        "break-spaces",
        "<div style='white-space:break-spaces;overflow-wrap:anywhere'>ABCD  EF</div>",
        &["ABC", "D  ", "EF"],
    ),
    (
        "marks",
        "<span style='word-wrap:break-word'>ABe\u{301}\u{302}CD</span>",
        &["ABe\u{301}\u{302}", "CD"],
    ),
    (
        "unicode",
        "<div style='overflow-wrap:anywhere'>Éøçàß</div>",
        &["Éøç", "àß"],
    ),
    (
        "styled",
        "<div style='overflow-wrap:anywhere'>A<b>BCD</b>EF</div>",
        &["ABC", "DEF"],
    ),
    (
        "edges",
        "<a style='overflow-wrap:anywhere;padding:0 5px' href=go>ABCDE</a>",
        &["AB", "CD", "E"],
    ),
    (
        "zero",
        "<div style='width:0;overflow-wrap:anywhere'>XYZ</div>",
        &["X", "Y", "Z"],
    ),
    (
        "min-anywhere",
        "<span style='display:inline-block;overflow-wrap:anywhere'>ABCDE</span>",
        &["ABC", "DE"],
    ),
    (
        "min-break-word",
        "<span style='display:inline-block;overflow-wrap:break-word'>ABCDE</span>",
        &["ABCDE"],
    ),
];

fn render(fragment: &str, width: f64) -> Scene {
    let html = format!("<body style='margin:0;line-height:20px'>{fragment}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, width, &|s, _| {
        // The two fixture accents stay on the preceding base.
        10. * s
            .chars()
            .filter(|c| !matches!(c, '\u{301}' | '\u{302}'))
            .count() as f64
    })
}

#[test]
fn authored_overflow_wrap_matrix() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = 0;
    for (name, source, expected) in CASES {
        assert!(names.insert(name) && sources.insert(source));
        let scene = render(source, 30.);
        let mut lines = Vec::<String>::new();
        let mut consecutive = true;
        for run in &scene.runs {
            if lines.is_empty() || run.y == lines.len() as f64 * 20. {
                lines.push(String::new());
            }
            consecutive &= run.y == (lines.len() - 1) as f64 * 20.;
            lines.last_mut().unwrap().push_str(&run.text);
        }
        if !consecutive || lines != expected || scene.height != expected.len() as f64 * 20. {
            failed += 1;
            eprintln!(
                "{name}: expected {expected:?}, got {lines:?} at height {}",
                scene.height
            );
        }
    }
    eprintln!(
        "authored overflow-wrap: {}/24 passed, {failed} failed, 0 skipped",
        CASES.len() - failed
    );
    assert_eq!(failed, 0);
}

#[path = "overflow_wrap/controls.rs"]
mod controls;
