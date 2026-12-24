//! Interactions beyond the counted fragments. These add no observations.
use super::render;
use engine::{css, html::parse, layout::Scene, styled};

fn texts(html: &str) -> Vec<(String, f64, f64)> {
    let scene = render(html);
    let runs = scene.runs.iter();
    runs.map(|r| (r.text.clone(), r.x, r.y)).collect()
}

fn at(text: &str, x: f64, y: f64) -> (String, f64, f64) {
    (text.into(), x, y)
}

#[test]
fn tables_take_their_area_inside_any_outer_grid() {
    let table = "<section style='display:table;float:left'>T</section>";
    let inner = format!(
        "<div style='display:grid;grid-template-columns:20px 30px;justify-items:end'>\
         <i>A</i>{table}<b>B</b></div>"
    );
    let rows = [at("A", 10., 0.), at("T", 40., 0.), at("B", 10., 10.)];
    assert_eq!(texts(&inner), rows);
    // The outer streamed grid must not mistake the table for its own row.
    let outer = texts(&format!(
        "<main style='display:grid'><u>X</u>{inner}<u>Y</u></main>"
    ));
    let rows = [
        at("X", 0., 0.),
        at("A", 10., 10.),
        at("T", 40., 10.),
        at("B", 10., 20.),
        at("Y", 0., 30.),
    ];
    assert_eq!(outer, rows);
}

#[test]
fn both_intrinsic_widths_reach_an_inline_grid() {
    let html = |columns: &str| {
        format!(
            "<i style='display:inline-grid;grid-template-columns:{columns};gap:5px'>\
             <b>AA BB</b><b>C</b></i>D"
        )
    };
    for (columns, end) in [
        ("auto auto", 65.),
        ("20px 1fr", 35.),
        ("1fr 1fr", 105.),
        ("min-content 30px", 55.),
        ("repeat(auto-fill,40px)", 40.),
        ("50% 50%", 65.),
    ] {
        let rows = texts(&html(columns));
        assert_eq!(rows.last().unwrap().1, end, "{columns}");
    }
    // The narrow container falls back to the minimum of both tracks.
    let narrow = format!("<main style='width:30px'>{}</main>", html("auto auto"));
    let rows = [
        at("AA", 0., 0.),
        at("BB", 0., 10.),
        at("C", 25., 0.),
        at("D", 0., 20.),
    ];
    assert_eq!(texts(&narrow), rows);
}

#[test]
fn final_rows_give_children_a_definite_height() {
    let page = |rows: &str| {
        texts(&format!(
            "<main style='display:grid;height:100px;grid-template-rows:{rows}'><i>H</i>\
             <div><p style='margin:0;height:50%'>P</p>Q</div></main>"
        ))
    };
    // The body row is 90 px high, so half of it ends at 55 px.
    let definite = [at("H", 0., 0.), at("P", 0., 10.), at("Q", 0., 55.)];
    assert_eq!(page("auto minmax(0,1fr)"), definite);
    // An automatic minimum needs the contents first. The percentage then
    // has no basis, as in a flex column.
    let content = [at("H", 0., 0.), at("P", 0., 10.), at("Q", 0., 20.)];
    assert_eq!(page("auto 1fr"), content);
}

#[test]
fn late_rows_keep_source_order_for_text_links_and_paint() {
    let scene = render(
        "<main style='display:grid;height:60px;grid-template-rows:minmax(0,1fr) auto'>\
         <a href=one>A</a><a href=two>B</a><a href=three style='grid-row:1;grid-column:1'>C</a></main>",
    );
    let runs: Vec<_> = scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.y, r.link))
        .collect();
    // Two automatic rows of 10 px follow the locked C, which gets the rest.
    let expected = [("A", 40., Some(0)), ("B", 50., Some(1)), ("C", 0., Some(2))];
    assert_eq!(
        (runs, &scene.links[..]),
        (
            expected.to_vec(),
            &["one", "two", "three"].map(String::from)[..]
        )
    );
}

fn images(html: &str) -> (Scene, usize) {
    let doc = parse(
        [format!("<body style='margin:0;line-height:10px'>{html}").as_bytes()],
        None,
    );
    let doc = doc.unwrap();
    let styles = css::compute(&doc, &|_| None);
    let calls = std::cell::Cell::new(0);
    let measure = |s: &str, _| 10. * s.chars().count() as f64;
    let scene = styled::with_images(&doc, &styles, 200., &measure, &|_| {
        calls.set(calls.get() + 1);
        Some(styled::Picture {
            index: 0,
            width: 80,
            height: 40,
        })
    });
    (scene, calls.get())
}

