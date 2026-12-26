//! Each fresh v4 guest must discover and paint under the same style policy.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, PageScan, Phase, Window, render::Mode};

fn compare(mode: Mode, wire: u32, bytes: &[u8]) -> Vec<u8> {
    let id = Operation::new(1, 1, wire.into()).unwrap();
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    assert!(guest == native, "native mismatch on mode {wire}");
    guest
}

#[test]
fn table_scan_and_cell_hits_follow_both_restrictions() {
    let window = Window {
        width: 128,
        height: 80,
        offset: 0,
    };
    let html = b"<style>g{display:table}r{display:table-row;height:30px}a,c{display:table-cell;width:40px;background:red}#s{display:none}</style>\
        <g><r><c></c><a href=next style='background:blue'><img src=visible width=12 height=10></a></r>\
        <r id=s><img src=sheet></r><r style='display:none'><img src=attr></r><r hidden><img src=hidden></r></g>";
    for (bits, expected) in [
        (0, &["visible"][..]),
        (1, &["visible", "sheet"][..]),
        (2, &["visible", "attr"][..]),
        (3, &["visible", "sheet", "attr"][..]),
    ] {
        let request = PageRequest {
            window,
            style_blocks: bits,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let phase = Phase::Images;
        let scan = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, scan)
        .unwrap();
        let names = compare(Mode::PageImages, 7, &bytes);
        assert_eq!(
            PageScan::read_names(&names[..], scan, phase).unwrap().names,
            expected
        );
        bytes.clear();
        let page = Operation::new(1, 1, 8).unwrap();
        request.write(&mut bytes, page).unwrap();
        let result = compare(Mode::Page, 8, &bytes);
        let frame = PageFrame::read(&result[..], page, window).unwrap();
        let grid = bits & 1 == 0;
        assert_eq!(frame.hit_test(87, 37), grid.then_some("next"));
        assert_eq!(frame.hit_test(88, 37), None);
        assert_eq!(frame.hit_test(47, 37), None);
        assert_eq!(frame.hit_test(48, 38), None);
        assert_eq!(frame.hit_test(9, 12), (!grid).then_some("next"));
        let at = 4 * (37 * 128 + 87);
        let expected = match bits {
            0 => [0, 0, 255, 255],
            2 => [255, 0, 0, 255],
            _ => [255; 4],
        };
        assert_eq!(&frame.rgba[at..at + 4], expected, "mask {bits}");
    }
}

#[test]
fn deep_anonymous_cells_match_single_table() {
    let window = Window {
        width: 128,
        height: 80,
        offset: 0,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let render = |depth| {
        let html = format!(
            "<style>body{{margin:0}}g{{display:table}}r{{display:table-row;height:24px}}\
             c,a{{display:table-cell}}a{{background:blue}}</style>\
             {}<r><c style='width:30px'></c><a href=next style='width:40px'>X</a></r>\
             <r><c>Y</c><c>Z</c></r>{}",
            "<g>".repeat(depth),
            "</g>".repeat(depth)
        );
        let request = PageRequest {
            window,
            style_blocks: 0,
            html: html.into_bytes(),
            resources: Default::default(),
        };
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        compare(Mode::Page, 8, &bytes)
    };
    // The parser admits 256 levels. Exercise anonymous row and cell repair
    // at every nesting level well inside the same document and fuel limits.
    let reference = render(1);
    assert!(render(200) == reference);
    let frame = PageFrame::read(&reference[..], id, window).unwrap();
    assert_eq!(frame.content_height, 48);
    assert_eq!(frame.hit_test(29, 23), None);
    assert_eq!(frame.hit_test(30, 23), Some("next"));
    assert_eq!(frame.hit_test(69, 23), Some("next"));
    assert_eq!(frame.hit_test(70, 23), None);
    assert_eq!(frame.hit_test(30, 24), None);
}

#[test]
fn alternating_tables_and_inline_roots_keep_ruby_hit_ownership() {
    let id = Operation::new(1, 1, 8).unwrap();
    let window = Window {
        width: 128,
        height: 96,
        offset: 0,
    };
    let draw = |depth: usize, mask| {
        let html = format!(
            "<style>body{{margin:0;line-height:20px}}g{{display:table}}c{{display:table-cell}}\
             s{{display:inline-block}}ruby{{display:ruby}}rb{{display:ruby-base}}\
             rt{{display:ruby-text;font-size:10px}}</style>\
             {}<ruby><rb><a href=base>A</a></rb><rt><a href=note style='color:red'>xyz</a></rt></ruby>{}",
            "<s><g><c>".repeat(depth),
            "</c></g></s>".repeat(depth),
        );
        let request = PageRequest {
            window,
            style_blocks: mask,
            html: html.into_bytes(),
            resources: Default::default(),
        };
        let mut bytes = Vec::new();
        request.write(&mut bytes, id).unwrap();
        let result = compare(Mode::Page, 8, &bytes);
        PageFrame::read(&result[..], id, window).unwrap()
    };
    for mask in 0..4 {
        let single = draw(1, mask);
        let nested = draw(40, mask);
        assert_eq!(single.content_height, nested.content_height);
        assert!(single.rgba == nested.rgba);
        // A wider annotation and its narrower base retain different link
        // owners after translating all the intermediate cell coordinates.
        let mut note = false;
        let mut base = false;
        for y in 0..96 {
            for x in 0..128 {
                let hit = nested.hit_test(x, y);
                assert_eq!(hit, single.hit_test(x, y));
                note |= hit == Some("note");
                base |= hit == Some("base");
            }
        }
        assert!(note && base);
    }
}

#[path = "table/roles.rs"]
mod roles;
