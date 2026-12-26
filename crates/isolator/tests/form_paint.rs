//! Fixed inputs only. Compare complete replies without dumping either byte buffer.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Reply, Request, Resource, Window, render::Mode};

fn compare(mode: Mode, wire: u32, id: Operation, bytes: &[u8]) -> Vec<u8> {
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    assert!(native == guest);
    guest
}

fn page(source: &str, mask: u8, offset: u32) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width: 80,
        height: 40,
        offset,
    };
    let sheet = "body{margin:0;line-height:20px}a{text-decoration:none;color:black}\
        input{display:block}";
    let request = PageRequest {
        html: format!("<link rel=stylesheet href=base>{source}").into_bytes(),
        style_blocks: mask,
        resources: [("base".into(), Resource::Sheet(sheet.into()))].into(),
        window,
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let reply = compare(Mode::Page, 8, id, &bytes);
    PageFrame::read(&reply[..], id, window).unwrap()
}

fn pixel(page: &PageFrame, x: u16, y: u16) -> &[u8] {
    let i = 4 * usize::from(80 * y + x);
    &page.rgba[i..i + 4]
}

#[test]
fn masked_layout_and_page_bands_expose_only_the_substitute_run() {
    let password = "<input type=PASSWORD value='Q9λ&#10;é'>";
    let id = Operation::new(1, 1, 1).unwrap();
    let request = Request {
        width: 80,
        html: password.as_bytes().to_vec(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let reply = compare(Mode::Layout, 1, id, &bytes);
    let Reply::Frame(frame) = Reply::read(&reply[..], id).unwrap() else {
        panic!("expected layout");
    };
    assert!(frame.runs.len() == 1 && frame.runs[0].text == "••••");
    let draw = |control: &str, offset| {
        page(
            &format!("<a href=read>{control}</a><div style='height:60px'></div>"),
            0,
            offset,
        )
    };
    let full = draw(password, 0);
    let band = draw(password, 9);
    assert!(full == draw("<input value='••••'>", 0));
    assert!(full != draw("<input>", 0));
    assert!(band.rgba[..31 * 320] == full.rgba[9 * 320..]);
    assert_eq!(band.hit_test(0, 12), Some("read"));
    assert_eq!(band.hit_test(0, 13), None);
}

#[test]
fn checked_and_disabled_state_change_ink_without_creating_links() {
    for kind in ["checkbox", "radio"] {
        let paint = |attrs: &str| page(&format!("<input type={kind} {attrs}>"), 3, 0);
        let clear = paint("");
        let checked = paint("checked");
        let disabled = paint("checked disabled");
        // Both are 13 px wide, inside margins that differ on two sides.
        let (left, height) = if kind == "checkbox" { (4, 19) } else { (5, 16) };
        let at = |frame, x: u16, y: u16| pixel(frame, left + x, 3 + y).to_vec();
        assert_eq!(clear.content_height, height);
        assert_eq!(at(&clear, 6, 7), [255; 4]);
        assert_eq!(at(&checked, 6, 7), [0, 0, 0, 255]);
        assert_eq!(at(&disabled, 6, 7), [100, 110, 120, 255]);
        // The tick reaches the left arm, the round dot extends above
        // the tick and only the square frame fills its corner.
        if kind == "checkbox" {
            assert_eq!(at(&clear, 0, 0), [90, 100, 110, 255]);
            assert_eq!(at(&checked, 3, 6), [0, 0, 0, 255]);
            assert_eq!(at(&checked, 6, 3), [255; 4]);
        } else {
            assert_eq!(at(&clear, 0, 0), [255; 4]);
            assert_eq!(at(&checked, 2, 6), [255; 4]);
            assert_eq!(at(&checked, 6, 4), [0, 0, 0, 255]);
        }
        assert_eq!(disabled.hit_test(9, 9), None);
    }
}

#[test]
fn masked_styles_keep_the_text_and_link_inside_the_declared_edges() {
    let source = "<style>input{width:32px;background:red}</style>\
        <a href=go><input size=6 style='height:10px;background:blue' value='MMMMMMMM'></a>";
    for (mask, width, height, paper) in [
        (0, 40, 16, [0, 0, 255, 255]),
        (1, 48, 16, [0, 0, 255, 255]),
        (2, 40, 22, [255, 0, 0, 255]),
        (3, 48, 22, [255; 4]),
    ] {
        let frame = page(source, mask, 0);
        assert_eq!(frame.content_height, u32::from(height));
        let mut ink = false;
        for y in 0..40 {
            for x in 0..80 {
                let active = x < width && y < height;
                assert_eq!(frame.hit_test(x, y), active.then_some("go"));
                let sample = pixel(&frame, x, y);
                if !active {
                    assert_eq!(sample, [255; 4]);
                } else if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                    assert_eq!(sample, [90, 100, 110, 255]);
                } else if x == 1 || x == width - 2 {
                    assert_eq!(sample, paper);
                } else {
                    ink |= sample != paper;
                }
            }
        }
        assert!(ink);
    }
}
