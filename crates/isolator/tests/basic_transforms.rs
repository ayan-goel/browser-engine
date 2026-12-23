//! The protocol comparison and pixel oracle catch different regressions.
#![cfg(feature = "embedded")]
use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn frame(page: &PageRequest) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut packet = Vec::new();
    page.write(&mut packet, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &packet).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &packet[..], &mut native).unwrap();
    assert!(
        native == guest,
        "mask {} offset {}",
        page.style_blocks,
        page.window.offset
    );
    PageFrame::read(&guest[..], id, page.window).unwrap()
}

#[test]
fn independent_ramps_and_hits_follow_each_permitted_source() {
    let sheet = "body{margin:0}a{display:block;width:4px;height:4px;\
        background:linear-gradient(to right,black,white);transform:translate(2px,1px)}";
    let html = b"<link rel=stylesheet href=base><style>\
        a{transform:translate(4px,4px) scale(2)}</style>\
        <a href=next style='transform:translate(5px,4px) scale(.5,2)'></a>";
    let mut checked = 0;
    for mask in 0..4 {
        // Sample the uncut ramp at column centers in the translated border box.
        let (left, top, height, ramp): (usize, usize, usize, &[u8]) = match mask {
            0 | 1 => (6, 2, 8, &[64, 191]),
            2 => (2, 2, 8, &[16, 48, 80, 112, 143, 175, 207, 239]),
            _ => (2, 1, 4, &[32, 96, 159, 223]),
        };
        for offset in [0, 3, 8] {
            let page = PageRequest {
                window: Window {
                    width: 12,
                    height: 6,
                    offset,
                },
                html: html.to_vec(),
                style_blocks: mask,
                resources: [("base".into(), Resource::Sheet(sheet.into()))].into(),
            };
            let output = frame(&page);
            assert_eq!(output.content_height as usize, top + height);
            for (i, pixel) in output.rgba.chunks_exact(4).enumerate() {
                let (x, y) = (i % 12, i / 12 + offset as usize);
                let link =
                    (left..left + ramp.len()).contains(&x) && (top..top + height).contains(&y);
                let gray = if link { ramp[x - left] } else { 255 };
                assert_eq!(pixel, [gray, gray, gray, 255], "mask {mask} x={x} y={y}");
                assert_eq!(
                    output.hit_test(x as u16, (i / 12) as u16),
                    link.then_some("next")
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 864);
}

#[test]
fn stretched_type_keeps_links_inside_the_viewport() {
    for mask in 0..4 {
        let page = PageRequest {
            window: Window { width: 80, height: 32, offset: 0 },
            html: b"<link rel=stylesheet href=base><div style='transform:translateX(20px) scaleX(2)'><a href=x>Hi</a></div>".to_vec(),
            style_blocks: mask,
            resources: [("base".into(), Resource::Sheet("body{margin:0;font:16px/1 monospace}div{width:40px}".into()))].into(),
        };
        let output = frame(&page);
        // Two bundled mono advances span just over 19 CSS px before scaling.
        assert_eq!(output.hit_test(18, 5), Some("x"));
        assert_eq!(output.hit_test(37, 5), (mask < 2).then_some("x"));
        assert_eq!(output.hit_test(39, 5), None);
        assert_eq!(output.hit_test(2, 16), None);
    }
}
