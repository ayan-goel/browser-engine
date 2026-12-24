#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn render(body: &str, mask: u8, offset: u32) -> Result<PageFrame, Error> {
    // Digits advance 10 px and spaces 5 px in the pinned serif face at
    // this size. Red on red makes the expected link rectangles exact.
    let css = "body{margin:0;font-size:20px;line-height:24px}a{background:red;color:red}";
    let request = PageRequest {
        window: Window {
            width: 80,
            height: 96,
            offset,
        },
        html: format!("<link rel=stylesheet href=base>{body}").into_bytes(),
        style_blocks: mask,
        resources: [("base".into(), Resource::Sheet(css.into()))].into(),
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, request.window)
}

#[test]
fn style_masks_control_spaced_ink_and_scrolled_hits() {
    let html = "<style>#one{letter-spacing:5px}</style>\
        <div><a id=one href=first>234</a></div>\
        <div style='text-indent:10px;word-spacing:15px'><a href=second>2 3</a></div>";
    for mask in 0..4 {
        let frame = render(html, mask, 0).unwrap();
        let band = render(html, mask, 12).unwrap();
        assert_eq!(frame.content_height, 48);
        assert!(band.rgba[..84 * 320] == frame.rgba[12 * 320..]);
        let first = if mask & 1 == 0 { 0..45 } else { 0..30 };
        let second = if mask & 2 == 0 { 10..50 } else { 0..25 };
        for y in 0..96u16 {
            for x in 0..80u16 {
                let expected = if y < 24 && first.contains(&x) {
                    Some("first")
                } else if (24..48).contains(&y) && second.contains(&x) {
                    Some("second")
                } else {
                    None
                };
                let rgba = if expected.is_some() {
                    [255, 0, 0, 255]
                } else {
                    [255; 4]
                };
                let at = 4 * usize::from(80 * y + x);
                assert_eq!(&frame.rgba[at..at + 4], &rgba, "mask {mask}, ({x},{y})");
                assert_eq!(frame.hit_test(x, y), expected);
                if y >= 12 {
                    assert_eq!(band.hit_test(x, y - 12), expected);
                }
            }
        }
    }
}

#[test]
fn guest_case_mapping_matches_literal_text() {
    for (value, source, literal) in [
        ("uppercase", "stra\u{df}e", "STRASSE"),
        ("lowercase", "\u{c9}T\u{c9}", "\u{e9}t\u{e9}"),
        ("capitalize", "\u{df}a on", "Ssa On"),
    ] {
        let page = |style: &str, text: &str| {
            render(&format!("<p style='margin:0;{style}'>{text}</p>"), 0, 0).unwrap()
        };
        let actual = page(&format!("text-transform:{value}"), source);
        assert!(actual.rgba.chunks(4).any(|p| p[0] < 64), "{value} is blank");
        assert!(actual == page("", literal), "{value}");
        assert!(actual != page("", source), "{value} had no effect");
    }
}

#[test]
fn expanded_run_limit_fails_closed_and_recovers() {
    let page = |n| {
        let text = "\u{df}".repeat(n);
        let style = "text-transform:uppercase;letter-spacing:1px;white-space:nowrap";
        render(&format!("<div style='{style}'>{text}</div>"), 0, 0)
    };
    let before = page(3).unwrap();
    assert!(page(2048).is_ok());
    assert!(matches!(page(2049), Err(Error::Rejected(Failure::Layout))));
    assert!(page(3).unwrap() == before);
}
