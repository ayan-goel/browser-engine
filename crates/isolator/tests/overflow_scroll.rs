//! Compare the v4 reply bytes, then check every pixel and hit independently.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn paint(page: &PageRequest) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut request = Vec::new();
    page.write(&mut request, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &request).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, request.as_slice(), &mut native).unwrap();
    assert!(guest == native, "window {:?}", page.window);
    PageFrame::read(&guest[..], id, page.window).unwrap()
}

#[test]
fn style_masks_select_both_inner_and_outer_clips_before_band_selection() {
    let sheet = "body{margin:0}header{height:2px}main{width:4px;height:3px}\
        div{margin-left:1px;width:5px;height:5px}a{display:block;width:8px;height:8px;background:red}";
    let html = b"<link rel=stylesheet href=base><style>main{overflow:hidden}</style>\
        <header></header><main><div style='overflow:clip'><a href=more></a></div></main>";
    for mask in 0..4 {
        // The block sheet restricts x to [0,4), the attribute to [1,6).
        // Without either, the link reaches x=9 and row 10 exclusively.
        let (right, bottom) = match mask {
            0 | 2 => (4, 5),
            1 => (6, 7),
            _ => (9, 10),
        };
        for offset in [0, 3, 5, 7] {
            let page = PageRequest {
                window: Window {
                    width: 10,
                    height: 5,
                    offset,
                },
                html: html.to_vec(),
                style_blocks: mask,
                resources: [("base".into(), Resource::Sheet(sheet.into()))].into(),
            };
            let frame = paint(&page);
            assert_eq!(frame.content_height, bottom, "mask {mask}");
            for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
                let (x, y) = (i % 10, i / 10);
                let row = y as u32 + offset;
                let inside = (1..right).contains(&x) && (2..bottom).contains(&row);
                let color = if inside { [255, 0, 0, 255] } else { [255; 4] };
                assert_eq!(pixel, color, "mask {mask} x={x} y={row}");
                assert_eq!(frame.hit_test(x as u16, y as u16), inside.then_some("more"));
            }
        }
    }
}

#[test]
fn linked_auto_and_scroll_exclude_clipped_links_from_focus_and_hits() {
    for mode in ["auto", "scroll"] {
        let sheet = format!(
            "body{{margin:0}}div{{height:2px;overflow:{mode}}}a{{display:block;height:2px;background:blue}}"
        );
        let page = PageRequest {
            window: Window {
                width: 4,
                height: 4,
                offset: 0,
            },
            html:
                b"<link rel=stylesheet href=base><div><a href=first></a><a href=second></a></div>"
                    .to_vec(),
            style_blocks: 3,
            resources: [("base".into(), Resource::Sheet(sheet))].into(),
        };
        let frame = paint(&page);
        assert_eq!(frame.content_height, 2);
        for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
            let inside = i < 8;
            assert_eq!(pixel, if inside { [0, 0, 255, 255] } else { [255; 4] });
            assert_eq!(
                frame.hit_test((i % 4) as u16, (i / 4) as u16),
                inside.then_some("first")
            );
        }
    }
}
