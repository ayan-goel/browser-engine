//! List markers, text lines and moved boxes inside the interpreted renderer.
//! Every guest reply must equal the native v4 reply byte for byte.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window, render::Mode};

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

#[test]
fn markers_lines_and_moved_boxes_match_the_native_reply() {
    let page = "<!doctype html><style>body{margin:0}u{color:blue}</style>\
        <ol type=I reversed><li>One<ul><li><p>Two</ul><li>Three</ol>\
        <p><s>Old</s> <u>new <a href=x style='color:red'>link</a></u> H<sub>2</sub>O x<sup>2</sup>\
        <center><table border=1><tr><td nowrap>a b</table></center>";
    for mask in 0..4 {
        for offset in [0, 15, 90] {
            draw(page, mask, offset);
        }
    }
}

#[test]
fn a_marker_paints_without_joining_the_page_title_or_links() {
    let page = |kind: &str| {
        format!(
            "<!doctype html><style>body{{margin:0}}ul{{margin:0;list-style:{kind}}}</style>\
             <ul><li><a href=x>Item</a></ul>"
        )
    };
    let shown = draw(&page("square"), 0, 0);
    let plain = draw(&page("none"), 0, 0);
    assert!(shown.rgba != plain.rgba);
    assert_eq!(shown.content_height, plain.content_height);
    // The item begins at 40 px, and its marker is no part of the link.
    for (x, target) in [(30, None), (42, Some("x"))] {
        assert_eq!(shown.hit_test(x, 8), target);
        assert_eq!(plain.hit_test(x, 8), target);
    }
}
