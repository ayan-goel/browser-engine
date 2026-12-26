//! Joined margins inside the interpreted renderer.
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
fn joined_margins_match_the_native_reply_and_move_the_background() {
    let page = "<!doctype html><style>body{margin:0}</style><div style='background:lime'>\
        <div><p style='margin:30px 0'><a href=x>One</a></p></div></div>\
        <ul><li><p>Two</p></li></ul><i style='float:left'>k</i><h2 style='clear:both'>End</h2>";
    for mask in 0..4 {
        for offset in [0, 25, 90] {
            draw(page, mask, offset);
        }
    }
    let frame = draw(page, 0, 0);
    let pixel = |y: usize| &frame.rgba[(y * 200 + 150) * 4..][..4];
    // The fill starts with the first line, not above its margin.
    assert_eq!(
        (pixel(29), pixel(31)),
        (&[255; 4][..], &[0, 255, 0, 255][..])
    );
    assert_eq!(
        (frame.hit_test(5, 25), frame.hit_test(5, 35)),
        (None, Some("x"))
    );
}

#[test]
fn a_deep_first_child_path_stays_within_the_fuel_limit() {
    let page = format!(
        "<!doctype html>{}{}x",
        "<div>".repeat(150),
        "<p></p>".repeat(6000)
    );
    assert!(draw(&page, 0, 0).content_height > 0);
}
