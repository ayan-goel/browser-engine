#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

const WIDTH: u16 = 120;
const HEIGHT: u16 = 100;
type Box = (&'static str, [u8; 4], [u16; 4]);

// Compare complete guest and native replies, then derive each pixel and
// destination from literal rectangles. Later boxes cover earlier ones.
fn check(html: &str, sheet: &str, mask: u8, boxes: &[Box]) {
    let base = "body{margin:0;font-size:20px;line-height:20px}\
                #one{background:red}#two{background:blue}#three{background:lime}";
    let request = PageRequest {
        window: Window {
            width: WIDTH,
            height: HEIGHT,
            offset: 0,
        },
        html: format!("<link rel=stylesheet href=base>{html}").into_bytes(),
        style_blocks: mask,
        resources: [("base".into(), Resource::Sheet(format!("{base}{sheet}")))].into(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}");
    let frame = PageFrame::read(&guest[..], id, request.window).unwrap();
    for (x, y) in (0..WIDTH).flat_map(|x| (0..HEIGHT).map(move |y| (x, y))) {
        let hit = boxes
            .iter()
            .rfind(|(_, _, [l, t, w, h])| (*l..l + w).contains(&x) && (*t..t + h).contains(&y));
        let (link, color) = hit.map_or((None, [255; 4]), |b| (Some(b.0), b.1));
        let at = 4 * (usize::from(y) * usize::from(WIDTH) + usize::from(x));
        assert_eq!(&frame.rgba[at..at + 4], &color, "mask {mask}, ({x},{y})");
        assert_eq!(frame.hit_test(x, y), link, "mask {mask}, ({x},{y})");
    }
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

#[test]
fn style_masks_move_aligned_pixels_and_links_together() {
    let html = "<style>main{justify-content:center;gap:10px}</style>\
        <main><a id=one href=one></a><a id=two href=two style='align-self:end'></a></main>";
    let sheet = "main{display:flex;width:100px;height:60px}a{width:20px;height:20px}";
    for mask in 0..4 {
        let (one, two) = if mask & 1 == 0 { (25, 55) } else { (0, 20) };
        let y = if mask & 2 == 0 { 40 } else { 0 };
        let boxes = [
            ("one", RED, [one, 0, 20, 20]),
            ("two", BLUE, [two, y, 20, 20]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_resize_flexible_links() {
    let html = "<style>#one{flex:3}</style>\
        <main><a id=one href=one></a><a id=two href=two style='flex-grow:1'></a></main>";
    let sheet = "main{display:flex;width:100px;height:20px}a{width:20px}";
    for (mask, one, two) in [(0, 60, 40), (1, 20, 80), (2, 80, 20), (3, 20, 20)] {
        let boxes = [
            ("one", RED, [0, 0, one, 20]),
            ("two", BLUE, [one, 0, two, 20]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_reverse_a_column_without_reordering_links() {
    let html = "<style>main{flex-direction:column-reverse}</style><main>\
        <a id=one href=one></a><a id=two href=two style='margin-bottom:-10px'></a></main>";
    let sheet = "main{display:flex;flex-direction:column;width:40px}a{height:20px}";
    // The second source link stays on top wherever the two boxes overlap.
    for (mask, one, two) in [(0, 10, 0), (1, 0, 20), (2, 20, 0), (3, 0, 20)] {
        let boxes = [
            ("one", RED, [0, one, 40, 20]),
            ("two", BLUE, [0, two, 40, 20]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_wrap_three_links_and_reverse_the_lines() {
    let html = "<style>main{flex-wrap:wrap;gap:10px}</style><main><a id=one href=one></a>\
        <a id=two href=two></a><a id=three href=three></a></main>";
    let sheet = "main{display:flex;width:100px}a{flex:0 0 40px;height:20px}";
    const LIME: [u8; 4] = [0, 255, 0, 255];
    for mask in 0..4 {
        // Without the element styles the third link overflows to 120 px.
        let (two, three) = if mask & 1 == 0 {
            (50, (0, 30))
        } else {
            (40, (80, 0))
        };
        let boxes = [
            ("one", RED, [0, 0, 40, 20]),
            ("two", BLUE, [two, 0, 40, 20]),
            ("three", LIME, [three.0, three.1, 40, 20]),
        ];
        check(html, sheet, mask, &boxes);
        let attribute = html.replace("<main>", "<main style='flex-flow:wrap-reverse'>");
        let (one, two, three) = match mask {
            0 => ([0, 30], [50, 30], [0, 0]),
            1 => ([0, 20], [40, 20], [0, 0]),
            2 => ([0, 0], [50, 0], [0, 30]),
            _ => ([0, 0], [40, 0], [80, 0]),
        };
        let boxes = [
            ("one", RED, [one[0], one[1], 40, 20]),
            ("two", BLUE, [two[0], two[1], 40, 20]),
            ("three", LIME, [three[0], three[1], 40, 20]),
        ];
        check(&attribute, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_release_limits_on_flexible_links() {
    let html = "<style>#one{max-width:20px}</style>\
        <main><a id=one href=one></a><a id=two href=two style='min-width:90px'></a></main>";
    let sheet = "main{display:flex;width:100px;height:20px}a{flex:1}";
    // The minimum leaves 10 px, below the other link's maximum.
    for (mask, one, two) in [(0, 10, 90), (1, 10, 90), (2, 20, 80), (3, 50, 50)] {
        let boxes = [
            ("one", RED, [0, 0, one, 20]),
            ("two", BLUE, [one, 0, two, 20]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_give_children_the_final_height_of_a_column_item() {
    let html = "<style>div{min-height:0}</style><main><a id=one href=one></a>\
        <div style='flex:1'><a id=two href=two></a></div></main>";
    let sheet = "main{display:flex;flex-direction:column;height:100px}\
        #one{height:20px}#two{display:block;height:50%}div{flex:0 0 40px}";
    // An automatic minimum only delays the final height by one more pass.
    for (mask, height) in [(0, 40), (1, 40), (2, 20), (3, 20)] {
        let boxes = [
            ("one", RED, [0, 0, 120, 20]),
            ("two", BLUE, [0, 20, 120, height]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn order_moves_hit_targets_under_each_style_policy() {
    let html = "<style>#one{order:2}</style><main><a href=one id=one></a>\
        <a href=two id=two style='order:-1'></a><a href=three id=three></a></main>";
    let sheet = "main{display:flex;width:60px}a{width:20px;height:20px}";
    let lime = [0, 255, 0, 255];
    for (mask, x) in [
        (0, [40, 0, 20]),
        (1, [20, 0, 40]),
        (2, [40, 0, 20]),
        (3, [0, 20, 40]),
    ] {
        let boxes = [
            ("one", RED, [x[0], 0, 20, 20]),
            ("two", BLUE, [x[1], 0, 20, 20]),
            ("three", lime, [x[2], 0, 20, 20]),
        ];
        check(html, sheet, mask, &boxes);
    }
}
