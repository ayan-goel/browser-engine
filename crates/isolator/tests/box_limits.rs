//! A centered column with a fluid link gives exact pixel and hit edges.
#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn render(html: &str, sheet: &str, width: u16, mask: u8) -> Result<PageFrame, Error> {
    let window = Window {
        width,
        height: 64,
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
    PageFrame::read(&guest[..], id, window)
}

const SHEET: &str = "body{margin:0}main{max-width:80px;margin:0 auto}\
    a{display:block;width:200px;max-width:100%;min-height:12px;background:red}";

#[test]
fn column_and_link_follow_each_style_source() {
    let html = "<style>main{max-width:60px}</style>\
        <main><a href=story style='min-height:20px;max-width:50%'></a></main>";
    for mask in 0..4 {
        let column = if mask & 1 == 0 { 60 } else { 80 };
        for width in [40_u16, 100, 160] {
            let page = render(html, SHEET, width, mask).unwrap();
            let used = column.min(width);
            let left = (width - used) / 2;
            let (span, bottom) = if mask & 2 == 0 {
                (used / 2, 20)
            } else {
                (used, 12)
            };
            assert_eq!(page.content_height, u32::from(bottom));
            for y in 0..64 {
                for x in 0..width {
                    let linked = (left..left + span).contains(&x) && y < bottom;
                    let expected = if linked { [255, 0, 0, 255] } else { [255; 4] };
                    let i = 4 * usize::from(y * width + x);
                    assert_eq!(
                        &page.rgba[i..i + 4],
                        expected,
                        "mask {mask}, width {width}, ({x},{y})"
                    );
                    assert_eq!(page.hit_test(x, y), linked.then_some("story"));
                }
            }
        }
    }
}

#[test]
fn limited_contexts_match_explicit_geometry() {
    let sheet = "body{margin:0}a{background:blue}";
    for (limited, explicit) in [
        (
            "<main style='display:flex'><a href=x style='width:90px;max-width:30px;min-height:9px'></a></main>",
            "<main style='display:flex'><a href=x style='width:30px;height:9px'></a></main>",
        ),
        (
            "<main style='display:grid;min-height:30px'><a href=x style='max-width:40px'></a></main>",
            "<main style='display:grid;height:30px'><a href=x style='width:40px'></a></main>",
        ),
        (
            "<a href=x style='float:left;min-width:25px;min-height:8px'></a>",
            "<a href=x style='float:left;width:25px;height:8px'></a>",
        ),
        (
            "<main style='overflow:hidden;max-height:10px'><a href=x style='display:block;height:40px'></a></main>",
            "<main style='overflow:hidden;height:10px'><a href=x style='display:block;height:40px'></a></main>",
        ),
    ] {
        let page = render(limited, sheet, 80, 0).unwrap();
        assert!(page == render(explicit, sheet, 80, 0).unwrap(), "{limited}");
        assert_eq!(page.hit_test(0, 0), Some("x"));
    }
}

#[test]
fn nested_limits_reach_the_depth_refusal_and_recover() {
    let page = |n| {
        let html = format!("{}<a href=end></a>", "<div>".repeat(n));
        let sheet = "body{margin:0}div{max-width:100%;min-height:1px}\
            a{display:block;height:8px;max-width:9px;background:red}";
        render(&html, sheet, 40, 0)
    };
    let before = page(1).unwrap();
    assert_eq!(before.hit_test(8, 7), Some("end"));
    assert_eq!(before.hit_test(9, 7), None);
    assert!(page(252).unwrap() == before);
    assert!(matches!(page(254), Err(Error::Rejected(Failure::Document))));
    assert!(page(1).unwrap() == before);
}

#[test]
fn responsive_limits_follow_allowed_styles_and_center_the_clickable_column() {
    let html = "<style>main{max-width:min(100% - 16px,96px)}</style>\
        <main><a href=story style='max-inline-size:clamp(20px,50%,42px)'></a></main>";
    for mask in 0..4 {
        for width in [40_u16, 88, 160] {
            let page = render(html, SHEET, width, mask).unwrap();
            let column = if mask & 1 == 0 {
                (width - 16).min(96)
            } else {
                width.min(80)
            };
            let span = if mask & 2 == 0 {
                (column / 2).clamp(20, 42)
            } else {
                column
            };
            let left = (width - column) / 2;
            for x in 0..width {
                let inside = (left..left + span).contains(&x);
                let expected = if inside { [255, 0, 0, 255] } else { [255; 4] };
                let start = usize::from(x) * 4;
                assert_eq!(
                    &page.rgba[start..start + 4],
                    &expected,
                    "width {width} mask {mask} x {x}"
                );
                assert_eq!(page.hit_test(x, 11), inside.then_some("story"));
                assert_eq!(page.hit_test(x, 12), None);
            }
        }
    }
}
