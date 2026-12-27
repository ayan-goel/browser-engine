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

const LIME: [u8; 4] = [0, 255, 0, 255];

#[test]
fn style_masks_switch_tracks_under_pixels_and_links() {
    let html = "<style>main{grid-template-columns:20px 1fr}</style>\
        <main style='column-gap:10px'><a id=one href=one></a><a id=two href=two></a></main>";
    let sheet = "main{display:grid;width:100px;grid-template-columns:1fr 1fr}a{height:20px}";
    for (mask, one, left) in [(0, 20, 30), (1, 45, 55), (2, 20, 20), (3, 50, 50)] {
        let boxes = [
            ("one", RED, [0, 0, one, 20]),
            ("two", BLUE, [left, 0, 100 - left, 20]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_move_and_overlap_placed_links_in_source_order() {
    let html = "<style>#two{grid-row:1}</style><main><a id=one href=one></a>\
        <a id=two href=two style='grid-column:2'></a><a id=three href=three></a></main>";
    let sheet = "main{display:grid;grid-template-columns:repeat(3,30px);grid-auto-rows:20px}\
        #one{grid-column:1/3;grid-row:1}#two{grid-column:1}";
    for mask in 0..4 {
        let column = if mask & 2 == 0 { 30 } else { 0 };
        // Without a locked row the second link moves below the first.
        let (row, three) = if mask & 1 == 0 {
            (0, [60, 0])
        } else {
            (20, [column + 30, 20])
        };
        let boxes = [
            ("one", RED, [0, 0, 60, 20]),
            ("two", BLUE, [column, row, 30, 20]),
            ("three", LIME, [three[0], three[1], 30, 20]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_collapse_empty_tracks_and_align_the_rest() {
    let html = "<style>main{grid-template-columns:repeat(auto-fit,20px)}</style>\
        <main style='justify-content:center;align-items:end'><a id=one href=one></a>\
        <a id=two href=two></a></main>";
    let sheet = "main{display:grid;width:100px;height:60px;\
        grid-template-columns:repeat(auto-fill,20px)}a{height:20px}#two{height:30px}";
    for (mask, left, tops) in [
        (0, 30, [40, 30]),
        (1, 0, [40, 30]),
        (2, 0, [0, 0]),
        (3, 0, [0, 0]),
    ] {
        let boxes = [
            ("one", RED, [left, tops[0], 20, 20]),
            ("two", BLUE, [left + 20, tops[1], 20, 30]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn style_masks_resolve_heights_against_final_rows() {
    let html = "<style>main{grid-template-rows:20px minmax(0,1fr)}</style><main>\
        <a id=one href=one></a><div><a id=two href=two style='display:block;height:50%'></a></div></main>";
    let sheet = "main{display:grid;height:80px;grid-template-rows:20px 20px}#two{height:100%;display:block}";
    for (mask, height) in [(0, 30), (1, 10), (2, 60), (3, 20)] {
        let boxes = [
            ("one", RED, [0, 0, 120, 20]),
            ("two", BLUE, [0, 20, 120, height]),
        ];
        check(html, sheet, mask, &boxes);
    }
}

#[test]
fn hostile_repetition_finishes_inside_the_guest() {
    let html = format!(
        "{}<a id=one href=one style='display:block;height:20px'></a>",
        "<main style='display:grid;grid-template:none;grid-template-rows:repeat(1000,0);\
         grid-template-columns:repeat(1000,0)'><i style='grid-row:span 999;\
         grid-column:span 999'></i><i style='grid-row:-1000'></i></main>"
            .repeat(70)
    );
    check(&html, "", 0, &[("one", RED, [0, 0, 120, 20])]);
}

#[test]
fn explicit_overlap_follows_order_modified_paint() {
    let html = "<style>#one{order:3}</style><main><a href=one id=one></a>\
        <a href=two id=two style='order:5'></a></main>";
    let sheet = "main{display:grid;grid-template-columns:40px;grid-template-rows:20px}\
        a{grid-column:1;grid-row:1}";
    for mask in 0..4 {
        let mut boxes = [("one", RED, [0, 0, 40, 20]), ("two", BLUE, [0, 0, 40, 20])];
        if mask == 2 {
            boxes.reverse();
        }
        check(html, sheet, mask, &boxes);
    }
}
