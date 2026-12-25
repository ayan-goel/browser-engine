//! Omitted and misnested tags inside the interpreted renderer. Every guest
//! reply must equal the native v4 reply byte for byte.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

const WINDOW: Window = Window {
    width: 200,
    height: 160,
    offset: 0,
};

fn draw(html: &str, mask: u8, offset: u32) -> PageFrame {
    let window = Window { offset, ..WINDOW };
    let id = Operation::new(1, 1, 8).unwrap();
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: html.as_bytes().to_vec(),
        resources: [(
            "main.css".into(),
            Resource::Sheet(
                "body{margin:0}table{background:silver}li{border:1px solid lime}".into(),
            ),
        )]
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

const OPEN: &str = "<!doctype html><title>T</title></head><link rel=stylesheet href=main.css>\
    <ul><li><a href=a>A</a><li>B</ul><table border><tr><td><b>C<td><a href=d>D<p>E</a>F\
    <tr>G<td>H<table><td>I<td>J</table><td>K</table><i>L<div>M</i>N</div>";
const CLOSED: &str = "<!doctype html><html><head><title>T</title><link rel=stylesheet href=main.css></head><body>\
    <ul><li><a href=a>A</a></li><li>B</li></ul>G<table border><tbody><tr><td><b>C</b></td>\
    <td><a href=d>D</a><p><a href=d>E</a>F</p></td></tr>\
    <tr><td>H<table><tbody><tr><td>I</td><td>J</td></tr></tbody></table></td><td>K</td></tr></tbody></table>\
    <i>L</i><div><i>M</i>N</div></body></html>";

#[test]
fn open_and_closed_markup_draw_the_same_page() {
    for mask in 0..4 {
        for offset in [0, 25] {
            let actual = draw(OPEN, mask, offset);
            let expected = draw(CLOSED, mask, offset);
            assert!(actual.rgba == expected.rgba, "{mask} {offset}");
            assert_eq!(actual.content_height, expected.content_height);
            for y in (0..WINDOW.height).step_by(3) {
                for x in (0..WINDOW.width).step_by(5) {
                    assert_eq!(actual.hit_test(x, y), expected.hit_test(x, y), "{x} {y}");
                }
            }
        }
    }
}

#[test]
fn a_page_at_the_nesting_limit_is_refused_and_the_next_one_draws() {
    let refused = |html: String| {
        let id = Operation::new(1, 1, 8).unwrap();
        let mut bytes = Vec::new();
        let request = PageRequest {
            window: WINDOW,
            style_blocks: 0,
            html: html.into_bytes(),
            resources: Default::default(),
        };
        request.write(&mut bytes, id).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
        assert!(isolator::serve(8, id.ids(), &bytes).unwrap() == native);
        PageFrame::read(&native[..], id, WINDOW).is_err()
    };
    // Unclosed formatting is reopened in each paragraph, one level deeper.
    let page = |n: usize| (0..n).map(|i| format!("<p><b id={i}>")).collect::<String>();
    assert!(!refused(page(20)));
    assert!(refused(page(254)));
    assert!(refused("<div>x".repeat(300)));
    assert!(draw(OPEN, 0, 0).rgba == draw(CLOSED, 0, 0).rgba);
}

#[test]
fn a_long_table_without_end_tags_finishes() {
    let row = "<tr><td>A<td><font color=red>B<td><p>C<p>D";
    let open = format!("<table>{}</table>", row.repeat(150));
    let closed = format!(
        "<table><tbody>{}</tbody></table>",
        "<tr><td>A</td><td><font color=red>B</font></td><td><p>C</p><p>D</p></td></tr>".repeat(150)
    );
    let actual = draw(&open, 0, 0);
    let expected = draw(&closed, 0, 0);
    assert!(actual.rgba == expected.rgba);
    assert_eq!(actual.content_height, expected.content_height);
}
