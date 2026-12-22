use engine::css;
use engine::html::{self, NodeKind};
use engine::image::Images;
use engine::layout::{Paint, Scene};
use engine::paint::{Painter, View};
use engine::styled::{self, Picture};
use protocol::{Operation, RasterFrame, RasterRequest, RasterTab, Resource};
use std::collections::BTreeMap;
use std::path::Path;

#[path = "pipeline.rs"]
mod pipeline;

const HTML: &[u8] = include_bytes!("../../../../tests/fixtures/color.html");
const SHEET: &str = include_str!("../../../../tests/fixtures/color.css");
const PICTURES: [(&str, &[u8]); 3] = [
    (
        "pattern.png",
        include_bytes!("../../../../tests/fixtures/pattern.png"),
    ),
    (
        "pattern.jpg",
        include_bytes!("../../../../tests/fixtures/pattern.jpg"),
    ),
    (
        "pattern.gif",
        include_bytes!("../../../../tests/fixtures/pattern.gif"),
    ),
];
// Fixed CSS pixels at scale one include the last link as well as all images.
const WIDTH: u16 = 1024;
const HEIGHT: u16 = 1800;

pub fn check(worker: &Path) {
    let mut resources = BTreeMap::from([("./color.css".into(), Resource::Sheet(SHEET.into()))]);
    for (name, bytes) in PICTURES {
        resources.insert(name.into(), Resource::Image(bytes.to_vec()));
    }
    let request = RasterRequest {
        width: WIDTH,
        height: HEIGHT,
        html: HTML.to_vec(),
        resources,
    };
    let response = pipeline::fetch(worker);
    assert_eq!(response, request);
    check_request(worker, request);
    check_request(worker, response);
}

fn check_request(worker: &Path, request: RasterRequest) {
    let mut tab = RasterTab::new(20, worker).unwrap();
    let id = Operation::new(20, 21, 22).unwrap();
    tab.start(id, request).unwrap();
    tab.finish(id).unwrap();
    check_frame(tab.frame().unwrap());
}

pub fn check_frame(frame: &RasterFrame) {
    let (scene, pixels) = reference();
    assert_eq!((frame.width, frame.height), (WIDTH, HEIGHT));
    assert_eq!(frame.rgba.len(), pixels.len());
    // Equality is exact on each host. Report one offset instead of dumping
    // either document's pixels when the comparison fails.
    let difference = frame.rgba.iter().zip(&pixels).position(|(a, b)| a != b);
    assert_eq!(difference, None, "first differing RGBA byte");
    check_link(frame, &scene);
    println!(
        "color.html matched {} RGBA bytes and the return link",
        pixels.len()
    );
}

fn reference() -> (Scene, Vec<u8>) {
    // Prepare the known fixtures directly in process. Do not reuse the
    // child's wire map, lazy decoding, clipping or hit-region conversion.
    let doc = html::parse([HTML], None).unwrap();
    let styles = css::compute(&doc, &|href| {
        assert_eq!(href, "./color.css");
        Some(SHEET)
    });
    let mut images = Images::default();
    let pictures = PICTURES.map(|(name, bytes)| {
        let index = images.decode(bytes).unwrap();
        let image = images.get(index).unwrap();
        (
            name,
            Picture {
                index,
                width: image.width,
                height: image.height,
            },
        )
    });
    let mut painter = Painter::new().unwrap();
    let scene = styled::with_images(
        &doc,
        &styles,
        WIDTH.into(),
        &|s, font| painter.measure(s, font),
        &|id| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            let src = attributes.get("src")?;
            pictures
                .iter()
                .find(|(name, _)| name == src)
                .map(|(_, pic)| *pic)
        },
    );
    assert_eq!(
        scene
            .items
            .iter()
            .filter(|item| matches!(item.paint, Paint::Image { .. }))
            .count(),
        3
    );
    assert!(
        scene
            .runs
            .iter()
            .any(|r| r.text.contains("A missing swatch"))
    );
    assert!(
        scene
            .items
            .iter()
            .any(|item| matches!(item.paint, Paint::Fill { color: 0x174e56ff }))
    );
    let view = View {
        width: WIDTH.into(),
        height: HEIGHT.into(),
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let rgba = painter.render(&scene, &images, view).unwrap();
    (scene, rgba)
}

fn check_link(frame: &RasterFrame, scene: &Scene) {
    assert_eq!(scene.links, ["index.html#navigation"]);
    let rect = scene.link_bounds(0).unwrap();
    let mut found = false;
    // Sample across both edges and the adjacent rows at pixel centers.
    let start = (rect.y.floor() as u16).saturating_sub(1);
    let end = ((rect.y + rect.height).ceil() as u16).min(HEIGHT - 1);
    for y in start..=end {
        for x in 0..WIDTH {
            let expected = scene
                .hit_test(f64::from(x) + 0.5, f64::from(y) + 0.5)
                .map(|i| scene.links[i].as_str());
            assert_eq!(frame.hit_test(x, y), expected, "pixel ({x}, {y})");
            found |= expected.is_some();
        }
    }
    assert!(found);
}
