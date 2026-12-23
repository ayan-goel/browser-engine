//! A document band carries a row offset, never a new sticky viewport.
#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn paint(page: &PageRequest) -> Result<PageFrame, Error> {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    page.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(
        native == guest,
        "window {:?}, mask {}",
        page.window,
        page.style_blocks
    );
    PageFrame::read(&guest[..], id, page.window)
}

#[test]
fn style_masks_and_offsets_preserve_one_shifted_document() {
    let sheet = "body{margin:0}a{display:block}#head{position:sticky;top:3px;\
        background:blue;height:4px;width:8px}#tail{background:red;height:28px}";
    let html = b"<link rel=stylesheet href=base><style>#head{top:5px}</style>\
        <a href=first id=head style='width:4px'></a><a href=second id=tail></a>";
    for (mask, top, width) in [(0, 5, 4), (1, 3, 4), (2, 5, 8), (3, 3, 8)] {
        let mut req = PageRequest {
            window: Window {
                width: 12,
                height: 16,
                offset: 0,
            },
            style_blocks: mask,
            html: html.to_vec(),
            resources: [("base".into(), Resource::Sheet(sheet.into()))].into(),
        };
        let full = paint(&req).unwrap();
        assert_eq!(full.content_height, 32);
        for offset in [0, 3, 5, 7, 9, 10] {
            req.window.offset = offset;
            req.window.height = 6;
            let band = paint(&req).unwrap();
            let start = offset as usize * 12 * 4;
            assert_eq!(band.rgba, full.rgba[start..start + 6 * 12 * 4]);
            assert_eq!(band.content_height, 32);
            for (i, pixel) in band.rgba.chunks_exact(4).enumerate() {
                let x = i % 12;
                let y = i / 12 + offset as usize;
                // The tail still starts at row four, underneath the shifted
                // link. Outside the header width it remains exposed.
                let (color, hit) = if x < width && (top..top + 4).contains(&y) {
                    ([0, 0, 255, 255], Some("first"))
                } else if y >= 4 {
                    ([255, 0, 0, 255], Some("second"))
                } else {
                    ([255; 4], None)
                };
                assert_eq!(pixel, color, "mask {mask}, x={x} y={y}");
                assert_eq!(band.hit_test(x as u16, (i / 12) as u16), hit);
                assert_eq!(full.hit_test(x as u16, y as u16), hit);
            }
        }
    }
}

#[test]
fn sticky_hits_keep_the_existing_region_ceiling() {
    // Exactly one linked surface per header. At zero scroll, flow keeps
    // every box on its own row, even at the document boundary.
    for count in [1023, 1024, 1025, 1] {
        let page = PageRequest {
            window: Window {
                width: 4,
                height: 1025,
                offset: 0,
            },
            style_blocks: 0,
            html: format!(
                "<style>body{{margin:0}}a{{position:sticky;top:0;display:block;\
                height:1px;background:red}}</style>{}",
                "<a href=x></a>".repeat(count)
            )
            .into_bytes(),
            resources: Default::default(),
        };
        let reply = paint(&page);
        if count == 1025 {
            assert!(matches!(reply, Err(Error::Rejected(Failure::Layout))));
        } else {
            let frame = reply.unwrap();
            assert_eq!(frame.hit_test(0, count as u16 - 1), Some("x"));
            assert_eq!(frame.hit_test(0, count as u16), None);
        }
    }
}
