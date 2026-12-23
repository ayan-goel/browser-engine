#![cfg(feature = "embedded")]

use protocol::{
    Operation, PageFrame, PageRequest, PageScan, Phase, Resource, Window, render::Mode,
};

fn compare(mode: Mode, wire: u32, id: Operation, request: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), request).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, request, &mut native).unwrap();
    assert!(guest == native, "wire {wire}");
    guest
}

#[test]
fn attribute_matches_preserve_style_policy_in_discovery_and_paint() {
    let html = b"<link rel=stylesheet href=base><style>\
        nav a[href][aria-current=page]{width:36px} img[data-kind=badge]{display:none}\
        [href='not-a-sheet']{background:red}</style>\
        <nav><a href=help aria-current=page style='height:14px'></a></nav>\
        <img data-kind=badge src=badge style='display:none'>";
    let css =
        "body{margin:0}nav > [href][style]{display:block;width:18px;height:7px;background:blue}";
    let window = Window {
        width: 48,
        height: 16,
        offset: 0,
    };
    for (mask, width, height) in [(0, 36, 14), (1, 18, 14), (2, 36, 7), (3, 18, 7)] {
        let mut req = PageRequest {
            window,
            style_blocks: mask,
            html: html.to_vec(),
            resources: Default::default(),
        };
        for (phase, mode, wire, expected) in [
            (Phase::Sheets, Mode::PageSheets, 6, &["base"][..]),
            (
                Phase::Images,
                Mode::PageImages,
                7,
                if mask == 3 { &["badge"][..] } else { &[] },
            ),
        ] {
            if phase == Phase::Images {
                req.resources
                    .insert("base".into(), Resource::Sheet(css.into()));
            }
            let id = Operation::new(1, 1, u64::from(wire)).unwrap();
            let mut bytes = Vec::new();
            PageScan {
                request: req.clone(),
                phase,
            }
            .write(&mut bytes, id)
            .unwrap();
            let result = compare(mode, wire, id, &bytes);
            assert_eq!(
                PageScan::read_names(&result[..], id, phase).unwrap().names,
                expected
            );
        }

        // A blocked style attribute remains present for the linked selector.
        // Only the inline height declaration is suppressed by that bit.
        let id = Operation::new(1, 1, 8).unwrap();
        let mut bytes = Vec::new();
        req.write(&mut bytes, id).unwrap();
        let result = compare(Mode::Page, 8, id, &bytes);
        let frame = PageFrame::read(&result[..], id, window).unwrap();
        for y in 0..height {
            for x in 0..window.width {
                let pixel = 4 * usize::from(y * window.width + x);
                let color = if x < width {
                    [0, 0, 255, 255]
                } else {
                    [255; 4]
                };
                assert_eq!(frame.rgba[pixel..pixel + 4], color, "mask {mask}");
                assert_eq!(frame.hit_test(x, y), (x < width).then_some("help"));
            }
        }
        assert_eq!(frame.hit_test(0, height), None);
    }
}
