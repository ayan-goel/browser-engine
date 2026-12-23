#![cfg(feature = "embedded")]

use protocol::{
    Error, Failure, Operation, PageFrame, PageRequest, PageScan, Phase, RasterFrame, RasterRequest,
    Resource, Window, render::Mode,
};

const WINDOW: Window = Window {
    width: 120,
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

fn page(request: &PageRequest) -> Result<PageFrame, Error> {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    let data = reply(Mode::Page, 8, id, &bytes);
    PageFrame::read(&data[..], id, request.window)
}

#[test]
fn flex_image_and_stretched_hits_follow_style_masks() {
    let html = b"<style>main{display:flex;height:40px}a{background:blue;width:40px}#s{display:none}</style>\
        <main><a href=first style='width:60px;background:red'><img width=20 height=20 src=icon></a>\
        <a href=second><img width=20 height=20 src=icon><img hidden src=hidden></a></main>\
        <img id=s src=sheet><img style='display:none' src=attr>";
    for mask in 0..4 {
        let mut request = PageRequest {
            window: WINDOW,
            style_blocks: mask,
            html: html.to_vec(),
            resources: Default::default(),
        };
        let id = Operation::new(1, 1, 7).unwrap();
        let mut bytes = Vec::new();
        let phase = Phase::Images;
        PageScan {
            request: request.clone(),
            phase,
        }
        .write(&mut bytes, id)
        .unwrap();
        let data = reply(Mode::PageImages, 7, id, &bytes);
        let mut expected = vec!["icon"];
        if mask & 1 != 0 {
            expected.push("sheet");
        }
        if mask & 2 != 0 {
            expected.push("attr");
        }
        assert_eq!(
            PageScan::read_names(&data[..], id, phase).unwrap().names,
            expected
        );
        request.resources.insert(
            "icon".into(),
            Resource::Image(include_bytes!("../../../tests/fixtures/pattern.png").to_vec()),
        );
        let frame = page(&request).unwrap();
        let (second, end, y) = match mask {
            0 => (68, 108, 47),
            2 => (48, 88, 47),
            _ => (28, 48, 16),
        };
        assert_eq!(frame.hit_test(second - 1, y), Some("first"));
        assert_eq!(frame.hit_test(second, y), Some("second"));
        assert_eq!(frame.hit_test(end - 1, y), Some("second"));
        assert_eq!(frame.hit_test(end, y), None);
        assert_eq!(frame.hit_test(9, 48), None);
        assert!(frame.rgba.chunks_exact(4).any(|p| p == [239, 106, 68, 255]));
        if mask & 1 == 0 {
            let pixel = (47 * 120 + 9) * 4;
            assert_eq!(
                &frame.rgba[pixel..pixel + 4],
                if mask == 0 {
                    &[255, 0, 0, 255]
                } else {
                    &[0, 0, 255, 255]
                }
            );
        }
        if mask == 0 {
            let id = Operation::new(1, 1, 2).unwrap();
            bytes.clear();
            RasterRequest {
                width: WINDOW.width,
                height: WINDOW.height,
                html: request.html,
                resources: request.resources,
            }
            .write(&mut bytes, id)
            .unwrap();
            let data = reply(Mode::Raster, 2, id, &bytes);
            let raster = RasterFrame::read(&data[..], id, WINDOW.width, WINDOW.height).unwrap();
            assert!(frame.rgba == raster.rgba);
            for x in 0..120 {
                assert_eq!(frame.hit_test(x, y), raster.hit_test(x, y));
            }
        }
    }
}

#[test]
fn nested_flex_depth_keeps_one_copy_and_refuses_excess() {
    let nested = |n| {
        page(&PageRequest {
            window: WINDOW,
            style_blocks: 0,
            html: format!("<style>i{{display:flex}}</style>{}A", "<i>".repeat(n)).into_bytes(),
            resources: Default::default(),
        })
    };
    let one = nested(1).unwrap();
    for depth in [253, 254] {
        assert!(one == nested(depth).unwrap());
    }
    assert!(matches!(
        nested(255),
        Err(Error::Rejected(Failure::Document))
    ));
}

#[test]
fn oversized_words_cannot_disappear_during_shrink() {
    let render = |n| {
        page(&PageRequest {
            window: WINDOW,
            style_blocks: 0,
            html: format!(
                "<main style='display:flex'><span>{}</span><span>X</span></main>",
                "i".repeat(n)
            )
            .into_bytes(),
            resources: Default::default(),
        })
    };
    for size in [4095, 4096] {
        assert!(render(size).is_ok());
    }
    assert!(matches!(
        render(4097),
        Err(Error::Rejected(Failure::Layout))
    ));
}
