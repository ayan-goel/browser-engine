#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

const HTML: &[u8] = b"<title>Shelves</title><link rel=stylesheet href=base>\
    <style>a:where([href],.pick):not(:first-child,#missing){background:red}\
    a,a:not(:is(nav a, .skip)){width:1px!important}</style>\
    <nav><a href=top class=pick></a><!--gap--><a href=mid data-key='x,y' style='width:15px'></a>\
    <a href=end class=pick></a></nav>";
const BASE: &str = "body{margin:0}nav,a{display:block}a{width:4px;height:3px;background:blue}\
    nav:is(:first-child) > a:is([data-key='x,y'],:bad){width:8px}\
    a:is(#missing,.pick):not(:last-child){width:10px}a.pick.pick{width:12px}\
    :where(#missing, a.pick){width:2px}";

fn frame(mask: u8) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width: 16,
        height: 10,
        offset: 0,
    };
    let mut request = PageRequest {
        window,
        style_blocks: mask,
        html: HTML.to_vec(),
        resources: Default::default(),
    };
    request
        .resources
        .insert("base".into(), Resource::Sheet(BASE.into()));
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "reply mismatch under mask {mask}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn linked_alternatives_and_embedded_exclusions_respect_each_style_mask() {
    let blue = [0, 0, 255, 255];
    let red = [255, 0, 0, 255];
    for (mask, shade, middle) in [(0, red, 15), (1, blue, 15), (2, red, 8), (3, blue, 8)] {
        let page = frame(mask);
        assert_eq!(page.title, "Shelves");
        for y in 0..10 {
            let (target, width, color) = match y {
                0..3 => ("top", 10, blue),
                3..6 => ("mid", middle, shade),
                6..9 => ("end", 12, shade),
                _ => ("", 0, blue),
            };
            for x in 0..16 {
                let offset = usize::from(y * 16 + x) * 4;
                let expected = if x < width { color } else { [255; 4] };
                assert_eq!(page.rgba[offset..offset + 4], expected, "{mask} {x} {y}");
                assert_eq!(
                    page.hit_test(x, y),
                    (x < width).then_some(target),
                    "{mask} {x} {y}"
                );
            }
        }
    }
}
