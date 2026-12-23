//! A heading and its linked code sample change independently under the two policy bits.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

#[test]
fn shorthand_controls_heading_wrap_and_code_hits() {
    let html = b"<link rel=stylesheet href=base>\
        <style>h2{font:700 20px/24px Georgia,serif}</style>\
        <h2><a href=chapter>123456</a></h2>\
        <pre style='font:16px/20px Unknown,serif'><a href=example>7890</a></pre>";
    // Pinned serif digits advance half an em. Equal ink and background
    // expose the line-height box without depending on antialiasing.
    let css = "body,h2,pre{margin:0}h2,pre{font:12px/16px serif}\
        h2{width:40px;overflow-wrap:anywhere}a{color:red;background:red}";
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width: 64,
        height: 72,
        offset: 0,
    };
    for mask in 0..4 {
        let request = PageRequest {
            window,
            style_blocks: mask,
            html: html.to_vec(),
            resources: [("base".into(), Resource::Sheet(css.into()))].into(),
        };
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
        let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
        assert!(guest == native, "mask {mask}");
        let frame = PageFrame::read(&guest[..], id, window).unwrap();

        let wrap = mask & 1 == 0;
        let top = if wrap { 48 } else { 16 };
        let (width, height) = if mask & 2 == 0 { (32, 20) } else { (24, 16) };
        assert_eq!(frame.content_height, u32::from(top + height), "mask {mask}");
        for y in 0..72u16 {
            for x in 0..64u16 {
                let link = match y {
                    0..24 if wrap && x < 40 => Some("chapter"),
                    24..48 if wrap && x < 20 => Some("chapter"),
                    0..16 if !wrap && x < 36 => Some("chapter"),
                    _ if (top..top + height).contains(&y) && x < width => Some("example"),
                    _ => None,
                };
                let rgba = if link.is_some() {
                    [255, 0, 0, 255]
                } else {
                    [255; 4]
                };
                let at = 4 * usize::from(y * 64 + x);
                assert_eq!(&frame.rgba[at..at + 4], &rgba, "mask {mask} at {x},{y}");
                assert_eq!(frame.hit_test(x, y), link, "mask {mask} at {x},{y}");
            }
        }
    }
}
