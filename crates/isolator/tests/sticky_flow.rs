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

#[test]
fn relative_box_hits_follow_clipped_pixels_across_bands() {
    let css = "body{margin:0}a{display:block;height:10px;background:red}\
        #moving{position:relative;left:2px;top:6px;width:12px;background:blue}";
    let html = b"<link rel=stylesheet href=s><style>#moving{left:4px}</style>\
        <a href=first id=moving style='top:8px'></a><a href=second></a>";
    for mask in 0..4 {
        let left = if mask & 1 == 0 { 4 } else { 2 };
        let top = if mask & 2 == 0 { 8 } else { 6 };
        for offset in [0, 6, 10] {
            let request = PageRequest {
                window: Window {
                    width: 20,
                    height: 10,
                    offset,
                },
                style_blocks: mask,
                html: html.to_vec(),
                resources: [("s".into(), Resource::Sheet(css.into()))].into(),
            };
            let frame = paint(&request).unwrap();
            assert_eq!(frame.content_height, 20);
            for (i, px) in frame.rgba.chunks_exact(4).enumerate() {
                let (x, y) = (i % 20, i / 20 + offset as usize);
                let (color, hit) = if (left..left + 12).contains(&x) && (top..top + 10).contains(&y)
                {
                    ([0, 0, 255, 255], Some("first"))
                } else if y >= 10 {
                    ([255, 0, 0, 255], Some("second"))
                } else {
                    ([255; 4], None)
                };
                assert_eq!(px, color);
                assert_eq!(frame.hit_test(x as u16, (i / 20) as u16), hit);
            }
        }
    }
}
