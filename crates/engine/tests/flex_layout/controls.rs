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
        ("0 0 50px;max-width:40px", 40.),
        ("1;min-width:45px", 45.),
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
    // The checkbox keeps 13 px and its margins of 3 px, and never grows.
    let rows = texts(html);
    assert_eq!(rows, [at("H", 0., 0.), at("X", 310., 31.)]);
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

#[test]
fn wrapping_narrows_the_minimum_and_keeps_the_first_line_baseline() {
    let html = |width| {
        format!(
            "<main style='width:{width}px'>X<i style='display:inline-flex;flex-wrap:wrap;gap:5px'>\
             <b>AAA</b><b>BB</b></i></main>"
        )
    };
    let wide = [at("X", 0., 0.), at("AAA", 10., 0.), at("BB", 45., 0.)];
    assert_eq!(texts(&html(65)), wide);
    // The outer line breaks first. Then the box fits the 40 px column.
    let narrow = [at("X", 0., 0.), at("AAA", 0., 10.), at("BB", 0., 25.)];
    assert_eq!(texts(&html(40)), narrow);
}

#[test]
fn a_wide_wrapped_list_keeps_source_order_and_reflows() {
    let items: String = (0..1200)
        .map(|n| format!("<a href=l{n} style='flex:0 0 40px'>{}</a>", n % 10))
        .collect();
    let scene = render(&format!(
        "<main style='display:flex;flex-wrap:wrap'>{items}</main>"
    ));
    assert_eq!((scene.height, scene.runs.len()), (1500., 1200));
    for (index, run) in scene.runs.iter().enumerate() {
        let cell = ((index % 8 * 40) as f64, (index / 8 * 10) as f64);
        assert_eq!((run.x, run.y, run.link), (cell.0, cell.1, Some(index)));
    }
}

#[test]
fn a_column_item_that_ignores_its_contents_shows_them_its_flexed_height() {
    let column = |main: &str, body: &str| {
        texts(&format!(
            "<main style='display:flex;flex-direction:column;{main}'><i>H</i>\
             <div style='{body}'><p style='margin:0;height:50%'>P</p>Q</div><i>F</i></main>"
        ))
    };
    let rows = |q, f| {
        [
            at("H", 0., 0.),
            at("P", 0., 10.),
            at("Q", 0., q),
            at("F", 0., f),
        ]
    };
    // Between two rows of text the body grows to 80 px or shrinks to it.
    let tall = "height:100px";
    assert_eq!(column(tall, "flex:1;min-height:0"), rows(50., 90.));
    assert_eq!(column(tall, "height:200px;min-height:0"), rows(50., 90.));
    assert_eq!(
        column(tall, "flex:1;min-height:0;max-height:40px"),
        rows(30., 50.)
    );
    // An automatic minimum needs the contents first and then repeats them.
    assert_eq!(column(tall, "flex:1"), rows(50., 90.));
    // A minimum height alone gives the percentage no basis.
    assert_eq!(
        column("min-height:100px", "flex:1;min-height:0"),
        rows(20., 90.)
    );
}

#[test]
fn late_column_items_nest_and_keep_source_order() {
    let fill = "display:flex;flex-direction:column;flex:1;min-height:0";
    let scene = render(&format!(
        "<main style='display:flex;flex-direction:column;height:100px'>\
         <div style='{fill}'><a href=one style='display:flex;align-items:center;flex:1;min-height:0'>A</a>\
         <a href=two>B</a></div><a href=three>C</a></main>"
    ));
    let runs: Vec<_> = scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.y, r.link))
        .collect();
    // The inner box keeps 90 px and centers A in the 80 px above B.
    let expected = [
        ("A", 35., Some(0)),
        ("B", 80., Some(1)),
        ("C", 90., Some(2)),
    ];
    assert_eq!(runs, expected);
    let links: Vec<_> = scene.items.iter().filter_map(|i| i.link).collect();
    assert!(links.is_sorted(), "{links:?}");
}
