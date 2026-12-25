//! Spanning tables inside the interpreted renderer. Every guest reply must
//! equal the native v4 reply byte for byte before any geometry is checked.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window, render::Mode};

const WINDOW: Window = Window {
    width: 160,
    height: 120,
    offset: 0,
};

// Undo the HTML table defaults so that coordinates count only written lengths.
const ROLES: &str = "<!doctype html><style>body{margin:0;line-height:20px}table{display:table}\
    table{border-spacing:inherit;box-sizing:content-box}td,th{padding:0;vertical-align:top}\
    tbody{display:table-row-group}tr{display:table-row}td{display:table-cell}</style>";

fn draw(html: String, mask: u8, offset: u32) -> PageFrame {
    let window = Window { offset, ..WINDOW };
    let id = Operation::new(1, 1, 8).unwrap();
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: html.into_bytes(),
        resources: Default::default(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

// Compare a table with blocks at written-out coordinates, then repeat it in
// a window scrolled by 12 px.
fn equal(table: &str, blocks: &str, mask: u8) -> PageFrame {
    let actual = draw(format!("{ROLES}{table}"), mask, 0);
    let expected = draw(format!("<style>body{{margin:0}}</style>{blocks}"), 0, 0);
    assert!(actual.rgba == expected.rgba, "{table}");
    let band = draw(format!("{ROLES}{table}"), mask, 12);
    let row = 4 * WINDOW.width as usize;
    assert!(band.rgba[..108 * row] == actual.rgba[12 * row..]);
    for (x, y) in [(5, 25), (35, 25), (65, 45), (100, 60)] {
        assert_eq!(band.hit_test(x, y - 12), actual.hit_test(x, y));
    }
    actual
}

#[test]
fn spans_match_blocks_and_carry_links() {
    let frame = equal(
        "<table><tr style='height:20px'><td rowspan=2 style='width:30px;background:red'></td>\
         <td style='width:40px;background:blue'></td><td style='width:20px'></td></tr>\
         <tr style='height:30px'><td style='background:lime'><a href=wide style='display:table-cell;width:40px;height:30px'></a></td>\
         <td style='background:gray'></td></tr>\
         <tr style='height:10px'><td colspan=3 style='background:silver'></td></tr></table>",
        "<div style='width:30px;height:50px;background:red'></div>\
         <div style='margin:-50px 0 0 30px;width:40px;height:20px;background:blue'></div>\
         <div style='margin-left:30px;width:40px;height:30px;background:lime'></div>\
         <div style='margin:-30px 0 0 70px;width:20px;height:30px;background:gray'></div>\
         <div style='width:90px;height:10px;background:silver'></div>",
        0,
    );
    assert_eq!(frame.content_height, 60);
    for (x, y, link) in [
        (29, 25, None),
        (30, 19, None),
        (30, 20, Some("wide")),
        (69, 49, Some("wide")),
        (70, 49, None),
        (69, 50, None),
    ] {
        assert_eq!(frame.hit_test(x, y), link, "({x}, {y})");
    }
}

#[test]
fn blocked_styles_leave_span_attributes_inert() {
    let page = |attributes: &str| {
        format!("{ROLES}<table><tr><td {attributes}><a href=x>A</a></td><td>B</td></tr></table>")
    };
    for mask in 0..4 {
        let plain = draw(page(""), mask, 0);
        let wide = draw(page("colspan=1000 rowspan=65534"), mask, 0);
        assert!(plain.rgba == wide.rgba);
        assert_eq!(wide.hit_test(4, 10), plain.hit_test(4, 10));
    }
}

#[test]
fn exhausted_slots_finish_within_the_fixed_fuel_and_recover() {
    let rows = "<tr><td>R</td></tr>".repeat(9);
    let block =
        format!("<table><tr><td colspan=1000 rowspan=10>W</td><td>E</td></tr>{rows}</table>");
    let reference = draw(format!("{ROLES}{block}"), 0, 0);
    let hostile = draw(format!("{ROLES}{}", block.repeat(40)), 0, 0);
    assert_eq!(hostile.content_height, 40 * reference.content_height);
    assert!(hostile.rgba == reference.rgba);
    assert!(draw(format!("{ROLES}{block}"), 0, 0).rgba == reference.rgba);
}

#[test]
fn aligned_cells_move_links_and_text_together() {
    let frame = equal(
        "<table><tr><td style='height:60px;width:20px;background:red'></td>\
         <td style='vertical-align:bottom;background:lime;width:30px'><a href=low style='color:lime'>AB</a></td>\
         <td style='vertical-align:middle;background:blue;width:30px'><a href=mid style='color:blue'>AB</a></td></tr></table>",
        "<div style='width:20px;height:60px;background:red'></div>\
         <div style='margin:-60px 0 0 20px;width:30px;height:60px;background:lime'></div>\
         <div style='margin:-60px 0 0 50px;width:30px;height:60px;background:blue'></div>",
        0,
    );
    for (x, y, link) in [
        (22, 39, None),
        (22, 40, Some("low")),
        (22, 59, Some("low")),
        (52, 19, None),
        (52, 20, Some("mid")),
        (52, 40, None),
    ] {
        assert_eq!(frame.hit_test(x, y), link, "({x}, {y})");
    }
}

#[test]
fn spacing_shows_the_table_under_both_style_policies() {
    // A link can only be a cell itself outside HTML's own table elements.
    let table = "<style>main{display:table;border-spacing:4px 6px}section{display:table-row}</style>\
         <main style='background:red'><section style='height:20px;background:blue'>\
         <a href=x style='display:table-cell;width:20px'></a><span style='display:table-cell;width:10px'></span></section></main>";
    let shown = equal(
        table,
        "<div style='width:42px;height:32px;background:red'></div>\
         <div style='margin:-26px 0 0 4px;width:20px;height:20px;background:blue'></div>\
         <div style='margin:-20px 0 0 28px;width:10px;height:20px;background:blue'></div>",
        0,
    );
    assert_eq!(shown.hit_test(3, 10), None);
    assert_eq!(shown.hit_test(4, 6), Some("x"));
    assert_eq!(shown.hit_test(24, 10), None);
    for mask in 1..4 {
        let frame = draw(format!("{ROLES}{table}"), mask, 0);
        assert_eq!(frame.hit_test(4, 6), None, "mask {mask}");
    }
}

#[test]
fn collapsed_borders_match_blocks_and_answer_hits() {
    // A link can only be a cell itself outside HTML's own table elements.
    let table = "<style>main{display:table;border-collapse:collapse}section{display:table-row}</style>\
         <main><section><a href=x style='display:table-cell;width:20px;height:20px;border:2px solid blue'></a>\
         <span style='display:table-cell;width:20px;border:4px solid lime'></span></section></main>";
    let frame = equal(
        table,
        "<div style='margin-top:1px;width:24px;height:24px;background:blue'></div>\
         <div style='margin:-22px 0 0 2px;width:20px;height:20px;background:white'></div>\
         <div style='margin:-23px 0 0 22px;width:28px;height:26px;background:lime'></div>\
         <div style='margin:-22px 0 0 26px;width:20px;height:18px;background:white'></div>",
        0,
    );
    for (x, y, link) in [
        (0, 1, Some("x")),
        (21, 12, Some("x")),
        (22, 12, None),
        (12, 24, Some("x")),
        (12, 25, None),
    ] {
        assert_eq!(frame.hit_test(x, y), link, "({x}, {y})");
    }
    for mask in 1..4 {
        draw(format!("{ROLES}{table}"), mask, 0);
    }
}

#[test]
fn a_full_border_lattice_finishes_within_the_fixed_fuel() {
    // 256 × 256 slots charge the whole budget with only 511 cells.
    let page = |rows: usize| {
        draw(
            format!(
                "{ROLES}<style>table{{border-collapse:collapse}}td{{height:1px;border:2px solid blue}}</style>\
                 <table><tr>{}</tr>{}</table>",
                "<td></td>".repeat(256),
                "<tr><td></td></tr>".repeat(rows - 1)
            ),
            0,
            0,
        )
        .content_height
    };
    assert_eq!(page(256), 256 * 3 + 2);
    assert_eq!(page(257), 257 * 5);
    assert_eq!(page(256), 256 * 3 + 2);
}
