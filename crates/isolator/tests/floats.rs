//! Keep every policy check on the real guest and the native wire path.
#![cfg(feature = "embedded")]

use protocol::{
    Error, Failure, Operation, PageFrame, PageRequest, PageScan, Phase, RasterFrame, RasterRequest,
    Resource, Window, render::Mode,
};

fn reply(mode: Mode, wire: u32, id: Operation, bytes: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id.ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id, bytes, &mut native).unwrap();
    assert!(guest == native, "wire {wire}");
    guest
}

fn fixture(html: &str, bits: u8) -> PageRequest {
    PageRequest {
        window: Window {
            width: 128,
            height: 80,
            offset: 0,
        },
        style_blocks: bits,
        html: html.as_bytes().to_vec(),
        resources: Default::default(),
    }
}

fn page(request: &PageRequest) -> Result<PageFrame, Error> {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let data = reply(Mode::Page, 8, id, &bytes);
    PageFrame::read(&data[..], id, request.window)
}

#[test]
fn float_side_and_image_discovery_follow_each_mask() {
    let html = "<style>#pic{float:left}#s{display:none}</style>\
        <a href=pic><img id=pic src=icon width=30 height=30 style='float:right'></a>\
        <a href=text>X</a><br><img id=s src=sheet><img src=attr style='display:none'><img hidden src=hidden>";
    for (bits, names) in [
        (0, &["icon"][..]),
        (1, &["icon", "sheet"][..]),
        (2, &["icon", "attr"][..]),
        (3, &["icon", "sheet", "attr"][..]),
    ] {
        let mut req = fixture(html, bits);
        let id = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        let phase = Phase::Images;
        PageScan {
            request: req.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let data = reply(Mode::PageImages, 7, id, &bytes);
        assert_eq!(
            PageScan::read_names(&data[..], id, phase).unwrap().names,
            names
        );
        req.resources.insert(
            "icon".into(),
            Resource::Image(include_bytes!("../../../tests/fixtures/pattern.png").to_vec()),
        );
        let frame = page(&req).unwrap();
        let x = if bits & 2 == 0 { 90 } else { 8 };
        assert!(
            frame
                .rgba
                .chunks_exact(4)
                .any(|px| px == [239, 106, 68, 255])
        );
        assert_eq!(frame.hit_test(x, 8), Some("pic"));
        assert_eq!(frame.hit_test(x + 29, 37), Some("pic"));
        assert_ne!(frame.hit_test(x + 30, 8), Some("pic"));
        // The unfloated control centers its text on the 30 px image.
        assert_eq!(
            frame.hit_test(if x == 8 { 38 } else { 8 }, 8),
            (bits != 3).then_some("text")
        );
    }
}

#[test]
fn both_sides_preserve_scrolled_hits_and_frame_bytes_on_both_wires() {
    let mut req = fixture(
        "<style>body{margin:0;line-height:20px}main{display:flow-root}a{float:left;width:32px;height:40px;background:red}</style>\
        <main><a href=l></a><a href=r style='float:right;background:blue'></a>one two three four five</main><div style='height:100px'></div>",
        0,
    );
    let first = page(&req).unwrap();
    let id = Operation::new(1, 1, 2).unwrap();
    let mut bytes = Vec::new();
    let Window { width, height, .. } = req.window;
    RasterRequest {
        width,
        height,
        html: req.html.clone(),
        resources: Default::default(),
    }
    .write(&mut bytes, id)
    .unwrap();
    let data = reply(Mode::Raster, 2, id, &bytes);
    let raster = RasterFrame::read(&data[..], id, width, height).unwrap();
    assert!(raster.rgba == first.rgba);
    req.window.offset = 20;
    let band = page(&req).unwrap();
    let row = 20 * usize::from(width) * 4;
    assert!(band.rgba[..first.rgba.len() - row] == first.rgba[row..]);
    for (x, expected) in [
        (0, Some("l")),
        (31, Some("l")),
        (32, None),
        (95, None),
        (96, Some("r")),
        (127, Some("r")),
    ] {
        for y in 20..60 {
            let hit = if y < 40 { expected } else { None };
            assert_eq!(first.hit_test(x, y), hit);
            assert_eq!(raster.hit_test(x, y), hit);
            assert_eq!(band.hit_test(x, y - 20), hit);
        }
    }
}

#[test]
fn nested_floats_and_oversize_runs_keep_existing_limits() {
    let draw = |n| {
        page(&fixture(
            &format!("<style>span{{float:left}}</style>{}A", "<span>".repeat(n)),
            0,
        ))
    };
    let single = draw(1).unwrap();
    assert!(draw(253).unwrap() == single);
    assert!(draw(254).unwrap() == single);
    assert!(matches!(draw(255), Err(Error::Rejected(Failure::Document))));
    for n in [4095, 4096, 4097] {
        let frame = page(&fixture(
            &format!("<span style='float:left'>{}</span>", "a".repeat(n)),
            0,
        ));
        if n == 4097 {
            assert!(matches!(frame, Err(Error::Rejected(Failure::Layout))));
        } else {
            assert_eq!(frame.unwrap().rgba.len(), 128 * 80 * 4);
        }
    }
    assert!(draw(1).unwrap() == single);
}
