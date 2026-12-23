//! Check the three display families against an independently authored layout.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Window, render::Mode};

fn draw(html: &str, mask: u8, offset: u32) -> PageFrame {
    let window = Window {
        width: 120,
        height: 60,
        offset,
    };
    let id = Operation::new(1, 1, 8).unwrap();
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
    assert!(
        guest == native,
        "guest mismatch for mask {mask}, offset {offset}"
    );
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn grid_flex_and_table_caption_match_ordinary_lines_under_both_restrictions() {
    let html = "<style>body{margin:0;line-height:20px}g{display:grid}f{display:flex}\
        t{display:inline-table}k{display:table-caption}c{display:table-cell}\
        r{display:table-row}w{display:contents}z{width:30px}</style>\
        <g><f><z>A</z><w><a href=b style='color:red'>B</a></w></f>\
        <t><r><c><a href=c>C</a></c></r><k><a href=d>D</a></k></t></g>";
    for mask in 0..4 {
        let color = if mask & 2 == 0 { "red" } else { "#0000ee" };
        let link = format!("<a href=b style='color:{color}'>B</a>");
        // With the sheet enabled the caption moves ahead of the row.
        // With it blocked all wrappers use their ordinary inline defaults.
        let reference = if mask & 1 == 0 {
            format!(
                "<body style='margin:0;line-height:20px'>\
                <span style='display:inline-block;width:30px'>A</span>{link}\
                <br><a href=d>D</a><br><a href=c>C</a>"
            )
        } else {
            format!("A{link}<a href=c>C</a><a href=d>D</a>")
        };
        for offset in [0, 20] {
            let actual = draw(html, mask, offset);
            let expected = draw(&reference, 0, offset);
            assert_eq!(actual.content_height, expected.content_height);
            assert!(
                actual.rgba == expected.rgba,
                "pixels for mask {mask}, offset {offset}"
            );
            // Source link indices can differ. Compare the actual navigation
            // destination at every pixel, including the scrolled boundary.
            for y in 0..60 {
                for x in 0..120 {
                    assert_eq!(
                        actual.hit_test(x, y),
                        expected.hit_test(x, y),
                        "mask {mask} ({x},{y})"
                    );
                }
            }
        }
    }
}

#[test]
fn nested_grid_items_in_flex_slots_keep_their_local_rows() {
    let page = |depth| {
        let html = format!(
            "<style>body{{margin:0;line-height:20px}}g{{display:grid}}f{{display:flex}}\
             t{{display:inline-table}}r{{display:table-row}}c{{display:table-cell}}</style>\
             {}<a href=top>X</a><a href=bottom>Y</a>{}",
            "<t><r><c><f><g>".repeat(depth),
            "</g></f></c></r></t>".repeat(depth),
        );
        draw(&html, 0, 0)
    };
    // A single grid owns two rows. Additional wrappers each have one
    // child and no edges, so the same link boundary must survive reflow.
    let first = page(1);
    assert_eq!(first.content_height, 40);
    assert_eq!(first.hit_test(1, 19), Some("top"));
    assert_eq!(first.hit_test(1, 20), Some("bottom"));
    assert_eq!(first.hit_test(1, 40), None);
    assert!(page(32) == first);
}

#[test]
fn positioned_and_floating_layers_switch_ownership_under_style_masks() {
    let html = "<style>body{margin:0}a{display:block}#over{float:right;width:40px;height:30px;background:red}\
        #under{height:80px;background:blue}</style>\
        <a id=over href=front style='position:fixed'></a><a id=under href=back></a>";
    for mask in 0..4 {
        let frame = draw(html, mask, 0);
        if mask & 1 != 0 {
            // No sheet means both empty links lack ink or area.
            assert_eq!(frame.hit_test(1, 1), None);
            assert_eq!(frame.hit_test(119, 1), None);
            continue;
        }
        let left = if mask == 0 { 0 } else { 80 };
        for x in 0..120 {
            let covered = (left..left + 40).contains(&x);
            let color = if covered {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            };
            let pos = usize::from(x) * 4;
            assert_eq!(&frame.rgba[pos..pos + 4], &color, "mask {mask} at {x}");
            assert_eq!(
                frame.hit_test(x, 29),
                Some(if covered { "front" } else { "back" })
            );
            assert_eq!(frame.hit_test(x, 30), Some("back"));
        }
    }
}
