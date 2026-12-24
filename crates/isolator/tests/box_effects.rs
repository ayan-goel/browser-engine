#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

const WIDTH: u16 = 120;
const HEIGHT: u16 = 100;
const RED: [u8; 4] = [255, 0, 0, 255];

// Compare complete guest and native replies before reading any pixel.
fn render(html: &str, sheet: &str, mask: u8, offset: u32) -> PageFrame {
    let base = "body{margin:0;font-size:20px;line-height:20px}a{display:block}";
    let request = PageRequest {
        window: Window {
            width: WIDTH,
            height: HEIGHT,
            offset,
        },
        html: format!("<link rel=stylesheet href=base>{html}").into_bytes(),
        style_blocks: mask,
        resources: [("base".into(), Resource::Sheet(format!("{base}{sheet}")))].into(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, request.window).unwrap()
}

fn at(frame: &PageFrame, x: u16, y: u16) -> [u8; 4] {
    let i = 4 * (usize::from(y) * usize::from(WIDTH) + usize::from(x));
    frame.rgba[i..i + 4].try_into().unwrap()
}

#[test]
fn style_masks_hide_a_link_and_show_its_child() {
    let html = "<style>a{visibility:hidden}</style>\
        <a href=x><b style='visibility:visible'></b></a>";
    let sheet = "a{background:red;padding-left:10px}b{display:block;width:20px;height:20px;background:blue}";
    for mask in 0..4 {
        let frame = render(html, sheet, mask, 0);
        assert_eq!(frame.content_height, 20);
        let (edge, inner) = match mask {
            0 => (None, Some("x")),
            2 => (None, None),
            _ => (Some("x"), Some("x")),
        };
        assert_eq!(frame.hit_test(5, 10), edge, "mask {mask}");
        assert_eq!(frame.hit_test(15, 10), inner, "mask {mask}");
        let color = if edge.is_some() { RED } else { [255; 4] };
        assert_eq!(at(&frame, 5, 10), color, "mask {mask}");
        let blue = if inner.is_some() {
            [0, 0, 255, 255]
        } else {
            [255; 4]
        };
        assert_eq!(at(&frame, 15, 10), blue, "mask {mask}");
    }
}
