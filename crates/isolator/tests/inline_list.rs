//! The same policy must govern numbering, discovery and marker-only links.
#![cfg(feature = "embedded")]

use protocol::{
    Operation, PageFrame, PageRequest, PageScan, Phase, RasterFrame, RasterRequest, Window,
    render::Mode,
};

const WINDOW: Window = Window {
    width: 96,
    height: 60,
    offset: 0,
};

fn reply(mode: Mode, wire: u32, id: Operation, bytes: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    assert!(guest == native);
    guest
}

fn request(html: &str, bits: u8) -> PageRequest {
    PageRequest {
        window: WINDOW,
        style_blocks: bits,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    }
}

fn page(request: PageRequest) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let data = reply(Mode::Page, 8, id, &bytes);
    PageFrame::read(&data[..], id, WINDOW).unwrap()
}

#[test]
fn inline_list_styles_follow_both_masks_and_match_literal_labels() {
    let html = "<style>i{display:inline list-item;list-style-type:none}\
        a{display:list-item inline flow;list-style-type:decimal;color:red}\
        img{display:none}</style><i></i><i hidden></i>\
        <a href=x style='display:inline list-item;list-style-type:decimal;color:blue;\
        display:inline flow-root list-item flow'></a><img hidden src=hidden><img src=icon>";
    for (bits, label, color) in [
        (0, "2. ", "blue"),
        (1, "1. ", "blue"),
        (2, "2. ", "red"),
        (3, "", "red"),
    ] {
        let request = request(html, bits);
        let id = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        let phase = Phase::Images;
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let scan = reply(Mode::PageImages, 7, id, &bytes);
        let names = PageScan::read_names(&scan[..], id, phase).unwrap().names;
        let expected: &[&str] = if bits & 1 == 0 { &[] } else { &["icon"] };
        assert_eq!(names, expected);
        let frame = page(request);
        let literal = format!(
            "<a href=x style='white-space:pre;text-decoration:none;color:{color}'>{label}</a>"
        );
        let reference = page(self::request(&literal, 0));
        assert!(frame.rgba == reference.rgba, "mask {bits}");
        assert_eq!(frame.hit_test(8, 10), (bits != 3).then_some("x"));
        for x in 0..WINDOW.width {
            assert_eq!(
                frame.hit_test(x, 10),
                reference.hit_test(x, 10),
                "mask {bits} x={x}"
            );
        }
    }
}

#[test]
fn inline_list_wraps_in_v2_and_v4_without_repeating_the_label() {
    let html = "<body style='line-height:20px;font-family:monospace;font-size:16px'>XXXX \
        <a href=x style='display:inline list-item;list-style-type:decimal'>ABC DDDD</a>";
    let request = request(html, 0);
    let id = Operation::new(1, 1, 2).unwrap();
    let mut bytes = Vec::new();
    RasterRequest {
        width: WINDOW.width,
        height: WINDOW.height,
        html: request.html.clone(),
        resources: Default::default(),
    }
    .write(&mut bytes, id)
    .unwrap();
    let data = reply(Mode::Raster, 2, id, &bytes);
    let raster = RasterFrame::read(&data[..], id, WINDOW.width, WINDOW.height).unwrap();
    let frame = page(request);
    assert!(frame.rgba == raster.rgba);
    for (x, y, expected) in [
        (8, 10, None),
        (8, 30, Some("x")),
        (60, 30, Some("x")),
        (8, 50, Some("x")),
        (60, 50, None),
    ] {
        assert_eq!(frame.hit_test(x, y), expected);
        assert_eq!(raster.hit_test(x, y), expected);
    }
}
