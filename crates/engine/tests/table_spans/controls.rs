//! Compare spanning tables with ordinary blocks at explicit coordinates.
use super::*;
use engine::{
    image::Images,
    layout::Paint,
    paint::{PaintError, Painter, View},
};

fn pixels(scene: &Scene, width: usize, height: usize) -> Vec<u8> {
    let view = View {
        width,
        height,
        scroll: 0.,
        scale: 1.,
        focus: None,
    };
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let frame = painter.render(scene, &images, view).unwrap();
    assert_eq!(
        painter
            .render_with_cancel(scene, &images, view, || true)
            .unwrap_err(),
        PaintError::Cancelled
    );
    assert_eq!(painter.render(scene, &images, view).unwrap(), frame);
    frame
}

// Position every box independently. A block per color stripe avoids any
// table code in the reference.
fn blocks(stripes: &[(f64, f64, f64, f64, &str)]) -> String {
    let mut html = "<style>body{margin:0}</style>".to_owned();
    let mut bottom = 0.;
    for (x, y, width, height, color) in stripes {
        html += &format!(
            "<div style='margin:{}px 0 0 {x}px;width:{width}px;height:{height}px;background:{color}'></div>",
            y - bottom
        );
        bottom = y + height;
    }
    html
}

fn equal(source: &str, stripes: &[(f64, f64, f64, f64, &str)]) {
    for width in [160, 1024] {
        let actual = pixels(&render(source, width as f64), width, 120);
        let expected = pixels(&render(&blocks(stripes), width as f64), width, 120);
        assert!(actual == expected, "{source}");
    }
}

#[test]
fn spanning_backgrounds_match_blocks() {
    equal(
        "<table><tr style='height:20px'><td rowspan=2 style='width:30px;background:red'></td>\
         <td style='width:40px;background:blue'></td><td style='width:20px'></td></tr>\
         <tr style='height:30px'><td colspan=2 style='background:lime'></td></tr></table>",
        &[
            (0., 0., 30., 50., "red"),
            (30., 0., 40., 20., "blue"),
            (30., 20., 60., 30., "lime"),
        ],
    );
}

#[test]
fn row_color_follows_its_cells_and_skips_carried_ones() {
    // The first row paints behind its tall cell. The second row starts to
    // the right of that cell, even when its own color is translucent.
    equal(
        "<table><tr style='height:20px;background:#ff000080'><td rowspan=2 style='width:30px'></td>\
         <td style='width:40px'></td></tr>\
         <tr style='height:30px;background:#0000ff80'><td></td></tr></table>",
        &[
            (0., 0., 70., 20., "#ff000080"),
            (0., 20., 30., 30., "#ff000080"),
            (30., 20., 40., 30., "#0000ff80"),
        ],
    );
}

#[test]
fn border_and_background_layers_stay_below_every_run() {
    let scene = render(
        "<table style='background:gray'><tbody style='background:silver'>\
         <tr style='background:red'><td rowspan=2 style='border:2px solid blue'>A</td><td>B</td></tr>\
         <tr style='background:lime'><td>C</td></tr></tbody></table>",
        320.,
    );
    let first = scene
        .items
        .iter()
        .position(|i| matches!(i.paint, Paint::Text { .. }))
        .unwrap();
    assert!(
        scene.items[first..]
            .iter()
            .all(|i| matches!(i.paint, Paint::Text { .. }))
    );
    let order: Vec<_> = scene.runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(order, ["A", "B", "C"]);
}

#[test]
fn links_ids_and_reading_order_survive_spans() {
    let source = "<table><tfoot><tr id=foot><td colspan=3><a href=f id=note>F</a></td></tr></tfoot>\
        <tbody id=body><tr><td colspan=2 id=wide><a href=a id=first>AAAA</a></td>\
        <td rowspan=2 id=tall><div style='height:60px'><a href=b>B</a></div></td></tr>\
        <tr id=second><td><a href=c id=third>C</a></td><td>D</td></tr></tbody></table>";
    for width in [80., 320., 1024.] {
        let scene = render(source, width);
        assert_eq!(scene.links, ["f", "a", "b", "c"]);
        let order: Vec<_> = scene
            .runs
            .iter()
            .map(|r| (r.text.as_str(), r.link))
            .collect();
        assert_eq!(
            order,
            [
                ("AAAA", Some(1)),
                ("B", Some(2)),
                ("C", Some(3)),
                ("D", None),
                ("F", Some(0))
            ]
        );
        for (id, top) in [
            ("body", 0.),
            ("wide", 0.),
            ("first", 0.),
            ("tall", 0.),
            ("second", 30.),
            ("third", 30.),
            ("foot", 60.),
            ("note", 60.),
        ] {
            assert_eq!(scene.anchors[id], top, "{id} at {width}");
        }
        for (x, y, link) in [
            (39.5, 19.5, Some(1)),
            (40., 0., Some(2)),
            (5., 29.5, None),
            (5., 30., Some(3)),
            (5., 60., Some(0)),
        ] {
            assert_eq!(scene.hit_test(x, y), link, "({x}, {y})");
        }
    }
}

#[test]
fn a_linked_spanning_cell_owns_its_whole_area() {
    let scene = render(
        "<x-table><x-tr style='height:20px'><a href=x style='display:table-cell;width:30px'></a>\
         <x-td rowspan=2 style='width:10px'></x-td></x-tr><x-tr style='height:20px'><x-td></x-td></x-tr></x-table>",
        320.,
    );
    assert_eq!(scene.hit_test(29.5, 19.5), Some(0));
    assert_eq!(scene.hit_test(30., 19.5), None);
    assert_eq!(scene.hit_test(29.5, 20.), None);
    let row = render(
        "<x-table><a href=x style='display:table-row;height:20px'><x-td rowspan=2 style='width:30px'></x-td>\
         <x-td style='width:10px'></x-td></a><x-tr style='height:20px'><x-td></x-td></x-tr></x-table>",
        320.,
    );
    assert_eq!(row.hit_test(29.5, 39.5), Some(0));
    assert_eq!(row.hit_test(30., 19.5), Some(0));
    assert_eq!(row.hit_test(30., 20.), None);
}

#[test]
fn nested_and_inline_tables_move_with_a_stretched_row() {
    let nested =
        "<table><tr><td rowspan=2>X</td><td><a href=n>N</a></td></tr><tr><td>M</td></tr></table>";
    let source = format!(
        "<table><tr><td rowspan=2><div style='height:100px'></div></td><td>T</td></tr>\
         <tr><td>{nested}<p style='position:absolute;margin:0'>P</p></td></tr></table>"
    );
    let scene = render(&source, 320.);
    let at = |text: &str| {
        let run = scene.runs.iter().find(|r| r.text == text).unwrap();
        (run.x, run.y)
    };
    // Rows of 20 and 40 px share the remaining 40 px equally.
    assert_eq!(at("T"), (0., 0.));
    assert_eq!(at("X"), (0., 40.));
    assert_eq!(at("N"), (10., 40.));
    assert_eq!(at("M"), (10., 60.));
    assert_eq!(at("P"), (0., 80.));
    assert_eq!(scene.hit_test(15., 45.), Some(0));
    assert_eq!(scene.height, 100.);
}
