//! Compare complete v4 replies with native rendering and independently
//! trimmed source. Policy masks must select the same rules in both paths.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window};

fn render(html: &str, style_blocks: u8, width: u16) -> PageFrame {
    let window = Window {
        width,
        height: 144,
        offset: 0,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let request = PageRequest {
        window,
        style_blocks,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    };
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let guest = isolator::serve(8, id.ids(), &bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(protocol::render::Mode::Page, id, &bytes[..], &mut native).unwrap();
    assert!(
        guest == native,
        "native mismatch at {width}, mask {style_blocks}"
    );
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn linked_inline_edges_obey_each_mask() {
    let input = "<style>a{white-space:preserve nowrap discard-after discard-before discard-inner}</style>\
        A <a href=next style='white-space:preserve nowrap discard-inner'> \t<b>B</b>\tC\nD \t</a> E";
    // The attribute resets both outer flags. Blocking just that attribute
    // exposes the sheet's three flags. Blocking both restores normal flow.
    for (mask, reference) in [
        (
            0,
            "A <a href=next style='white-space:pre'><b>B</b>\tC<br>D</a> E",
        ),
        (
            1,
            "A <a href=next style='white-space:pre'><b>B</b>\tC<br>D</a> E",
        ),
        (
            2,
            "A<a href=next style='white-space:pre'><b>B</b>\tC<br>D</a>E",
        ),
        (3, "A <a href=next> <b>B</b> C D </a> E"),
    ] {
        let frame = render(input, mask, 160);
        assert!(frame == render(reference, 0, 160), "mask {mask}");
        assert_eq!(frame.hit_test(36, 16), Some("next"));
        assert_eq!(frame.hit_test(10, 32), (mask != 3).then_some("next"));
        assert!(frame.rgba.chunks_exact(4).any(|p| p[0] < 200 && p[2] > 200));
    }
}

#[test]
fn block_edge_indentation_and_empty_links_match_literal_controls() {
    let input = "<div style='white-space:preserve discard-inner'> \r\n\t\n  <a href=x>AB  CD\nEF</a> \n \n</div>\
        <a href=empty style='white-space:preserve discard-inner'> \t\n </a>";
    let control = "<div style='white-space:pre-wrap'>  <a href=x>AB  CD<br>EF</a> </div>";
    for width in [52, 160] {
        let frame = render(input, 0, width);
        assert!(frame == render(control, 0, width), "width {width}");
        assert_eq!(frame.hit_test(10, 16), None);
        assert_eq!(frame.hit_test(17, 16), Some("x"));
        assert!(
            frame
                .hits
                .iter()
                .all(|r| r.target.as_deref() != Some("empty"))
        );
    }
}
