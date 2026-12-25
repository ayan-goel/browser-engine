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

#[test]
fn contents_controls_image_discovery_and_linked_regions_under_each_mask() {
    let window = Window {
        width: 96,
        height: 64,
        offset: 0,
    };
    let html = b"<style>a,#sheet{display:contents}a{background:red;padding:12px}</style>\
        <a href=next><img width=20 height=16 src=child>\
        <img id=sheet width=10 height=16 src=sheet>\
        <img style='display:contents' width=5 height=16 src=attr>\
        <span hidden><img src=hidden></span></a>";
    for (bits, names, width) in [
        (0, &["child"][..], 20),
        (1, &["child", "sheet"][..], 30),
        (2, &["child", "attr"][..], 25),
        (3, &["child", "sheet", "attr"][..], 35),
    ] {
        let request = PageRequest {
            window,
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let phase = Phase::Images;
        let id = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let result = isolator::serve(7, id.ids(), &bytes).unwrap();
        assert_eq!(
            PageScan::read_names(&result[..], id, phase).unwrap().names,
            names
        );
        let id = Operation::new(1, 1, 8).unwrap();
        bytes.clear();
        request.write(&mut bytes, id).unwrap();
        let result = isolator::serve(8, id.ids(), &bytes).unwrap();
        let frame = PageFrame::read(&result[..], id, window).unwrap();
        // With no pixels supplied, each declared image reserves one transparent
        // link hit. Neither author padding nor the red wrapper can survive.
        assert_eq!(frame.hits.len(), names.len());
        assert!(frame.rgba.iter().all(|&byte| byte == 255));
        assert_eq!(frame.hit_test(7, 16), None);
        assert_eq!(frame.hit_test(8, 16), Some("next"));
        assert_eq!(frame.hit_test(8 + width - 1, 16), Some("next"));
        assert_eq!(frame.hit_test(8 + width, 16), None);
    }
}

#[test]
fn list_marker_pixels_and_hits_obey_both_style_restrictions() {
    let window = Window {
        width: 128,
        height: 80,
        offset: 0,
    };
    let html = b"<!doctype html><style>a{display:block list-item flow;color:red}</style>\
        <ol start=7><a href=next style='list-style-type:none'>X</a></ol>";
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
        protocol::render::serve(protocol::render::Mode::Page, id, &bytes[..], &mut native).unwrap();
        assert!(guest == native, "mask {bits}");
        let frame = PageFrame::read(&guest[..], id, window).unwrap();
        // Only blocking the attribute alone leaves the sheet's item and
        // the ordered list's inherited decimal marker in effect together.
        let marked = bits == 2;
        assert_eq!(frame.hit_test(39, 30), marked.then_some("next"));
        assert_eq!(frame.hit_test(40, 30), None);
        assert_eq!(frame.hit_test(48, 30), Some("next"));
        let ink = frame
            .rgba
            .chunks_exact(4)
            .enumerate()
            .any(|(i, pixel)| i % 128 < 40 && pixel[0] == 255 && pixel[1] < 200);
        assert_eq!(ink, marked);
    }
}

#[test]
fn calculated_marker_ink_follows_the_winning_font_and_style_mask() {
    let window = Window {
        width: 128,
        height: 80,
        offset: 0,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let render = |bits, color: &str| {
        let html = format!(
            "<!doctype html><style>a{{display:list-item;color:{color};font-size:16px}}</style>\
             <ol start=7><a href=next style='font-size:14px'>X</a></ol>"
        );
        let request = PageRequest {
            window,
            style_blocks: bits,
            html: html.into_bytes(),
            resources: Default::default(),
        };
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(protocol::render::Mode::Page, id, &bytes[..], &mut native).unwrap();
        assert!(guest == native, "native mismatch for mask {bits}");
        guest
    };

    // The sheet supplies both the marker and its color. Blocking the
    // attribute alone changes the sign by moving 1em across 15px.
    for (bits, reference) in [(0, "blue"), (1, "red"), (2, "red"), (3, "blue")] {
        let result = render(
            bits,
            "rgb(calc(255*sign(1em - 15px)) 0 calc(255*sign(15px - 1em)))",
        );
        assert!(
            result == render(bits, reference),
            "color mismatch for mask {bits}"
        );
        let frame = PageFrame::read(&result[..], id, window).unwrap();
        let marked = bits & 1 == 0;
        assert_eq!(frame.hit_test(39, 30), marked.then_some("next"));
        let visible = frame.rgba.chunks_exact(4).enumerate().any(|(i, pixel)| {
            i % 128 < 40
                && pixel[1] < 200
                && if bits == 0 {
                    pixel[2] == 255
                } else {
                    pixel[0] == 255
                }
        });
        assert_eq!(visible, marked);
    }
}

#[test]
fn normal_line_height_respects_style_masks_and_matches_native_frames() {
    let window = Window {
        width: 100,
        height: 112,
        offset: 0,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let draw = |html: &str, style_blocks| {
        let request = PageRequest {
            window,
            style_blocks,
            html: html.as_bytes().to_vec(),
            resources: Default::default(),
        };
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(protocol::render::Mode::Page, id, &bytes[..], &mut native).unwrap();
        assert!(guest == native, "mask {style_blocks}");
        PageFrame::read(&guest[..], id, window).unwrap()
    };
    let links = "<a href=a>X</a><br><a href=b>Y</a>";
    let html = format!(
        "<style>body{{font-size:40px;line-height:120%}}div{{font-size:20px}}</style>\
        <div style='line-height:normal;font-size:30px'>{links}</div>"
    );
    // The sheet alone freezes 48px on the parent. The attribute restores
    // normal spacing on the child, even when the sheet is blocked.
    for (mask, size, height) in [(0, 30, 36.), (1, 30, 36.), (2, 20, 48.), (3, 16, 19.2_f64)] {
        let reference =
            format!("<div style='font-size:{size}px;line-height:{height}px'>{links}</div>");
        let frame = draw(&html, mask);
        assert!(frame == draw(&reference, 0), "mask {mask}");
        let boundary = (8. + height).round() as u16;
        assert_eq!(frame.hit_test(9, boundary - 1), Some("a"));
        assert_eq!(frame.hit_test(9, boundary), Some("b"));
    }
}
