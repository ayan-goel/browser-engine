//! HTML defaults inside the interpreted renderer. Every guest reply must
//! equal the native v4 reply byte for byte before any geometry is checked.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

const WINDOW: Window = Window {
    width: 200,
    height: 160,
    offset: 0,
};

const EXPLICIT: &str = "<style>t{display:table;border-spacing:2px}r{display:table-row}\
    c{display:table-cell;padding:1px;vertical-align:middle}</style>";

const GIF: &[u8] = include_bytes!("../../../tests/fixtures/pattern.gif");

fn draw(html: &str, mask: u8, offset: u32) -> PageFrame {
    let window = Window { offset, ..WINDOW };
    let id = Operation::new(1, 1, 8).unwrap();
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: html.as_bytes().to_vec(),
        resources: [
            (
                "main.css".into(),
                Resource::Sheet("body{margin:0}p{margin:4px 0}h1{font-size:20px;margin:0}".into()),
            ),
            ("logo.gif".into(), Resource::Image(GIF.to_vec())),
        ]
        .into(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

const HEAD: &str = "<!DOCTYPE html><link rel=stylesheet href=main.css>";
const REST: &str = "<p>One</p><p>Two</p><p><a href=again>Again</a></p>";

#[test]
fn a_logo_table_matches_explicit_css_and_scrolls() {
    let plain = format!(
        "{HEAD}<table bgcolor=silver><tr><td><img src=logo.gif width=60 height=45></td>\
         <td><a href=home><h1>Test</h1></a></td></tr></table>{REST}"
    );
    let explicit = format!(
        "{HEAD}{EXPLICIT}<t style='background:silver'><r><c><img src=logo.gif width=60 height=45></c>\
         <c><a href=home><h1>Test</h1></a></c></r></t>{REST}"
    );
    let actual = draw(&plain, 0, 0);
    let expected = draw(&explicit, 0, 0);
    assert!(actual.rgba == expected.rgba);
    assert_eq!(actual.content_height, expected.content_height);
    // The picture starts after 2 px of spacing and 1 px of padding, and the
    // heading after both paddings and the next gap.
    assert_eq!(actual.hit_test(66, 25), None);
    assert_eq!(actual.hit_test(68, 25), Some("home"));
    let band = draw(&plain, 0, 20);
    let row = 4 * WINDOW.width as usize;
    assert!(band.rgba[..140 * row] == actual.rgba[20 * row..]);
    assert_eq!(band.hit_test(68, 5), Some("home"));
}

#[test]
fn defaults_and_attributes_survive_blocked_author_styles() {
    // The mask blocks author CSS. UA rules and attributes are neither.
    let page = "<table border=2 cellpadding=5 cellspacing=3><tr><th>A</th>\
        <td valign=top bgcolor=red style='background:blue'>B<br>C</td></tr></table>\
        <style>table{display:block}</style><hr><dl><dt>T<dd>D</dl>";
    for mask in 0..4 {
        let frame = draw(page, mask, 0);
        assert!(frame.content_height > 60);
    }
    let blocked = draw(page, 3, 0);
    let plain = draw(&page.replace(" style='background:blue'", ""), 3, 0);
    assert!(blocked.rgba == plain.rgba);
    let red = |frame: &PageFrame| frame.rgba.chunks(4).any(|p| p == [255, 0, 0, 255]);
    assert!(red(&blocked) && !red(&draw(page, 0, 0)));
}

#[test]
fn a_page_of_bordered_tables_finishes_and_recovers() {
    let cells = "<td>A</td>".repeat(20);
    let rows = format!("<tr>{cells}</tr>").repeat(20);
    let table = format!("<table border=1 cellpadding=1>{rows}</table>");
    let one = draw(&table, 0, 0);
    let many = draw(&table.repeat(8), 0, 0);
    assert!(many.rgba == one.rgba);
    assert!(many.content_height > 7 * (one.content_height - 16));
    assert!(draw(&table, 0, 0).rgba == one.rgba);
}
