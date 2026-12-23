#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn render(body: &str, mask: u8, offset: u32) -> Result<PageFrame, Error> {
    // The linked sheet fixes the column and 10 px digit advances under
    // every inline policy. Red on red makes the fragment mask exact.
    let css = "body{margin:0;font-size:20px;line-height:24px;width:30px}\
               a{background:red;color:red}#one{padding:0 2px}";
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
fn style_masks_control_link_slices_and_scrolled_hits() {
    let html = "<style>#one{overflow-wrap:anywhere}</style>\
        <div><a id=one href=first>1234</a></div>\
        <div><a href=second style='word-wrap:break-word'>567890</a></div>";
    for mask in 0..4 {
        let frame = render(html, mask, 0).unwrap();
        let band = render(html, mask, 12).unwrap();
        let first = if mask & 1 == 0 { (48, 22) } else { (24, 44) };
        let second = if mask & 2 == 0 { (48, 30) } else { (24, 60) };
        assert_eq!(frame.content_height, u32::from(first.0 + second.0));
        assert!(band.rgba[..84 * 320] == frame.rgba[12 * 320..]);
        for y in 0..96u16 {
            for x in 0..80u16 {
                let expected = if y < first.0 {
                    (x < first.1).then_some("first")
                } else {
                    (y < first.0 + second.0 && x < second.1).then_some("second")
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
fn whole_run_limit_precedes_splitting_and_recovers() {
    let page = |n| {
        render(
            &format!(
                "<div style='overflow-wrap:anywhere;width:640px'>{}</div>",
                "1".repeat(n)
            ),
            0,
            0,
        )
    };
    // In the pinned serif face each 1 advances 1024 units and each 11
    // pair subtracts 76. At 20 px per 2048 units, 69 fit in 640 px
    // (639.53125 px) and 70 do not. Both accepted runs need 60 lines.
    let before = page(4095).unwrap();
    assert_eq!(before.content_height, 60 * 24);
    assert_eq!(page(4096).unwrap().content_height, 60 * 24);
    assert!(matches!(page(4097), Err(Error::Rejected(Failure::Layout))));
    assert!(page(4095).unwrap() == before);
}

#[test]
fn nested_inheritance_reaches_depth_limit_and_recovers() {
    let page = |n| {
        render(
            &format!(
                "<style>body{{overflow-wrap:anywhere}}</style>{}<a href=end>12345</a>",
                "<div>".repeat(n)
            ),
            0,
            0,
        )
    };
    let before = page(1).unwrap();
    assert_eq!(before.content_height, 48);
    assert!(page(252).unwrap() == before);
    assert!(page(253).unwrap() == before);
    assert!(matches!(page(254), Err(Error::Rejected(Failure::Document))));
    assert!(page(1).unwrap() == before);
}
