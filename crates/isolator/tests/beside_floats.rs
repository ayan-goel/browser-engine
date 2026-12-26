//! Boxes beside floats, and surplus pictures, inside the interpreted renderer.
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
fn boxes_beside_floats_match_the_native_reply_and_keep_their_links() {
    let page = "<!doctype html><style>body{margin:0}i{float:left;width:60px;height:50px;background:red}\
        </style><i></i><div style='overflow:hidden;background:lime'><a href=x>One</a></div>\
        <table><tr><td>Two</table><p style='clear:left'>Three<br clear=all>Four";
    for mask in 0..4 {
        for offset in [0, 15, 60] {
            draw(page, mask, offset);
        }
    }
    let frame = draw(page, 0, 0);
    let pixel = |x: usize| &frame.rgba[(5 * 200 + x) * 4..][..4];
    assert_eq!(
        (pixel(30), pixel(150)),
        (&[255, 0, 0, 255][..], &[0, 255, 0, 255][..])
    );
    assert_eq!(
        (frame.hit_test(30, 8), frame.hit_test(65, 8)),
        (None, Some("x"))
    );
}

#[test]
fn a_page_with_more_pictures_than_places_still_draws() {
    let page = format!("<!doctype html>{}end", "<img src=a.png alt=k>".repeat(200));
    assert!(draw(&page, 0, 0).content_height > 0);
}
