//! A linked sheet keeps the physical fallback visible under both style restrictions.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn page(width: u16, mask: u8) -> PageFrame {
    let html = b"<link rel=stylesheet href=base><style>\
        a{margin-inline:10% calc(5% + 2px);padding-block:calc(5% - 6px) 2px;\
        margin-bottom:4px!important;padding-inline:2px 3px}</style>\
        <main><a href=entry style='margin-inline-start:auto;width:50%;margin-block:5% 12px;\
        padding-inline-start:5%;padding-block-end:4px'><div></div></a></main>";
    let base = "body{margin:0}main{display:flow-root;width:50%;margin:0 auto;padding:2px 0}\
        a{display:flow-root;background:red;margin:3px 4px 5px 6px;padding:1px 2px 3px 4px}\
        div{height:6px;background:blue}";
    render(width, mask, html, base)
}

fn render(width: u16, mask: u8, html: &[u8], base: &str) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width,
        height: 40,
        offset: 0,
    };
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: html.to_vec(),
        resources: [("base".into(), Resource::Sheet(base.into()))].into(),
    };
    let mut input = Vec::new();
    request.write(&mut input, id).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &input[..], &mut native).unwrap();
    let guest = isolator::serve(8, id.ids(), &input).unwrap();
    assert!(guest == native, "width {width}, mask {mask}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn link_padding_content_and_margin_follow_both_style_sources() {
    // Bounds are half-open. An allowed attribute fixes the content width
    // and pushes the box against the end margin. The sheet's important
    // physical bottom wins even over the attribute's logical pair.
    for (width, mask, height, x_link, y_link, x_content, y_content) in [
        (200, 0, 23, 85..143, 7..17, 90..140, 7..13),
        (200, 1, 32, 89..146, 7..18, 94..144, 8..14),
        (200, 2, 19, 60..143, 5..13, 62..140, 5..11),
        (200, 3, 22, 56..146, 5..15, 60..144, 6..12),
        (400, 0, 32, 175..288, 12..26, 185..285, 16..22),
        (400, 1, 37, 184..296, 12..23, 194..294, 13..19),
        (400, 2, 23, 120..288, 5..17, 122..285, 9..15),
        (400, 3, 22, 106..296, 5..15, 110..294, 6..12),
    ] {
        let frame = page(width, mask);
        assert_eq!(frame.content_height, height, "width {width}, mask {mask}");
        for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
            let (x, y) = (
                (i % usize::from(width)) as u16,
                (i / usize::from(width)) as u16,
            );
            let linked = x_link.contains(&x) && y_link.contains(&y);
            let color = if x_content.contains(&x) && y_content.contains(&y) {
                [0, 0, 255, 255]
            } else if linked {
                [255, 0, 0, 255]
            } else {
                [255; 4]
            };
            assert_eq!(pixel, color, "width {width}, mask {mask} at {x},{y}");
            assert_eq!(
                frame.hit_test(x, y),
                linked.then_some("entry"),
                "width {width}, mask {mask} at {x},{y}"
            );
        }
    }
}

#[test]
fn logical_dimensions_and_offsets_follow_their_allowed_source() {
    let base = "body{margin:0}main{position:relative;width:80px;height:40px}\
        a{display:block;position:absolute;right:2px;bottom:3px;width:10px;height:8px;background:blue}";
    let html = b"<link rel=stylesheet href=base><style>a{inline-size:50%;max-inline-size:28px;\
        inset-inline:auto 5px}</style><main><a href=card style='block-size:25%;min-block-size:12px;\
        inset-block-end:8px'></a></main>";
    for mask in 0..4 {
        let frame = render(96, mask, html, base);
        let across = if mask & 1 == 0 { 47..75 } else { 68..78 };
        let down = if mask & 2 == 0 { 20..32 } else { 29..37 };
        for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
            let (x, y) = ((i % 96) as u16, (i / 96) as u16);
            let inside = across.contains(&x) && down.contains(&y);
            let expected = if inside { [0, 0, 255, 255] } else { [255; 4] };
            assert_eq!(pixel, expected, "mask {mask} at {x},{y}");
            assert_eq!(frame.hit_test(x, y), inside.then_some("card"));
        }
    }
}
