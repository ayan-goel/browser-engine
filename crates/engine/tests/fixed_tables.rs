//! Coordinates measured in Chrome at a 600 px viewport. Fixed tables use
//! the declared columns and first row even if later text would overflow.
use engine::{css, html, layout::Scene, styled};

fn render(body: &str) -> Scene {
    let source = format!(
        "<!doctype html><style>body{{margin:0;width:600px}}td{{padding:0}}\
         table{{border-spacing:0;width:300px;table-layout:fixed}}</style>{body}"
    );
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 600., &|s, _| s.chars().count() as f64 * 8.)
}

fn starts(body: &str) -> Vec<f64> {
    render(body).runs.iter().map(|r| r.x).collect()
}

#[test]
fn the_first_row_and_column_elements_set_the_tracks() {
    let cases: &[(&str, &[f64])] = &[
        (
            "<tr><td>a<td>bbbb<td>c<tr><td>d<td width=260>e<td>f",
            &[0., 100., 200., 0., 100., 200.],
        ),
        ("<tr><td width=0>a<td width=100>b<td>c", &[0., 100., 200.]),
        (
            "<tr><td style='width:0'>a<td width=100>b<td>c",
            &[0., 0., 100.],
        ),
        ("<tr><td width=50%>a<td width=150>b<td>c", &[0., 150., 300.]),
        ("<tr><td width=60%>a<td width=60%>b<td>c", &[0., 150., 300.]),
        ("<tr><td width=20%>a<td width=30%>b", &[0., 120.]),
        ("<tr><td width=20%>a<td width=30>b", &[0., 60.]),
        ("<tr><td width=180>a<td width=150>b<td>c", &[0., 180., 330.]),
        ("<col width=80><col><tr><td width=200>a<td>b", &[0., 80.]),
        (
            "<tr><td colspan=2 width=160>a<td>b<tr><td>c<td>d<td>e",
            &[0., 160., 0., 80., 160.],
        ),
        (
            "<col width=100><col><tr><td colspan=2 width=160>a<td>b<tr><td>c<td>d<td>e",
            &[0., 180., 0., 100., 180.],
        ),
        (
            "<tr><td style='padding:0 8px;width:50%'>a<td>b",
            &[8., 166.],
        ),
        (
            "<tr><td style='padding:0 8px;width:50%;box-sizing:border-box'>a<td>b",
            &[8., 150.],
        ),
        (
            "<tr><td>a<td>b<tr><td>c<td>d<td>e",
            &[0., 100., 0., 100., 200.],
        ),
        ("<tr><td colspan=2>a<td>b", &[0., 200.]),
    ];
    for (row, expected) in cases {
        assert_eq!(starts(&format!("<table>{row}</table>")), *expected, "{row}");
    }
}

#[test]
fn gaps_inside_a_span_only_count_once() {
    let table = "<table style='border-spacing:10px'><tr><td colspan=2 width=160>a<td>b\
         <tr><td>c<td>d<td>e</table>";
    assert_eq!(starts(table), [10., 180., 10., 95., 180.]);
}

#[test]
fn fixed_requires_a_width_and_explicit_inheritance() {
    let row = "<tr><td>a<td>bbb</table>";
    let page = |rule| {
        starts(&format!(
            "<div style='table-layout:fixed'>\
        <table style='{rule}'>{row}</div>"
        ))
    };
    for rule in [
        "table-layout:auto",
        "table-layout:revert",
        "table-layout:initial",
        "table-layout:unset",
    ] {
        assert_eq!(page(rule), [0., 75.], "{rule}");
    }
    assert_eq!(page("width:auto"), [0., 8.]);
    assert_eq!(page("table-layout:inherit"), [0., 150.]);
    assert_eq!(page("table-layout:fixed invalid"), [0., 150.]);
    assert_eq!(page("table-layout:auto;table-layout:FIXED"), [0., 150.]);
    assert_eq!(page("width:0"), [0., 0.]);
}

#[test]
fn the_larger_percentage_carries_its_own_padding() {
    for (column, cell, expected) in [(30, 60, 196.), (60, 30, 180.), (30, 30, 90.)] {
        let page = format!(
            "<table><col width={column}%><tr>\
            <td style='padding:0 8px;width:{cell}%'>a<td>b</table>"
        );
        assert_eq!(starts(&page), [8., expected]);
    }

    let page = "<table><tr><td style='padding:0 8px;width:60%'>a<td width=60%>b<td>c</table>";
    let positions = starts(page);
    // Chrome rounds column boundaries to layout units. Compare the first
    // normalized percentage plus its padding within one such unit.
    assert!((positions[1] - 157.59375).abs() < 1. / 64.);
    assert!((positions[2] - 300.).abs() < 1. / 64.);
}

#[test]
fn a_large_span_preserves_only_the_charged_slots() {
    let page = "<table style='width:1001px'><tr><td colspan=9999999>a<td>b</table>";
    assert_eq!(starts(page), [0., 1000.]);
    // All-zero constraints and an empty table must not produce a nonfinite width.
    let zero = "<table style='width:0'><tr><td width=50%>a<td width=50%>b</table>";
    assert_eq!(starts(zero), [0., 0.]);
    assert!(starts("<table></table>").is_empty());
}

#[test]
fn column_groups_with_and_without_explicit_columns() {
    let page = |mode, width, columns| {
        starts(&format!(
            "<table style='table-layout:{mode};width:400px'>\
             <colgroup style='width:{width}'>{columns}</colgroup>\
             <tr><td>a<td>bbb<td>c</table>"
        ))
    };
    let cols = "<col><col width=60>";
    assert_eq!(page("fixed", "80px", cols), [0., 170., 230.]);
    assert_eq!(page("fixed", "50%", cols), [0., 170., 230.]);
    assert_eq!(page("auto", "50%", cols), [0., 170., 230.]);
    assert_eq!(page("auto", "80px", cols), [0., 80., 140.]);
    assert_eq!(page("fixed", "50%", ""), [0., 200., 300.]);
    assert_eq!(page("auto", "50%", ""), [0., 200., 350.]);
    // An empty group before explicit columns still owns its implicit track.
    let before = "<table><colgroup style='width:80px'></colgroup>\
                  <colgroup><col width=20><col></colgroup><tr><td>a<td>b<td>c</table>";
    assert_eq!(starts(before), [0., 80., 100.]);
}
