//! Compare discovery and paint on separate fresh guests for every style policy.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, PageScan, Phase, Window, render::Mode};

fn reply(mode: Mode, wire: u32, id: Operation, bytes: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    assert!(guest == native);
    guest
}

#[test]
fn flow_root_link_and_image_follow_author_styles() {
    let window = Window {
        width: 128,
        height: 80,
        offset: 0,
    };
    let html = b"<style>a{display:none;display:block flow-root list-item;margin-left:40px;\
        width:60px;background:blue;color:red;line-height:20px}\
        img{display:none;display:flow-root;margin:6px 0 8px}</style>\
        <a href=next style='display:flow-root;background:red'>\
        <img width=20 height=10 src=visible><img hidden src=hidden></a>";
    for bits in 0..4 {
        let request = PageRequest {
            window,
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let id = Operation::new(1, 1, 7).unwrap();
        let phase = Phase::Images;
        let mut bytes = Vec::new();
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let result = reply(Mode::PageImages, 7, id, &bytes);
        assert_eq!(
            PageScan::read_names(&result[..], id, phase).unwrap().names,
            ["visible"]
        );

        let id = Operation::new(1, 1, 8).unwrap();
        bytes.clear();
        request.write(&mut bytes, id).unwrap();
        let result = reply(Mode::Page, 8, id, &bytes);
        let frame = PageFrame::read(&result[..], id, window).unwrap();
        // With the sheet present the child contributes 6 + 10 + 8 px.
        // Only blocking the attribute alone exposes the sheet's marker.
        let (right, color) = match bits {
            0 => (108, [255, 0, 0, 255]),
            1 => (120, [255, 0, 0, 255]),
            2 => (108, [0, 0, 255, 255]),
            _ => (28, [255; 4]),
        };
        assert_eq!(
            frame.hit_test(39, 16),
            (bits == 2 || bits == 1).then_some("next")
        );
        assert_eq!(frame.hit_test(right - 1, 20), Some("next"));
        assert_eq!(frame.hit_test(right, 20), None);
        let pixel = (16 * 128 + 75) * 4;
        assert_eq!(&frame.rgba[pixel..pixel + 4], color, "mask {bits}");
        if bits & 1 == 0 {
            let marker_ink = frame
                .rgba
                .chunks_exact(4)
                .enumerate()
                .any(|(i, p)| i % 128 < 40 && p[0] == 255 && p[1] < 200);
            assert_eq!(marker_ink, bits == 2);
            assert_eq!(frame.hit_test(50, 31), Some("next"));
            assert_eq!(frame.hit_test(50, 32), None);
        }
    }
}
