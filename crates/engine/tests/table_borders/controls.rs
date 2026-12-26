//! Compare separated and collapsed tables with ordinary blocks.
use super::*;
use engine::{
    image::Images,
    paint::{Painter, View},
};

pub(super) fn pixels(scene: &Scene, width: usize, height: usize) -> Vec<u8> {
    let view = View {
        width,
        height,
        scroll: 0.,
        scale: 1.,
        focus: None,
    };
    Painter::new()
        .unwrap()
        .render(scene, &Images::default(), view)
        .unwrap()
}

// Later stripes paint over earlier ones, as in the reading of each case.
pub(super) fn blocks(stripes: &[(i32, i32, i32, i32, &str)]) -> String {
    let mut html = String::new();
    let mut bottom = 0;
    for (x, y, width, height, color) in stripes {
        html += &format!(
            "<div style='margin:{}px 0 0 {x}px;width:{width}px;height:{height}px;background:{color}'></div>",
            y - bottom
        );
        bottom = y + height;
    }
    html
}

pub(super) fn equal(source: &str, stripes: &[(i32, i32, i32, i32, &str)]) {
    for width in [160, 1024] {
        let actual = pixels(&render(source, width as f64), width, 120);
        let expected = pixels(&render(&blocks(stripes), width as f64), width, 120);
        assert!(actual == expected, "{source}");
    }
}

#[test]
fn only_the_table_background_shows_in_the_gaps() {
    equal(
        "<table style='border-spacing:4px 6px'><col style='background:blue'><col>\
         <tbody style='background:lime'><tr style='height:20px'><td style='width:20px'></td><td style='width:10px'></td></tr>\
         <tr style='height:10px;background:gray'><td></td><td style='background:white'></td></tr></tbody></table>",
        &[
            (0, 0, 42, 48, "red"),
            (4, 6, 20, 20, "lime"),
            (28, 6, 10, 20, "lime"),
            (4, 32, 20, 10, "gray"),
            (28, 32, 10, 10, "white"),
        ],
    );
    equal(
        "<table style='border-spacing:4px'><col style='background:blue'><col style='background:lime'>\
         <tr style='height:20px'><td style='width:20px'></td><td style='width:10px'></td></tr></table>",
        &[
            (0, 0, 42, 28, "red"),
            (4, 4, 20, 20, "blue"),
            (28, 4, 10, 20, "lime"),
        ],
    );
}

#[test]
fn a_column_color_follows_a_wide_cell_past_its_track() {
    equal(
        "<table style='border-spacing:4px'><col><col style='background:blue'><col>\
         <tr style='height:20px'><td style='width:10px'></td><td colspan=2></td></tr>\
         <tr style='height:10px'><td></td><td style='width:10px'></td><td style='width:20px'></td></tr></table>",
        &[
            (0, 0, 56, 42, "red"),
            (18, 4, 34, 20, "blue"),
            (18, 28, 10, 10, "blue"),
        ],
    );
}

#[test]
fn a_tall_cell_covers_its_inner_gap() {
    equal(
        "<table style='border-spacing:4px'><tr style='height:20px;background:blue'>\
         <td rowspan=2 style='width:20px'></td><td style='width:10px'></td></tr>\
         <tr style='height:10px;background:lime'><td></td></tr></table>",
        &[
            (0, 0, 42, 42, "red"),
            (4, 4, 20, 34, "blue"),
            (28, 4, 10, 20, "blue"),
            (28, 28, 10, 10, "lime"),
        ],
    );
}

#[test]
fn links_stop_at_the_gap_and_targets_keep_row_tops() {
    let scene = render(
        "<x-table style='border-spacing:4px'><x-tr id=one><a href=x style='display:table-cell;width:20px;height:20px'></a>\
         <x-td>B</x-td></x-tr><x-tr id=two><x-td id=cell><a href=y id=link>C</a></x-td></x-tr></x-table>",
        320.,
    );
    for (x, y, link) in [
        (3.5, 10., None),
        (4., 10., Some(0)),
        (23.5, 23.5, Some(0)),
        (24., 10., None),
        (10., 24., None),
        (10., 28., Some(1)),
    ] {
        assert_eq!(scene.hit_test(x, y), link, "({x}, {y})");
    }
    for (id, top) in [("one", 4.), ("two", 28.), ("cell", 28.), ("link", 28.)] {
        assert_eq!(scene.anchors[id], top, "{id}");
    }
}

#[test]
fn anonymous_tables_inherit_from_the_box_around_them() {
    let scene = render(
        "<div style='border-spacing:4px'><x-td style='border-spacing:9px'>A</x-td><x-td>B</x-td></div>",
        320.,
    );
    let runs: Vec<_> = scene.runs.iter().map(|r| (r.x, r.y)).collect();
    assert_eq!(runs, [(4., 4.), (18., 4.)]);
}

#[test]
fn enormous_spacing_stays_finite() {
    let scene = render(
        "<table style='border-spacing:1e300px'><tr><td>A</td><td>B</td></tr><tr><td>C</td></tr></table>",
        320.,
    );
    assert!(scene.height.is_finite());
    assert!(
        scene
            .runs
            .iter()
            .all(|r| r.x.is_finite() && r.y.is_finite())
    );
}

#[test]
fn compacted_column_layers_keep_color_and_anchors() {
    for border in ["separate", "collapse"] {
        let table = |middle: &str, span| {
            render(
                &format!(
                    "<table style='width:100px;border-spacing:4px;border-collapse:{border}'>\
                     <col style='background:lime'>{middle}<col id=last style='background:blue'>\
                     <tr style='height:20px'><td colspan={span}>A</td><td>B</td></tr></table>"
                ),
                160.,
            )
        };
        let compact = table("<col id=empty style='background:black'>", 2);
        let plain = table("", 1);
        assert_eq!(compact.anchors["empty"], compact.anchors["last"]);
        assert_eq!(compact.anchors["last"], plain.anchors["last"]);
        assert!(pixels(&compact, 160, 50) == pixels(&plain, 160, 50));
    }
}
