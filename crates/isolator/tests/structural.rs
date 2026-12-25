#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn frame(html: &[u8], sheet: &str, mask: u8) -> PageFrame {
    let window = Window {
        width: 32,
        height: 16,
        offset: 0,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut request = PageRequest {
        window,
        style_blocks: mask,
        html: html.to_vec(),
        resources: Default::default(),
    };
    request
        .resources
        .insert("base".into(), Resource::Sheet(sheet.into()));
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "reply mismatch for mask {mask}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

#[test]
fn link_stripes_follow_dom_order_under_each_style_mask() {
    let html = b"<link rel=stylesheet href=base><style>nav > a:nth-child(-2n+3){background:red}\
        a,a:nth-child(2 of a){width:1px}</style>\
        <nav><a href=one></a><!--gap--><a href=two style='width:24px'></a>\
        <a href=three></a></nav>";
    let css = "body{margin:0}nav,a{display:block}a{width:12px;height:4px;background:blue}\
        a:first-child{width:16px}a:last-child{width:20px}";
    for (mask, stripe, middle) in [(0, RED, 24), (1, BLUE, 24), (2, RED, 12), (3, BLUE, 12)] {
        let page = frame(html, css, mask);
        for y in 0..16 {
            let (width, color, link) = match y {
                0..4 => (16, stripe, "one"),
                4..8 => (middle, BLUE, "two"),
                8..12 => (20, stripe, "three"),
                _ => (0, BLUE, ""),
            };
            for x in 0..32 {
                let offset = 4 * usize::from(y * 32 + x);
                let expected = if x < width { color } else { [255; 4] };
                assert_eq!(page.rgba[offset..offset + 4], expected, "{mask} {x} {y}");
                assert_eq!(page.hit_test(x, y), (x < width).then_some(link));
            }
        }
    }
}

#[test]
fn table_stripes_restart_in_each_group() {
    let html = b"<link rel=stylesheet href=base><table><tbody><tr><td></td></tr>\
        <!--line--><tr><td></td></tr></tbody><tbody><tr><td></td></tr></tbody></table>";
    let css = "body{margin:0}table{display:table;border-spacing:0}td{padding:0}tbody{display:table-row-group}\
        tr{display:table-row}td{display:table-cell;width:16px;height:4px}\
        tr:nth-child(odd) > td:only-child{background:red}tr:nth-child(even){background:blue}";
    let page = frame(html, css, 3);
    for y in 0..16 {
        for x in 0..32 {
            let expected = match (x, y) {
                (0..16, 4..8) => BLUE,
                (0..16, 0..12) => RED,
                _ => [255; 4],
            };
            let offset = 4 * usize::from(y * 32 + x);
            assert_eq!(page.rgba[offset..offset + 4], expected, "{x} {y}");
            assert_eq!(page.hit_test(x, y), None);
        }
    }
}
