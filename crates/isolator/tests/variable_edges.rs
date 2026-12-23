//! Opaque image-free boxes provide independent pixel and hit boundaries.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn frame(html: &str, sheet: &str, width: u16, mask: u8) -> PageFrame {
    let window = Window {
        width,
        height: 16,
        offset: 0,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: format!("<link href=base rel=stylesheet>{html}").into_bytes(),
        resources: [("base".into(), Resource::Sheet(sheet.into()))].into(),
    };
    let mut input = Vec::new();
    request.write(&mut input, id).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &input[..], &mut native).unwrap();
    let guest = isolator::serve(8, id.ids(), &input).unwrap();
    assert!(guest == native, "mask {mask}, width {width}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn themed_link_tracks_both_sources_and_the_percentage_basis() {
    let sheet = "body{margin:0;--rule:1px;--gap:3px;--span:10px;--inset:10%}\
        a{display:block;margin-inline-start:var(--start,2px);width:var(--span);height:6px;\
        padding-inline:calc(var(--inset) - 8px) var(--gap);border:solid black;\
        border-width:var(--rule);background:red}";
    let html = "<style>body{--rule:2px;--gap:5px;--span:18px}</style>\
        <a href=details style='--gap:7px;--start:4px'></a>";
    // At 80 px the left padding vanishes. At 160 px its eight pixels
    // extend the right edge, leaving the start margin unchanged.
    for (mask, left, rule, base_right) in
        [(0, 4, 2, 33), (1, 4, 1, 23), (2, 2, 2, 29), (3, 2, 1, 17)]
    {
        for (width, extra) in [(80, 0), (160, 8)] {
            let page = frame(html, sheet, width, mask);
            let right = base_right + extra;
            let bottom = 6 + 2 * rule;
            assert_eq!(page.content_height, u32::from(bottom));
            for y in 0..16 {
                for x in 0..width {
                    let linked = (left..right).contains(&x) && y < bottom;
                    let inner = (left + rule..right - rule).contains(&x)
                        && (rule..bottom - rule).contains(&y);
                    let expected = if inner {
                        [255, 0, 0, 255]
                    } else if linked {
                        [0, 0, 0, 255]
                    } else {
                        [255; 4]
                    };
                    let i = 4 * usize::from(y * width + x);
                    assert_eq!(
                        &page.rgba[i..i + 4],
                        expected,
                        "mask {mask}, {width}, {x},{y}"
                    );
                    assert_eq!(page.hit_test(x, y), linked.then_some("details"));
                }
            }
        }
    }
}

#[test]
fn cycles_and_empty_values_reset_only_the_winning_sides() {
    let sheet = "body{margin:0;--x:var(--y);--y:var(--x)}\
        a{display:block;width:12px;height:4px;padding:3px 6px;background:blue}";
    let html = "<a href=read style='--blank:;padding-inline:var(--x,2px) var(--blank,5px);\
        padding-top:var(--x,1px)'></a>";
    let expected = "<a href=read style='padding:1px 2px 3px 2px'></a>";
    // Empty is present, so the second slot disappears instead of taking
    // its fallback. The remaining single value supplies both sides.
    assert!(frame(html, sheet, 40, 0) == frame(expected, sheet, 40, 0));
    let wrong = "<a href=read style='--bad:red;padding-inline:2px var(--bad,5px)'></a>";
    let reset = "<a href=read style='padding-left:0;padding-right:0'></a>";
    assert!(frame(wrong, sheet, 40, 0) == frame(reset, sheet, 40, 0));
}
