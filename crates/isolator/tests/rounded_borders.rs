#![cfg(feature = "embedded")]

use protocol::{
    Operation, PageFrame, PageRequest, RasterFrame, RasterRequest, Resource, Window, render::Mode,
};

fn compare(mode: Mode, wire: u32, id: Operation, input: &[u8]) -> Vec<u8> {
    let mut native = Vec::new();
    protocol::render::serve(mode, id, input, &mut native).unwrap();
    let guest = isolator::serve(wire, id.ids(), input).unwrap();
    assert!(native == guest);
    guest
}

fn frame(request: &PageRequest) -> PageFrame {
    let id = Operation::new(1, 1, 8).unwrap();
    let mut bytes = Vec::new();
    request.write(&mut bytes, id).unwrap();
    PageFrame::read(&compare(Mode::Page, 8, id, &bytes)[..], id, request.window).unwrap()
}

#[test]
fn corners_expose_the_previous_link_only_outside_the_curve() {
    let sheet = "body{margin:0}a,div{display:block;box-sizing:border-box;width:10px;height:10px}\
        a{background:lime}div{margin-top:-10px;background:red;border:2px solid blue}";
    // An inert cover must block the lower link at exactly the painted
    // pixels. The attribute and style rules select different radii.
    let html = b"<link rel=stylesheet href=base><style>div{border-radius:30%}</style>\
        <a href=older></a><div style='border-radius:5px'></div>";
    for (mask, radius) in [(0, 5.), (1, 5.), (2, 3.), (3, 0.)] {
        let mut request = PageRequest {
            window: Window {
                width: 10,
                height: 10,
                offset: 0,
            },
            style_blocks: mask,
            html: html.to_vec(),
            resources: [("base".into(), Resource::Sheet(sheet.into()))].into(),
        };
        let page = frame(&request);
        if mask == 0 {
            let id = Operation::new(1, 1, 2).unwrap();
            let mut bytes = Vec::new();
            RasterRequest {
                html: html.to_vec(),
                width: 10,
                height: 10,
                resources: request.resources.clone(),
            }
            .write(&mut bytes, id)
            .unwrap();
            let legacy =
                RasterFrame::read(&compare(Mode::Raster, 2, id, &bytes)[..], id, 10, 10).unwrap();
            assert!(legacy.rgba == page.rgba);
            for y in 0..10 {
                for x in 0..10 {
                    assert_eq!(legacy.hit_test(x, y), page.hit_test(x, y));
                }
            }
        }
        request.window.offset = 3;
        let band = frame(&request);
        for y in 0..10u16 {
            for x in 0..10u16 {
                let a = f64::from(x.min(9 - x)) + 0.5;
                let b = f64::from(y.min(9 - y)) + 0.5;
                let d = (radius - a).max(0.).powi(2) + (radius - b).max(0.).powi(2);
                let outer = d <= radius * radius;
                let inner = a >= 2. && b >= 2. && d <= (radius - 2.).max(0.).powi(2);
                let expected = if !outer {
                    [0, 255, 0, 255]
                } else if inner {
                    [255, 0, 0, 255]
                } else {
                    [0, 0, 255, 255]
                };
                let i = 4 * usize::from(y * 10 + x);
                assert_eq!(&page.rgba[i..i + 4], expected, "{mask}: {x},{y}");
                let hit = (!outer).then_some("older");
                assert_eq!(page.hit_test(x, y), hit, "{mask}: {x},{y}");
                if y >= 3 {
                    assert_eq!(&band.rgba[i - 120..i - 116], expected);
                    assert_eq!(band.hit_test(x, y - 3), hit);
                }
            }
        }
    }
}

#[test]
fn repeated_curves_reject_excess_regions_and_recover() {
    use protocol::{Error, Failure};
    let draw = |count| {
        let style = "<style>body{margin:0}a{display:block;height:10px;border-radius:50%;background:blue}a:not(:first-child){margin-top:-10px}</style>";
        let request = PageRequest {
            window: Window {
                width: 10,
                height: 10,
                offset: 0,
            },
            html: format!("{style}{}", "<a href=x></a>".repeat(count)).into_bytes(),
            style_blocks: 0,
            resources: Default::default(),
        };
        let id = Operation::new(1, 2, 8).unwrap();
        let mut input = Vec::new();
        request.write(&mut input, id).unwrap();
        PageFrame::read(&compare(Mode::Page, 8, id, &input)[..], id, request.window)
    };
    // A 10 px disk has five distinct consecutive row spans. The 205th
    // overlapping link needs 1,025 records, one beyond the wire limit.
    let limit = draw(204).unwrap();
    assert_eq!(limit.hits.len(), 1020);
    assert!(matches!(draw(205), Err(Error::Rejected(Failure::Layout))));
    assert!(draw(204).unwrap() == limit);
}
