//! A linked sheet fixes the geometry while two inline sources vary independently.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

#[test]
fn folder_selection_controls_paint_and_hit_edges_across_wrapped_lines() {
    let id = Operation::new(1, 1, 8).unwrap();
    let html = b"<link rel=stylesheet href=base>\
        <style>section:nth-child(even) > a:only-child{overflow-wrap:anywhere;color:hsl(180 100% 50%)}</style>\
        <main><div hidden></div><!--gap--><section style='text-align:end'>\
        <a href=folder>123456</a></section></main>";
    // The bundled digits advance 10 px each. Matching ink and background
    // make the entire link rectangle observable without glyph tolerances.
    let css = "body{margin:0;line-height:24px;font-size:20px}\
        section{width:60px;box-sizing:border-box;padding:0 10px}\
        a{color:red;background:currentcolor}";
    let window = Window {
        width: 80,
        height: 60,
        offset: 0,
    };
    for mask in 0..4 {
        let request = PageRequest {
            window,
            style_blocks: mask,
            html: html.to_vec(),
            resources: [("base".into(), Resource::Sheet(css.into()))].into(),
        };
        let mut input = Vec::new();
        request.write(&mut input, id).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(Mode::Page, id, &input[..], &mut native).unwrap();
        let guest = isolator::serve(8, id.ids(), &input).unwrap();
        assert!(guest == native, "mask {mask}");
        let frame = PageFrame::read(&guest[..], id, window).unwrap();
        let wrapped = mask & 1 == 0;
        assert_eq!(frame.content_height, if wrapped { 48 } else { 24 });
        for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
            let (x, y) = ((i % 80) as u16, (i / 80) as u16);
            let interval = match (wrapped, y) {
                (false, 0..24) => 10..70,
                (true, 0..24) => 10..50,
                (true, 24..48) if mask == 0 => 30..50,
                (true, 24..48) => 10..30,
                _ => 0..0,
            };
            let active = interval.contains(&x);
            let ink = if wrapped {
                [0, 255, 255, 255]
            } else {
                [255, 0, 0, 255]
            };
            assert_eq!(
                pixel,
                if active { ink } else { [255; 4] },
                "mask {mask} at {x},{y}"
            );
            assert_eq!(
                frame.hit_test(x, y),
                active.then_some("folder"),
                "mask {mask} at {x},{y}"
            );
        }
    }
}

const LIST: &str = "<link rel=stylesheet href=base>\
    <style>:where(main) > :is(.entry, .note):not(.archived){\
        font:20px/24px serif;padding-inline:8px 16px;padding-block:2px 4px}</style>\
    <main><div class=entry style='padding-inline-start:18px'><a href=current>123456</a></div>\
    <div class='note archived'><a href=older>78</a></div></main>";
const BASE: &str = "body{margin:0;font-size:16px;line-height:20px}\
    div{width:64px;box-sizing:border-box;padding:0 4px;overflow-wrap:anywhere}\
    a{color:blue;background:currentcolor}.entry a{color:red}";

fn reading_list(mask: u8, offset: u32) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width: 80,
        height: 80,
        offset,
    };
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: LIST.as_bytes().to_vec(),
        resources: [("base".into(), Resource::Sheet(BASE.into()))].into(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn reading_list_excludes_archived_items_and_keeps_each_link_after_scroll() {
    // Six digits use 10 px each with the element rule and 8 px otherwise.
    // The inline attribute replaces only the first physical inset.
    // Each tuple gives x, top, line height, two widths and the next row's y.
    let controls = [
        (18, 2, 24, 30, 30, 54),
        (18, 0, 20, 40, 8, 40),
        (8, 2, 24, 40, 20, 54),
        (4, 0, 20, 48, 0, 20),
    ];
    for (mask, (left, top, height, first, last, next)) in controls.into_iter().enumerate() {
        for offset in [0_u16, 13] {
            let frame = reading_list(mask as u8, u32::from(offset));
            assert_eq!(frame.content_height, u32::from(next + 20));
            for (i, pixel) in frame.rgba.chunks_exact(4).enumerate() {
                let (x, y) = ((i % 80) as u16, (i / 80) as u16 + offset);
                let width = if (top..top + height).contains(&y) {
                    first
                } else if (top + height..top + 2 * height).contains(&y) {
                    last
                } else {
                    0
                };
                let (ink, link) = if (left..left + width).contains(&x) {
                    ([255, 0, 0, 255], Some("current"))
                } else if (next..next + 20).contains(&y) && (4..20).contains(&x) {
                    ([0, 0, 255, 255], Some("older"))
                } else {
                    ([255; 4], None)
                };
                assert_eq!(pixel, ink, "mask {mask} at {x},{y}, offset {offset}");
                assert_eq!(
                    frame.hit_test(x, y - offset),
                    link,
                    "mask {mask} at {x},{y}"
                );
            }
        }
    }
}