#[test]
fn pictures_keep_their_ratio_and_load_once() {
    let picture = |style: &str| {
        let html = format!(
            "<main style='display:grid;width:100px;grid-template-columns:1fr 1fr'>\
             <img style='{style}'><b>B</b></main>"
        );
        let (scene, calls) = images(&html);
        assert_eq!(calls, 1);
        let rect = scene.items[0].bounds;
        (rect.x, rect.width, rect.height, scene.runs[0].x)
    };
    // A natural size holds its column open. One that follows the column
    // leaves equal fractions alone.
    assert_eq!(picture(""), (0., 80., 40., 80.));
    assert_eq!(picture("width:100%"), (0., 50., 25., 50.));
    assert_eq!(picture("max-width:100%"), (0., 50., 25., 50.));
    assert_eq!(picture("width:20px;justify-self:end"), (30., 20., 10., 50.));
    assert_eq!(picture("max-height:10px"), (0., 20., 10., 50.));
    assert_eq!(
        picture("min-width:0;justify-self:stretch"),
        (0., 50., 25., 50.)
    );
}

#[test]
fn boxless_wrappers_positions_and_hidden_items_take_no_cell() {
    let rows = texts(
        "<main style='display:grid;grid-template-columns:20px 20px'>\
         <div style='display:contents'><i>A</i><i hidden>-</i><i>B</i></div> \
         <i style='position:absolute'>P</i>text<i>C</i></main>",
    );
    let expected = [
        at("A", 0., 0.),
        at("B", 20., 0.),
        at("text", 0., 10.),
        at("C", 20., 10.),
        at("P", 0., 0.),
    ];
    assert_eq!(rows, expected);
}

#[test]
fn the_first_row_supplies_the_container_baseline() {
    let grid = |align: &str| {
        texts(&format!(
            "X<i style='display:inline-grid;grid-template-columns:20px 20px;align-items:{align}'>\
             <b>A</b><b style='line-height:30px'>B</b><b>C</b></i>"
        ))
    };
    let baseline = grid("baseline");
    assert_eq!(
        [baseline[0].2, baseline[1].2, baseline[2].2],
        [10., 10., 0.]
    );
    let start = grid("start");
    assert_eq!([start[0].2, start[1].2, start[2].2], [0., 0., 0.]);
}

#[test]
fn nested_grids_format_each_word_once_per_pass() {
    let calls = std::cell::Cell::new(0);
    let html = format!(
        "<style>i{{display:grid;grid-template:none;grid-template-columns:auto;padding-top:1px}}\
         </style>{}X",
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
fn a_long_list_fills_rows_in_source_order() {
    let items: String = (0..3000)
        .map(|n| format!("<a href=l{n}>{}</a>", n % 10))
        .collect();
    let scene = render(&format!(
        "<main style='display:grid;grid-template-columns:repeat(auto-fill,40px)'>{items}</main>"
    ));
    assert_eq!((scene.height, scene.runs.len()), (3750., 3000));
    for (index, run) in scene.runs.iter().enumerate() {
        let cell = ((index % 8 * 40) as f64, (index / 8 * 10) as f64);
        assert_eq!((run.x, run.y, run.link), (cell.0, cell.1, Some(index)));
    }
}

#[test]
fn hostile_track_counts_stay_visible_and_leave_later_grids_whole() {
    // Each grid asks for 2,000 tracks. The document pays for 32 of them.
    let hostile = "<main style='display:grid;grid-template-columns:repeat(1000,1px);\
        grid-template-rows:repeat(1000,1px)'><b>H</b></main>"
        .repeat(80);
    let html = format!(
        "{hostile}<div style='display:grid;grid-template-columns:20px 20px'><i>A</i><i>B</i></div>"
    );
    let rows = texts(&html);
    assert_eq!(rows.iter().filter(|r| r.0 == "H").count(), 80);
    let [.., a, b] = &rows[..] else { panic!() };
    assert_eq!((b.1 - a.1, b.2 - a.2), (20., 0.));
    // Spans, far lines and absurd sizes keep every coordinate finite.
    let html = "<main style='display:grid;grid-template-columns:repeat(1000,16777216fr);gap:1e300px'>\
        <i style='grid-area:1;grid-row:span 1000;grid-column:span 1000'>A</i>\
        <i style='grid-row:-99999;width:1e300px'>B</i><i style='grid-column:99999'>C</i></main>";
    let scene = render(html);
    assert_eq!(scene.runs.len(), 3);
    assert!(
        scene
            .runs
            .iter()
            .all(|r| r.x.is_finite() && r.y.is_finite())
    );
}
