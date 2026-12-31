//! Verify that the guest and native renderer sample the same uncut rectangle.
#![cfg(feature = "embedded")]

use protocol::{
    Operation, PageFrame, PageRequest, PageScan, Phase, Resource, Window, render::Mode,
};

fn response(mode: Mode, wire: u32, id: Operation, input: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), input).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, input, &mut native).unwrap();
    assert!(native == guest, "wire {wire}");
    guest
}

fn paint(page: &PageRequest) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    page.write(&mut bytes, id).unwrap();
    let data = response(Mode::Page, 8, id, &bytes);
    PageFrame::read(&data[..], id, page.window).unwrap()
}

#[test]
fn masks_keep_gradient_endpoints_local_to_the_link() {
    let sheet = "body{margin:0}a{display:block;width:4px;height:4px;background:blue;\
               background-image:linear-gradient(to right, red,blue)}";
    let html = b"<link rel=stylesheet href=base><style>\
        a{background-image:linear-gradient(to top,blue,red);background:url(ignored) url(twice)}</style>\
        <a href=next style='background-image:linear-gradient(transparent,red)'></a>";
    let rows = [
        [223, 0, 32, 255],
        [159, 0, 96, 255],
        [96, 0, 159, 255],
        [32, 0, 223, 255],
    ];
    for mask in 0..4 {
        let mut page = PageRequest {
            window: Window {
                width: 8,
                height: 6,
                offset: 0,
            },
            html: html.to_vec(),
            style_blocks: mask,
            resources: [("base".into(), Resource::Sheet(sheet.into()))].into(),
        };
        let id = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        PageScan {
            request: page.clone(),
            phase: Phase::Images,
        }
        .write(&mut bytes, id)
        .unwrap();
        let data = response(Mode::PageImages, 7, id, &bytes);
        assert!(
            PageScan::read_names(&data[..], id, Phase::Images)
                .unwrap()
                .names
                .is_empty()
        );
        for offset in [0, 1, 3, 4] {
            page.window.offset = offset;
            let frame = paint(&page);
            assert_eq!(frame.content_height, 4);
            for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
                let (x, y) = (i % 8, i / 8 + offset as usize);
                let link = x < 4 && y < 4;
                // The attribute composites a red alpha ramp onto blue.
                // Blocking it leaves the reversed sheet or the linked ramp.
                let color = if !link {
                    [255; 4]
                } else {
                    match mask {
                        0 | 1 => rows[3 - y],
                        2 => rows[y],
                        _ => rows[x],
                    }
                };
                assert_eq!(pixel, color, "mask {mask}, x={x} y={y}");
                assert_eq!(
                    frame.hit_test(x as u16, (i / 8) as u16),
                    link.then_some("next")
                );
            }
        }
    }
}

#[test]
fn the_border_and_clipped_inline_ink_keep_the_original_gradient_origin() {
    let request = PageRequest {
        window: Window {
            width: 3,
            height: 4,
            // The pinned 16 px serif strut puts this inline block at
            // y=3.3984375. Its first covered pixel center is row 3.
            offset: 3,
        },
        style_blocks: 0,
        html: b"<body style='margin:0;line-height:4px'><a href=read style='display:inline-block;\
            width:4px;height:2px;margin-left:-2px;border:1px solid black;\
            background:linear-gradient(to right,black,white)'></a>"
            .to_vec(),
        resources: Default::default(),
    };
    let page = paint(&request);
    for y in 0..4 {
        for x in 0..3 {
            // The partially visible 6 px border box starts at -2.
            let gray = if y == 0 || y == 3 {
                0
            } else {
                [106, 149, 191][x]
            };
            let pos = (y * 3 + x) * 4;
            assert_eq!(page.rgba[pos..pos + 4], [gray, gray, gray, 255]);
            assert_eq!(page.hit_test(x as u16, y as u16), Some("read"));
        }
    }
}
