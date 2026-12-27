//! Compare complete native and interpreted replies before inspecting pixels.
#![cfg(feature = "embedded")]

use protocol::{
    Error, Failure, Operation, PageFrame, PageRequest, PageScan, Phase, RasterFrame, RasterRequest,
    Resource, Window, render::Mode,
};

fn compare(mode: Mode, wire: u32, id: Operation, bytes: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    assert!(guest == native, "wire {wire}");
    guest
}

fn request(html: &str, mask: u8) -> PageRequest {
    PageRequest {
        window: Window {
            width: 96,
            height: 64,
            offset: 0,
        },
        style_blocks: mask,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    }
}

fn page(request: &PageRequest) -> Result<PageFrame, Error> {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let result = compare(Mode::Page, 8, id, &bytes);
    PageFrame::read(&result[..], id, request.window)
}

#[test]
fn source_masks_control_independent_overlay_and_image_discovery() {
    // Linked layout controls remain active even when both inline sources
    // are blocked. The first anchor then moves the second down by 16 px.
    let html = "<link rel=stylesheet href=base><style>#a{position:absolute}#s{display:none}</style>\
        <a href=over id=a style='position:fixed'><img src=icon width=10 height=8></a>\
        <a href=under id=b></a><img id=s src=sheet><img style='display:none' src=attr>";
    for (bits, names) in [
        (0, &["icon"][..]),
        (1, &["icon", "sheet"][..]),
        (2, &["icon", "attr"][..]),
        (3, &["icon", "sheet", "attr"][..]),
    ] {
        let mut req = request(html, bits);
        req.resources.insert("base".into(), Resource::Sheet(
            "body{margin:0}a{display:block}#a{background:blue;width:32px;height:16px}#b{height:40px;background:red}img{display:block}".into()));
        let id = Operation::new(1, 1, 7).unwrap();
        let phase = Phase::Images;
        let mut bytes = Vec::new();
        PageScan {
            request: req.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let result = compare(Mode::PageImages, 7, id, &bytes);
        assert_eq!(
            PageScan::read_names(&result[..], id, phase).unwrap().names,
            names
        );
        req.resources.insert(
            "icon".into(),
            Resource::Image(include_bytes!("../../../tests/fixtures/pattern.png").to_vec()),
        );
        let top = page(&req).unwrap();
        assert_eq!(top.content_height, if bits == 3 { 56 } else { 40 });
        assert_eq!(top.hit_test(31, 15), Some("over"));
        assert_eq!(top.hit_test(32, 15), (bits != 3).then_some("under"));
        assert_eq!(top.hit_test(0, 16), Some("under"));
        let at = 4 * (15 * 96 + 31);
        assert_eq!(&top.rgba[at..at + 4], &[0, 0, 255, 255]);
        assert!(top.rgba.chunks_exact(4).any(|p| p == [239, 106, 68, 255]));
        // A v4 offset slices document pixels. It does not encode a scroll
        // of the viewport, so fixed boxes must not repeat in each tile.
        req.window.offset = 12;
        let band = page(&req).unwrap();
        assert!(band.rgba[..52 * 96 * 4] == top.rgba[12 * 96 * 4..]);
        assert_eq!(band.hit_test(31, 3), Some("over"));
        assert_eq!(band.hit_test(31, 4), Some("under"));
    }
}

#[test]
fn both_wires_keep_late_inert_paint_above_linked_ink() {
    let req = request(
        "<style>body{margin:0}a{position:absolute;display:inline-grid;background:red;width:40px;height:20px}i{position:fixed;display:inline-flex;width:10px;height:10px;background:blue}</style><a href=x></a><i></i>",
        0,
    );
    let frame = page(&req).unwrap();
    let id = Operation::new(1, 1, 2).unwrap();
    let Window { width, height, .. } = req.window;
    let mut bytes = Vec::new();
    RasterRequest {
        width,
        height,
        html: req.html,
        resources: Default::default(),
    }
    .write(&mut bytes, id)
    .unwrap();
    let raster = compare(Mode::Raster, 2, id, &bytes);
    let raster = RasterFrame::read(&raster[..], id, width, height).unwrap();
    assert!(frame.rgba == raster.rgba);
    for (x, y, expected) in [
        (0, 0, None),
        (9, 9, None),
        (10, 9, Some("x")),
        (39, 19, Some("x")),
        (40, 19, None),
    ] {
        assert_eq!(frame.hit_test(x, y), expected);
        assert_eq!(raster.hit_test(x, y), expected);
    }
    assert_eq!(&frame.rgba[..4], &[0, 0, 255, 255]);
}

#[test]
fn bounded_nesting_and_excessive_fixed_text_refuse_cleanly() {
    let draw = |n| {
        page(&request(
            &format!("<style>i{{position:absolute}}</style>{}X", "<i>".repeat(n)),
            0,
        ))
    };
    let single = draw(1).unwrap();
    // HTML and body consume two levels of the 256-element limit.
    for n in [253, 254] {
        assert!(draw(n).unwrap() == single);
    }
    assert!(matches!(draw(255), Err(Error::Rejected(Failure::Document))));
    for n in [4095, 4096, 4097] {
        let result = page(&request(
            &format!("<a style='position:fixed'>{}</a>", "a".repeat(n)),
            0,
        ));
        if n > 4096 {
            assert!(matches!(result, Err(Error::Rejected(Failure::Layout))));
        } else {
            assert_eq!(result.unwrap().rgba.len(), 96 * 64 * 4);
        }
    }
}

#[path = "position/flow_replay.rs"]
mod flow_replay;

#[test]
fn clipped_corner_badges_follow_the_visible_band() {
    let html = "<link rel=stylesheet href=base><style>a{right:-4px}</style>\
        <section><a href=badge style='bottom:-6px'></a></section>";
    let sheet = "body{margin:0}section{position:relative;width:60px;height:40px;\
        margin:10px;overflow:hidden;background:red;z-index:1}a{position:absolute;\
        display:block;width:20px;height:16px;background:blue;bottom:0;right:0}";
    for mask in 0..4 {
        let mut req = request(html, mask);
        req.resources
            .insert("base".into(), Resource::Sheet(sheet.into()));
        let left = if mask & 1 == 0 { 54 } else { 50 };
        let top = if mask & 2 == 0 { 40 } else { 34 };
        for offset in [0, 29, 42] {
            req.window.offset = offset;
            let frame = page(&req).unwrap();
            for (i, px) in frame.rgba.chunks_exact(4).enumerate() {
                let (x, y) = (i % 96, i / 96 + offset as usize);
                let inside = (10..70).contains(&x) && (10..50).contains(&y);
                let badge = inside && x >= left && y >= top;
                let color = if badge {
                    [0, 0, 255, 255]
                } else if inside {
                    [255, 0, 0, 255]
                } else {
                    [255; 4]
                };
                assert_eq!(px, color, "{mask} {offset} {x},{y}");
                assert_eq!(
                    frame.hit_test(x as u16, (i / 96) as u16),
                    badge.then_some("badge")
                );
            }
        }
    }
}

#[test]
fn shifted_item_badges_keep_pixels_and_hits_in_the_same_band() {
    for display in ["flex", "grid"] {
        let html = "<link rel=stylesheet href=base><style>section{left:8px}</style>\
            <main><section style='top:10px'><a href=badge></a></section></main>";
        for mask in 0..4 {
            let mut req = request(html, mask);
            req.resources.insert(
                "base".into(),
                Resource::Sheet(format!(
                    "body{{margin:0}}main{{display:{display};height:36px}}\
                 section{{position:relative;width:64px;overflow:hidden}}\
                 a{{display:block;position:absolute;right:-4px;bottom:2px;\
                 width:20px;height:12px;background:blue}}"
                )),
            );
            let x = if mask & 1 == 0 { 56 } else { 48 };
            let y = if mask & 2 == 0 { 32 } else { 22 };
            let full = page(&req).unwrap();
            assert_eq!(full.hit_test(x, y), Some("badge"));
            assert_eq!(full.hit_test(x + 15, y + 11), Some("badge"));
            assert_eq!(full.hit_test(x + 16, y + 11), None);
            let at = (y * 96 + x) as usize * 4;
            assert_eq!(&full.rgba[at..at + 4], &[0, 0, 255, 255]);
            req.window.offset = 16;
            let band = page(&req).unwrap();
            assert_eq!(band.hit_test(x, y - 16), Some("badge"));
            assert!(band.rgba[..48 * 96 * 4] == full.rgba[16 * 96 * 4..]);
        }
    }
}
