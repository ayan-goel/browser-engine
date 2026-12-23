//! The same alias resolves differently under each v4 policy mask.
#![cfg(feature = "embedded")]

use protocol::{
    Operation, PageFrame, PageRequest, PageScan, Phase, Resource, Window, render::Mode,
};

const SHEET: &str = "body{margin:0;font:20px/24px Book,serif;overflow-wrap:anywhere}\
    @font-face{font-family:Book;src:url(bundled/fonts/LiberationSerif-Regular.ttf)}\
    @font-face{font-family:Book;font-weight:700;src:url(bundled/fonts/LiberationSerif-Bold.ttf)}\
    @font-face{font-family:Book;src:url(https://example.invalid/remote.ttf)}";
const HTML: &[u8] = b"<link rel=stylesheet href=base><style>\
    @font-face{font-family:Book;src:url('bundled/fonts/LiberationMono-Italic.ttf')}\
    @font-face{font-family:Book;font-weight:bold;src:url(bundled/fonts/LiberationMono-BoldItalic.ttf)}\
    </style><a href=read style='font-weight:bold'>1234</a>";

fn id(wire: u32) -> Operation {
    Operation::new(1, 1, u64::from(wire)).unwrap()
}

fn compare(mode: Mode, wire: u32, bytes: &[u8]) -> Vec<u8> {
    let mut native = Vec::new();
    protocol::render::serve(mode, id(wire), bytes, &mut native).unwrap();
    let guest = isolator::serve(wire, id(wire).ids(), bytes).unwrap();
    assert!(guest == native, "wire {wire}");
    guest
}

fn names(request: &PageRequest, phase: Phase) -> Vec<String> {
    let (mode, wire) = match phase {
        Phase::Sheets => (Mode::PageSheets, 6),
        Phase::Images => (Mode::PageImages, 7),
    };
    let mut bytes = Vec::new();
    PageScan {
        request: request.clone(),
        phase,
    }
    .write(&mut bytes, id(wire))
    .unwrap();
    let reply = compare(mode, wire, &bytes);
    PageScan::read_names(&reply[..], id(wire), phase)
        .unwrap()
        .names
}

fn direct(window: Window, font: &str) -> Vec<u8> {
    let request = PageRequest {
        window,
        style_blocks: 0,
        resources: Default::default(),
        html: format!(
            "<style>body{{margin:0;font:{font};overflow-wrap:anywhere}}</style>\
            <a href=read>1234</a>"
        )
        .into_bytes(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id(8)).unwrap();
    let mut reply = Vec::new();
    protocol::render::serve(Mode::Page, id(8), &bytes[..], &mut reply).unwrap();
    reply
}

#[test]
fn aliases_change_ink_and_wrapping_without_discovering_fonts() {
    let mut seen = Vec::new();
    for (mask, expected) in [
        (0, "italic bold 20px/24px monospace"),
        (1, "bold 20px/24px serif"),
        (2, "italic 20px/24px monospace"),
        (3, "20px/24px serif"),
    ] {
        let window = Window {
            width: 44,
            height: 48,
            offset: 0,
        };
        let mut request = PageRequest {
            window,
            style_blocks: mask,
            html: HTML.to_vec(),
            resources: Default::default(),
        };
        assert_eq!(names(&request, Phase::Sheets), ["base"]);
        request
            .resources
            .insert("base".into(), Resource::Sheet(SHEET.into()));
        assert!(names(&request, Phase::Images).is_empty());
        let mut bytes = Vec::new();
        request.write(&mut bytes, id(8)).unwrap();
        let reply = compare(Mode::Page, 8, &bytes);
        assert!(reply == direct(window, expected), "mask {mask}");
        let frame = PageFrame::read(&reply[..], id(8), window).unwrap();
        // Four serif digits occupy 40 px. Three mono digits occupy just
        // over 36 px, pushing the last one to a second 24 px line.
        let mono = mask & 1 == 0;
        assert_eq!(frame.content_height, if mono { 48 } else { 24 });
        for y in 0..48 {
            let end = match (mono, y < 24) {
                (true, true) => 36,
                (true, false) => 12,
                (false, true) => 40,
                (false, false) => 0,
            };
            for x in 0..44 {
                assert_eq!(
                    frame.hit_test(x, y),
                    (x < end).then_some("read"),
                    "mask {mask} at {x},{y}"
                );
            }
        }
        assert!(frame.rgba.iter().any(|&v| v != 255));
        assert!(!seen.contains(&frame.rgba), "same ink under mask {mask}");
        seen.push(frame.rgba);
    }
}
