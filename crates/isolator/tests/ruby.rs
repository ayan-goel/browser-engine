//! Compare whole guest replies and independent plain-line references.
#![cfg(feature = "embedded")]

use protocol::{
    Error, Operation, PageFrame, PageRequest, RasterFrame, RasterRequest, Window, render::Mode,
};

const WINDOW: Window = Window {
    width: 80,
    height: 80,
    offset: 0,
};

fn reply(mode: Mode, wire: u32, id: Operation, bytes: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    assert!(guest == native, "wire {wire}");
    guest
}

fn page(html: &str, style_blocks: u8, offset: u32) -> Result<PageFrame, Error> {
    let window = Window { offset, ..WINDOW };
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    PageRequest {
        window,
        style_blocks,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    }
    .write(&mut bytes, id)
    .unwrap();
    let data = reply(Mode::Page, 8, id, &bytes);
    PageFrame::read(&data[..], id, window)
}

#[test]
fn ruby_masks_select_stacked_and_ordinary_references() {
    let html = "<style>body{margin:0;font-size:16px;line-height:16px;font-family:monospace}\
        ruby{display:ruby}rb{display:ruby-base}a{display:ruby-text;color:red}</style>\
        <ruby><rb>AA</rb><a href=note style='color:blue'>BB</a></ruby>";
    // The fixed font gives A and B the same advance in the monospace face.
    for (mask, color) in [(0, "blue"), (1, "blue"), (2, "red"), (3, "#0000ee")] {
        let frame = page(html, mask, 0).unwrap();
        let text = format!("<a href=note style='color:{color}'>BB</a>");
        let reference = if mask & 1 == 0 {
            format!(
                "<body style='margin:0;font-size:16px;line-height:16px;font-family:monospace'>{text}<br>AA"
            )
        } else {
            format!("AA{text}")
        };
        assert!(frame == page(&reference, 0, 0).unwrap(), "mask {mask}");
        assert_eq!(frame.hit_test(1, 1), (mask & 1 == 0).then_some("note"));
    }
}

#[test]
fn wrapped_run_in_column_matches_both_wires_and_an_offset_band() {
    let html = "<style>body{margin:0;font-size:16px;line-height:16px;font-family:monospace}\
        ruby{display:ruby run-in}a{display:ruby-base}rt{display:ruby-text}</style>\
        <ruby><a href=base>ABCDE</a><rt>12345</rt></ruby><div> FGHIJ</div>";
    let id = Operation::new(1, 1, 2).unwrap();
    let mut bytes = Vec::new();
    RasterRequest {
        width: WINDOW.width,
        height: WINDOW.height,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    }
    .write(&mut bytes, id)
    .unwrap();
    let data = reply(Mode::Raster, 2, id, &bytes);
    let raster = RasterFrame::read(&data[..], id, WINDOW.width, WINDOW.height).unwrap();
    let frame = page(html, 0, 0).unwrap();
    let band = page(html, 0, 16).unwrap();
    assert_eq!(frame.content_height, 48);
    assert!(frame.rgba == raster.rgba);
    let start = 16 * usize::from(WINDOW.width) * 4;
    assert!(frame.rgba[start..] == band.rgba[..frame.rgba.len() - start]);
    for y in 0..48 {
        let target = (16..32).contains(&y).then_some("base");
        assert_eq!(frame.hit_test(2, y), target);
        assert_eq!(raster.hit_test(2, y), target);
        if y >= 16 {
            assert_eq!(band.hit_test(2, y - 16), target);
        }
    }
}

#[test]
fn scalar_ceiling_applies_to_wide_annotations() {
    let row = |n| {
        format!(
            "<ruby style='display:ruby'>A<rt style='display:ruby-text'>{}</rt></ruby>",
            "i".repeat(n)
        )
    };
    assert!(page(&row(4096), 0, 0).is_ok());
    assert!(matches!(
        page(&row(4097), 0, 0),
        Err(Error::Rejected(protocol::Failure::Layout))
    ));
}

#[test]
fn transparent_text_descendants_still_consume_document_depth() {
    let nested = |depth| {
        format!(
            "<ruby style='display:ruby'><rb style='display:ruby-base'>{}A{}</rb>\
         <rt style='display:ruby-text'>x</rt></ruby>",
            "<span>".repeat(depth),
            "</span>".repeat(depth)
        )
    };
    // Implied html and body plus the ruby and its base use four levels.
    let expected = page(&nested(0), 0, 0).unwrap();
    for depth in [251, 252] {
        assert!(page(&nested(depth), 0, 0).unwrap() == expected);
    }
    assert!(matches!(
        page(&nested(253), 0, 0),
        Err(Error::Rejected(protocol::Failure::Document))
    ));
}
