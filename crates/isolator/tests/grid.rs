//! Every operation gets a fresh import-free guest and the same native packet.
#![cfg(feature = "embedded")]

use protocol::{
    Error, Operation, PageFrame, PageRequest, PageScan, Phase, RasterFrame, RasterRequest,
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
            width: 128,
            height: 96,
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
    let data = compare(Mode::Page, 8, id, &bytes);
    PageFrame::read(&data[..], id, request.window)
}

#[test]
fn decoded_image_and_stretched_link_follow_style_masks() {
    let html = "<style>g{display:grid;width:80px;height:64px}a{background:red}#s{display:none}</style>\
        <g><img src=icon width=20 height=16><a href=x style='background:blue'></a></g>\
        <img src=sheet id=s><img src=attr style='display:none'><img hidden src=hidden>";
    for (bits, expected) in [
        (0, &["icon"][..]),
        (1, &["icon", "sheet"][..]),
        (2, &["icon", "attr"][..]),
        (3, &["icon", "sheet", "attr"][..]),
    ] {
        let mut request = request(html, bits);
        let id = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        let phase = Phase::Images;
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let data = compare(Mode::PageImages, 7, id, &bytes);
        assert_eq!(
            PageScan::read_names(&data[..], id, phase).unwrap().names,
            expected
        );
        request.resources.insert(
            "icon".into(),
            Resource::Image(include_bytes!("../../../tests/fixtures/pattern.png").to_vec()),
        );
        let frame = page(&request).unwrap();
        assert!(frame.rgba.chunks_exact(4).any(|p| p == [239, 106, 68, 255]));
        // The 16 px image keeps its ratio. Each row receives 24 px
        // beyond its minimum, including the empty linked box.
        let target = (bits & 1 == 0).then_some("x");
        for (x, y) in [(8, 48), (87, 71)] {
            assert_eq!(frame.hit_test(x, y), target);
        }
        for (x, y) in [(7, 48), (8, 47), (88, 71), (87, 72)] {
            assert_eq!(frame.hit_test(x, y), None);
        }
        let color = match bits {
            0 => [0, 0, 255, 255],
            2 => [255, 0, 0, 255],
            _ => [255; 4],
        };
        let at = 4 * (71 * 128 + 87);
        assert_eq!(&frame.rgba[at..at + 4], color);
    }
}

#[test]
fn run_in_grid_moves_as_one_box_on_both_wires_and_scrolled_bands() {
    let mut req = request(
        "<style>body{margin:0;line-height:20px}a{display:run-in grid;width:50%;background:red}div{padding-left:20px;width:80px}</style>\
        <a href=x>AB<span>CD</span></a><div>E</div>",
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
    let result = compare(Mode::Raster, 2, id, &bytes);
    let raster = RasterFrame::read(&result[..], id, width, height).unwrap();
    assert!(raster.rgba == first.rgba);
    req.window.offset = 20;
    let band = page(&req).unwrap();
    let row = 20 * usize::from(width) * 4;
    assert!(band.rgba[..first.rgba.len() - row] == first.rgba[row..]);
    for y in 0..60 {
        for x in [19, 20, 59, 60] {
            let hit = (y < 40 && (20..60).contains(&x)).then_some("x");
            assert_eq!(first.hit_test(x, y), hit);
            assert_eq!(raster.hit_test(x, y), hit);
            if y >= 20 {
                assert_eq!(band.hit_test(x, y - 20), hit);
            }
        }
    }
}

#[test]
fn nested_grid_cost_and_document_refusal() {
    let draw = |n| {
        page(&request(
            &format!("<style>g{{display:grid}}</style>{}A", "<g>".repeat(n)),
            0,
        ))
    };
    // Implied html and body leave 254 levels before document rejection.
    let single = draw(1).unwrap();
    assert!(single == draw(253).unwrap());
    assert!(single == draw(254).unwrap());
    assert!(matches!(
        draw(255),
        Err(Error::Rejected(protocol::Failure::Document))
    ));
}

#[test]
fn oversized_anonymous_text_still_refuses_paint() {
    for count in [4095, 4096, 4097] {
        let html = format!(
            "<span style='display:inline-grid'>{}</span>",
            "a".repeat(count)
        );
        let frame = page(&request(&html, 0));
        if count > 4096 {
            assert!(matches!(
                frame,
                Err(Error::Rejected(protocol::Failure::Layout))
            ));
        } else {
            assert_eq!(frame.unwrap().rgba.len(), 128 * 96 * 4);
        }
    }
}
