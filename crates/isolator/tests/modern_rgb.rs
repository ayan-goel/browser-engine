//! Modern color syntax must respect the existing inline style restrictions.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window};

#[test]
fn modern_rgb_reaches_the_guest_frame_only_from_permitted_styles() {
    let window = Window {
        width: 32,
        height: 32,
        offset: 0,
    };
    let html = b"<style>body{background:rgb(100% 0 0 / 50%)}</style>\
        <body style='background:rgba(0 0% 255 / .5);background:rgb(0,0,0/.5)'><br>";
    // The invalid mixed separator must leave the attribute's blue intact.
    // Blocking the attribute exposes the element rule. Blocking both leaves white.
    for (bits, expected) in [
        (0, [127, 127, 255, 255]),
        (1, [127, 127, 255, 255]),
        (2, [255, 127, 127, 255]),
        (3, [255, 255, 255, 255]),
    ] {
        let request = PageRequest {
            window,
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let id = Operation::new(1, 1, 8).unwrap();
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let result = isolator::serve(8, id.ids(), &bytes).unwrap();
        let frame = PageFrame::read(&result[..], id, window).unwrap();
        let offset = (10 * 32 + 10) * 4;
        assert_eq!(&frame.rgba[offset..offset + 4], expected, "mask {bits}");
    }
}
