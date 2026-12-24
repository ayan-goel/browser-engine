#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

const WIDTH: u16 = 120;
const HEIGHT: u16 = 100;
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

// Compare complete guest and native replies before reading any pixel.
fn render(html: &str, sheet: &str, mask: u8, offset: u32) -> PageFrame {
    let base = "body{margin:0;font-size:20px;line-height:20px}";
    let request = PageRequest {
        window: Window {
            width: WIDTH,
            height: HEIGHT,
            offset,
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
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, request.window).unwrap()
}

#[test]
fn style_masks_remove_a_generated_box_and_its_link_area() {
    let html = "<style>a::before{content:'';display:block;height:20px;background:blue}</style>\
        <a href=one style='padding-top:10px'></a>";
    let sheet = "a{display:block;width:40px;background:red}";
    for mask in 0..4 {
        let frame = render(html, sheet, mask, 0);
        let pad = if mask & 2 == 0 { 10 } else { 0 };
        let made = if mask & 1 == 0 { 20 } else { 0 };
        assert_eq!(frame.content_height, u32::from(pad + made));
        for (x, y) in (0..WIDTH).flat_map(|x| (0..HEIGHT).map(move |y| (x, y))) {
            let (color, link) = match (x < 40, y) {
                (true, y) if y < pad => (RED, Some("one")),
                (true, y) if y < pad + made => (BLUE, Some("one")),
                _ => ([255; 4], None),
            };
            let at = 4 * (usize::from(y) * usize::from(WIDTH) + usize::from(x));
            assert_eq!(&frame.rgba[at..at + 4], &color, "mask {mask}, ({x},{y})");
            assert_eq!(frame.hit_test(x, y), link, "mask {mask}, ({x},{y})");
        }
    }
}

#[test]
fn generated_text_matches_the_same_text_in_the_document() {
    let sheet = "p{margin:0}p::before,b{content:'\\201C' attr(id);color:red}\
        p::after,i{content:' end';color:blue;font-style:normal}b{font-weight:400}";
    let made = render("<p id=n>words that wrap here</p>", sheet, 0, 0);
    // An empty element keeps shaping from joining the authored neighbors.
    let written = "<p class=x><b>\u{201c}n</b>words that wrap here<i> end</i></p>";
    let plain = sheet.replace("p::before,", "").replace("p::after,", "");
    let expected = render(written, &plain, 0, 0);
    assert!(made.rgba == expected.rgba);
    assert_eq!(made.content_height, expected.content_height);
    let band = render("<p id=n>words that wrap here</p>", sheet, 0, 7);
    let row = usize::from(WIDTH) * 4;
    assert!(band.rgba[..93 * row] == made.rgba[7 * row..]);
}

#[test]
fn style_masks_change_a_counter_before_its_number_is_written() {
    let html = "<style>p{counter-increment:n 3}</style>\
        <main style='counter-reset:n 40'><p>x</p><p>x</p></main>";
    let sheet = "p{margin:0;counter-increment:n}p::before,b{content:counter(n);font-weight:400}\
        b,i{overflow-wrap:break-word;font-style:normal}";
    let plain = sheet.replace("p::before,", "");
    for (mask, first, second) in [(0, 43, 46), (1, 41, 42), (2, 3, 6), (3, 1, 2)] {
        let written = format!("<p><b>{first}</b><i>x</i></p><p><b>{second}</b><i>x</i></p>");
        let made = render(&html.replace(">x<", "><i>x</i><"), sheet, mask, 0);
        assert!(
            made.rgba == render(&written, &plain, 0, 0).rgba,
            "mask {mask}"
        );
    }
}

#[test]
fn a_long_list_of_markers_stays_inside_the_worker_limits() {
    let list = "<li>row</li>".repeat(400);
    let sheet = "li::before{content:'- '}li::after{content:'';display:table;clear:both}";
    let frame = render(&list, sheet, 0, 7_900);
    assert_eq!(frame.content_height, 8_000);
    assert!(frame.rgba.iter().any(|&channel| channel != 255));
}
