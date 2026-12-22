//! The guest must apply the supplied restrictions on every fresh instance.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, PageScan, Phase, Window};

#[test]
fn inline_restrictions_apply_to_discovery_and_paint() {
    let window = Window {
        width: 32,
        height: 32,
        offset: 0,
    };
    let html = b"<style>body{background:#f00}#x{display:none}</style>\
        <body style='background:#00f'><br><img id=x src=x><img style='display:none' src=y>";
    for bits in 0..4 {
        let request = PageRequest {
            window,
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        for (mode, phase) in [(6, Phase::Sheets), (7, Phase::Images)] {
            let id = Operation::new(1, 1, mode.into()).unwrap();
            let mut bytes = Vec::new();
            PageScan {
                request: request.clone(),
                phase,
            }
            .write(&mut bytes, id)
            .unwrap();
            let result = isolator::serve(mode, id.ids(), &bytes).unwrap();
            let names = PageScan::read_names(&result[..], id, phase).unwrap().names;
            let expected: &[&str] = match (phase, bits) {
                (Phase::Sheets, _) | (_, 0) => &[],
                (_, 1) => &["x"],
                (_, 2) => &["y"],
                _ => &["x", "y"],
            };
            assert_eq!(names, expected);
            bytes[40] |= 4;
            assert!(isolator::serve(mode, id.ids(), &bytes).is_err());
        }
        let id = Operation::new(1, 1, 8).unwrap();
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let result = isolator::serve(8, id.ids(), &bytes).unwrap();
        let frame = PageFrame::read(&result[..], id, window).unwrap();
        let rgb = match bits {
            0 | 1 => [0, 0, 255],
            2 => [255, 0, 0],
            _ => [255, 255, 255],
        };
        let pixel = (10 * 32 + 10) * 4;
        assert_eq!(&frame.rgba[pixel..pixel + 3], &rgb);
        bytes[40] |= 4;
        assert!(isolator::serve(8, id.ids(), &bytes).is_err());
    }
}
