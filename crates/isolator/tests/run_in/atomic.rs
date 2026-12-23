use super::*;
use protocol::{PageScan, Phase, RasterFrame, RasterRequest, Resource};

fn reply(mode: Mode, wire: u32, id: Operation, bytes: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    assert!(guest == native);
    guest
}

#[test]
fn image_marker_padding_and_receiver_follow_both_masks() {
    let window = Window {
        width: 160,
        height: 80,
        offset: 0,
    };
    let html = b"<style>a{display:run-in flow-root list-item;background:blue;\
        list-style-type:decimal;color:white;width:72px}div{padding-left:24px}</style>\
        <a href=x style='display:inline-block;width:60px;background:red'>\
        <img width=20 height=20 src=icon><img hidden src=hidden></a><div>Z</div>";
    for bits in 0..4 {
        let mut request = PageRequest {
            window,
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let id = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        let phase = Phase::Images;
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let data = reply(Mode::PageImages, 7, id, &bytes);
        assert_eq!(
            PageScan::read_names(&data[..], id, phase).unwrap().names,
            ["icon"]
        );
        request.resources.insert(
            "icon".into(),
            Resource::Image(include_bytes!("../../../../tests/fixtures/pattern.png").to_vec()),
        );
        let id = Operation::new(1, 1, 8).unwrap();
        bytes.clear();
        request.write(&mut bytes, id).unwrap();
        let data = reply(Mode::Page, 8, id, &bytes);
        let frame = PageFrame::read(&data[..], id, window).unwrap();
        let (left, right, color) = match bits {
            0 | 1 => (8, 68, [255, 0, 0, 255]),
            2 => (32, 104, [0, 0, 255, 255]),
            _ => (8, 28, [255; 4]),
        };
        assert_eq!(frame.hit_test(left - 1, 16), None);
        assert_eq!(frame.hit_test(left, 16), Some("x"));
        assert_eq!(frame.hit_test(right - 1, 16), Some("x"));
        assert_eq!(frame.hit_test(right, 16), None);
        let pixel = (16 * 160 + if bits == 2 { 99 } else { 60 }) * 4;
        assert_eq!(&frame.rgba[pixel..pixel + 4], color);
        assert!(frame.rgba.chunks_exact(4).any(|p| p == [239, 106, 68, 255]));
        if bits == 2 {
            // The decimal label must precede the image in the moved box.
            assert!(frame.rgba.chunks_exact(4).enumerate().any(|(i, p)| {
                (32..44).contains(&(i % 160))
                    && (8..27).contains(&(i / 160))
                    && p[0] > 50
                    && p[2] == 255
            }));
        }
    }
}

#[test]
fn auto_width_wrap_and_descendant_hits_agree_on_both_wires() {
    let window = Window {
        width: 96,
        height: 80,
        offset: 0,
    };
    let html = b"<body style='margin:0;line-height:20px'>\
        <img width=60 height=20><a href=x style='display:flow-root inline;padding:2px'>\
        <div style='width:40px;height:10px;background:red'></div>AB</a>";
    let request = PageRequest {
        window,
        style_blocks: 0,
        html: html.to_vec(),
        resources: Default::default(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let data = reply(Mode::Page, 8, id, &bytes);
    let page = PageFrame::read(&data[..], id, window).unwrap();
    let id = Operation::new(1, 1, 2).unwrap();
    bytes.clear();
    RasterRequest {
        width: window.width,
        height: window.height,
        html: request.html,
        resources: request.resources,
    }
    .write(&mut bytes, id)
    .unwrap();
    let data = reply(Mode::Raster, 2, id, &bytes);
    let raster = RasterFrame::read(&data[..], id, window.width, window.height).unwrap();
    assert!(page.rgba == raster.rgba);
    for (x, y, expected) in [
        (0, 19, None),
        (0, 20, Some("x")),
        (43, 53, Some("x")),
        (44, 53, None),
        (0, 54, None),
    ] {
        assert_eq!(page.hit_test(x, y), expected);
        assert_eq!(raster.hit_test(x, y), expected);
    }
}
