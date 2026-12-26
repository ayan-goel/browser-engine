//! The same heading receives different display and spacing under each policy.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window, render::Mode};

#[test]
fn run_in_moves_the_link_into_the_padded_block_only_with_author_style() {
    let window = Window {
        width: 128,
        height: 80,
        offset: 0,
    };
    let html =
        b"<style>a{display:none;display:run-in list-item;background:red;list-style-type:decimal}\
        div{padding:10px 0 0 40px}</style>\
        <a href=next style='display:run-in;background:blue'>X</a><div>Y</div>";
    for bits in 0..4 {
        let request = PageRequest {
            window,
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let id = Operation::new(1, 1, 8).unwrap();
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
        assert!(guest == native);
        let frame = PageFrame::read(&guest[..], id, window).unwrap();
        assert_eq!(frame.content_height, [44, 34, 44, 52][bits as usize]);
        let (x, y) = if bits & 1 == 0 { (48, 18) } else { (8, 8) };
        assert_eq!(frame.hit_test(x - 1, y), None);
        assert_eq!(frame.hit_test(x, y), Some("next"));
        assert_eq!(frame.hit_test(x + 14, y), (bits == 2).then_some("next"));
        assert_eq!(frame.hit_test(x + 50, y), None);
        let at = (y as usize * 128 + x as usize) * 4;
        let color = match bits {
            0 | 1 => [0, 0, 255, 255],
            2 => [255, 0, 0, 255],
            _ => [255; 4],
        };
        assert_eq!(&frame.rgba[at..at + 4], color, "mask {bits}");
        assert_eq!(frame.hit_test(8, 30), None);
    }
}

#[path = "run_in/atomic.rs"]
mod atomic;
