//! Drawings, frames and quirks inside the interpreted renderer. Every guest
//! reply must equal the native v4 reply byte for byte.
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
fn a_drawing_with_thousands_of_shapes_is_one_linked_box() {
    let page = |shapes: usize| {
        format!(
            "<!doctype html><title>T</title><style>body{{margin:0}}svg{{background:lime}}</style>\
             <a href=x><svg width=50 height=40><title>Icon</title>{}</svg></a><p>After",
            "<path d=''/>".repeat(shapes)
        )
    };
    // 64 KiB of page source holds about this many shapes.
    let small = draw(&page(1), 0, 0);
    let large = draw(&page(5000), 0, 0);
    assert!(small.rgba == large.rgba);
    assert_eq!(large.content_height, small.content_height);
    assert_eq!(large.title, "T");
    assert_eq!(
        (large.hit_test(49, 20), large.hit_test(51, 20)),
        (Some("x"), None)
    );
    assert!(large.rgba.chunks(4).any(|p| p == [0, 255, 0, 255]));
}

#[test]
fn quirks_and_frames_match_written_out_boxes() {
    let quirks = "<table><tr><td><p>One<p style='width:60;color:ff0000'>Two<td><font size=2>A</font></table>\
        <iframe src=a width=50 height=20 frameborder=0><p>hidden</iframe><xmp><b></xmp>";
    let plain = "<!doctype html><table><tr><td><p style='margin-top:0'>One</p><p style='width:60px;color:#ff0000;margin-bottom:0'>Two</p></td>\
        <td><font size=2>A</font></td></tr></table><div style='height:20px'></div><xmp><b></xmp>";
    for mask in 0..4 {
        for offset in [0, 15] {
            let actual = draw(quirks, mask, offset);
            let expected = draw(plain, mask, offset);
            // Blocked attributes also block the styles of the reference.
            if mask == 0 {
                assert!(actual.rgba == expected.rgba, "{offset}");
                assert_eq!(actual.content_height, expected.content_height);
            }
        }
    }
}
