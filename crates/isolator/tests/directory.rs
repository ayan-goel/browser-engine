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
