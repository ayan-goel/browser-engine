//! Interactions beyond the counted fragments. These add no observations.
use super::render;

fn texts(html: &str) -> Vec<(String, f64, f64)> {
    let scene = render(html);
    let runs = scene.runs.iter();
    runs.map(|r| (r.text.clone(), r.x, r.y)).collect()
}

fn at(text: &str, x: f64, y: f64) -> (String, f64, f64) {
    (text.into(), x, y)
}

#[test]
fn intrinsic_width_includes_fixed_gaps_and_ignores_percentages() {
    for (gap, second, after) in [("0", 10., 20.), ("7px", 17., 27.), ("50%", 20., 20.)] {
        let html = format!("<span style='display:inline-flex;gap:{gap}'><i>A</i><i>B</i></span>C");
        assert_eq!(
            texts(&html),
            [at("A", 0., 0.), at("B", second, 0.), at("C", after, 0.)],
            "{gap}"
        );
    }
}

#[test]
fn moved_items_carry_nested_layout_targets_and_outer_baseline() {
    let html = "<main style='display:flex;align-items:end;height:60px'>\
        <div><div style='display:flex;align-items:center;height:30px'><a href=x id=t>A</a>\
        <b style='display:block;height:20px;width:10px'></b></div>\
        <div style='position:absolute'>P</div></div></main>";
    let scene = render(html);
    assert_eq!(texts(html), [at("A", 0., 40.), at("P", 0., 60.)]);
    assert_eq!(scene.anchors["t"], 40.);
    assert_eq!(scene.hit_test(5., 45.), Some(0));
    assert_eq!(scene.hit_test(5., 35.), None);
    let inline = "X<span style='display:inline-flex;align-items:baseline'>\
        <i>A</i><i style='line-height:30px'>B</i></span>";
    // Both items share the outer line's baseline.
    let rows = texts(inline);
    assert_eq!([rows[0].2, rows[1].2, rows[2].2], [10., 10., 0.]);
}

#[test]
fn tables_and_controls_keep_their_box_while_aligned() {
    let rows = texts(
        "<main style='display:flex;align-items:center;height:50px'>\
        <section style='display:table'>T</section><i style='height:10px'>I</i></main>",
    );
    assert_eq!(rows, [at("T", 0., 20.), at("I", 10., 20.)]);
}

#[test]
fn intrinsic_contributions_follow_inflexible_bases() {
    for (flex, width) in [
        ("0 0 50px", 50.),
        ("0 1 50px", 30.),
        ("1 0 50px", 50.),
        ("1", 30.),
        ("0 1 0", 10.),
    ] {
        let html = format!("<i style='display:inline-flex'><b style='flex:{flex}'>A B</b></i>C");
        let rows = texts(&html);
        assert_eq!(rows.last().unwrap(), &at("C", width, 0.), "{flex}");
    }
}

#[test]
fn a_stretched_box_without_text_exposes_its_final_bottom_edge() {
    let row = |align| {
        texts(&format!(
            "<i style='display:inline-flex'><b style='width:5px'></b>\
             <b style='width:5px;height:40px;align-self:{align}'></b></i>X"
        ))
    };
    // The aside path must agree with the ordinary stretched row.
    assert_eq!(row("start"), row("stretch"));
    assert!(row("start")[0].2 > 20.);
}

#[test]
fn reversal_keeps_text_links_and_paint_in_source_order() {
    for direction in ["row-reverse", "column-reverse"] {
        let scene = render(&format!(
            "<main style='display:flex;flex-direction:{direction}'>\
             <a href=one>A</a><a href=two>B</a><a href=three>C</a></main>"
        ));
        let text: Vec<_> = scene
            .runs
            .iter()
            .map(|r| (r.text.as_str(), r.link))
            .collect();
        assert_eq!(text, [("A", Some(0)), ("B", Some(1)), ("C", Some(2))]);
        assert_eq!(scene.links, ["one", "two", "three"]);
        let links: Vec<_> = scene.items.iter().filter_map(|i| i.link).collect();
        assert!(links.is_sorted(), "{links:?}");
        // The first source item is last on screen.
        assert!((scene.runs[0].x, scene.runs[0].y) > (scene.runs[2].x, scene.runs[2].y));
    }
}

#[test]
fn columns_contribute_widths_and_nest_inside_other_contexts() {
    let column = "display:inline-flex;flex-direction:column;gap:5px";
    let html = format!("<i style='{column}'><b>AAA</b><b style='width:20px'>B</b></i>C");
    assert_eq!(
        texts(&html),
        [at("AAA", 0., 0.), at("B", 0., 15.), at("C", 30., 0.)]
    );
    let html = "<main style='display:flex;flex-direction:column;height:60px'>\
        <div style='flex:1'>H</div><div style='display:flex;justify-content:end'><i>X</i></div>\
        <input type=checkbox style='flex:1'></main>";
    // The checkbox keeps 14 px plus two borders and never grows.
    let rows = texts(html);
    assert_eq!(rows, [at("H", 0., 0.), at("X", 310., 34.)]);
}

#[test]
fn nested_columns_format_each_word_once_per_pass() {
    use engine::{css, html::parse, styled};
    let calls = std::cell::Cell::new(0);
    let html = format!(
        "<style>i{{display:flex;flex-direction:column;padding-top:1px}}</style>{}X",
        "<i>".repeat(250)
    );
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, 320., &|_, _| {
        calls.set(calls.get() + 1);
        10.
    });
    assert_eq!((calls.get(), scene.runs[0].y), (2, 258.));
}
