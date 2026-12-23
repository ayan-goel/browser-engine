//! One retained link, with its action positioned by three CSS sources.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

#[test]
fn toolbar_link_aligns_inside_the_selected_sizing_box() {
    let window = Window {
        width: 120,
        height: 56,
        offset: 0,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let html = b"<link rel=stylesheet href=base><style>nav[aria-current=page]{box-sizing:border-box;text-align:center}</style>\
        <nav aria-current=page style='text-align:end'><a href=next></a></nav>";
    let css = "body{margin:0;line-height:20px}nav{width:80px;padding:0 8px 0 4px;border:2px solid black;background:blue}\
        a[href]{display:inline-block;width:12px;height:12px;background:red}";
    // The 6 px left inset never changes. The inner width is 64 px
    // with the style element enabled and 80 px with it blocked.
    for (mask, start, right) in [(0, 58, 80), (1, 74, 96), (2, 32, 80), (3, 6, 96)] {
        let mut request = PageRequest {
            window,
            style_blocks: mask,
            html: html.to_vec(),
            resources: Default::default(),
        };
        request
            .resources
            .insert("base".into(), Resource::Sheet(css.into()));
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
        let mut native = Vec::new();
        protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
        assert!(guest == native, "guest mismatch for mask {mask}");
        let frame = PageFrame::read(&guest[..], id, window).unwrap();
        let mut ink = 0;
        for y in 0..window.height {
            for x in 0..window.width {
                let at = 4 * (usize::from(y) * usize::from(window.width) + usize::from(x));
                let pixel = &frame.rgba[at..at + 4];
                let red = pixel == [255, 0, 0, 255];
                assert_eq!(
                    frame.hit_test(x, y),
                    red.then_some("next"),
                    "mask {mask} at {x}, {y}"
                );
                if red {
                    assert!((start..start + 12).contains(&x));
                    ink += 1;
                }
                if y == 6 && x >= right - 2 {
                    let expected = if x < right { [0, 0, 0, 255] } else { [255; 4] };
                    assert_eq!(pixel, expected, "mask {mask} at {x}");
                }
            }
        }
        assert_eq!(ink, 144, "mask {mask}");
    }
}
