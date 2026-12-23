#![cfg(feature = "embedded")]

use protocol::{Error, Failure, Operation, PageFrame, PageRequest, Window, render::Mode};

fn page(html: &str, mask: u8) -> Result<PageFrame, Error> {
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width: 128,
        height: 80,
        offset: 0,
    };
    let request = PageRequest {
        window,
        style_blocks: mask,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(guest == native, "style mask {mask}");
    PageFrame::read(&guest[..], id, window)
}

#[test]
fn each_inline_source_controls_a_separate_linked_box() {
    let html = "<style>div{display:block;width:60px;height:20px;padding:3px;border:2px solid black;\
        background:red}#sheet{box-sizing:border-box}</style>\
        <a href=sheet><div id=sheet></div></a>\
        <a href=attr><div style='width:40px;height:16px;padding:2px;box-sizing:border-box;\
        background:blue'></div></a>";
    for (mask, first, second) in [(0, 20, 40), (1, 0, 40), (2, 20, 70), (3, 0, 0)] {
        let frame = page(html, mask).unwrap();
        // The 8 px body margin survives either policy restriction.
        assert_eq!(frame.hit_test(67, 8), (first > 0).then_some("sheet"));
        assert_eq!(frame.hit_test(68, 8), None);
        let y = 8 + first;
        assert_eq!(frame.hit_test(8, y), (second > 0).then_some("attr"));
        assert_eq!(frame.hit_test(8 + second, y), None);
        if second > 0 {
            assert_eq!(frame.hit_test(7 + second, y + 15), Some("attr"));
            let at = 4 * ((y as usize + 10) * 128 + 18);
            let color = if mask == 2 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            };
            assert_eq!(&frame.rgba[at..at + 4], color);
        }
    }
}

#[test]
fn nested_sizing_preserves_depth_refusal_and_recovers() {
    let draw = |count| {
        page(
            &format!(
                "<style>body{{margin:0}}div{{width:100%;box-sizing:border-box}}\
         i{{display:block;height:6px;background:red}}</style>{}<i></i>",
                "<div>".repeat(count)
            ),
            0,
        )
    };
    let reference = draw(1).unwrap();
    assert!(draw(252).unwrap() == reference);
    assert!(draw(253).unwrap() == reference);
    assert!(matches!(draw(254), Err(Error::Rejected(Failure::Document))));
    assert!(draw(1).unwrap() == reference);
}
