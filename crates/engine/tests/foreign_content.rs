//! One observation is a page with a drawing, a formula, a frame or a quirk,
//! compared with plain markup that writes out the same boxes.
use engine::{
    css,
    html::parse,
    image::Images,
    layout::{Paint, Scene},
    paint::{Painter, View},
    styled::{self, Picture},
};
use std::collections::HashSet;

#[path = "foreign_content/controls.rs"]
mod controls;
#[path = "foreign_content/graphics.rs"]
mod graphics;
#[path = "foreign_content/quirks.rs"]
mod quirks;

/// Name, page, reference.
type Case = (&'static str, &'static str, &'static str);

const HEIGHT: usize = 400;

/// Images are 20 by 10 px unless a page sizes them.
fn render(html: &str, width: f64) -> Scene {
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let picture = Picture {
        index: 0,
        width: 20,
        height: 10,
    };
    let measure =
        |text: &str, font: engine::layout::Font| text.chars().count() as f64 * font.size / 2.;
    // Only images arrive. A drawing without a painter keeps its place.
    let image = |id| match &doc.get(id)?.kind {
        engine::html::NodeKind::Element { name, .. } => (name == "img").then_some(picture),
        _ => None,
    };
    styled::with_images(&doc, &styles, width, &measure, &image)
}

fn pixels(scene: &Scene, width: usize) -> Vec<u8> {
    let view = View {
        width,
        height: HEIGHT,
        scroll: 0.,
        scale: 1.,
        focus: None,
    };
    let mut images = Images::default();
    images
        .insert_rgba(20, 10, &[0, 90, 0, 255].repeat(200))
        .unwrap();
    Painter::new()
        .unwrap()
        .render(scene, &images, view)
        .unwrap()
}

type Run = (String, f64, f64, engine::layout::Font, Option<usize>);
type Observed = (Vec<Run>, f64, Vec<u8>);

fn observe(html: &str, width: usize) -> Observed {
    let scene = render(html, width as f64);
    let runs = scene.runs.iter();
    let runs = runs
        .map(|r| (r.text.clone(), r.x, r.y, r.font, r.link))
        .collect();
    let pixels = pixels(&scene, width);
    (runs, scene.height, pixels)
}

fn check(cases: &[Case], (page, plain): (&str, &str)) {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for &(name, source, reference) in cases {
        assert!(names.insert(name) && sources.insert(source), "{name}");
        let same = [240, 640].into_iter().all(|width| {
            let actual = observe(&format!("{page}{source}"), width);
            let expected = observe(&format!("{plain}{reference}"), width);
            assert!(expected.2.iter().any(|&b| b != 255), "{name} is blank");
            if actual != expected {
                println!(
                    "{name} at {width}: {:?} {} against {:?} {}",
                    actual.0, actual.1, expected.0, expected.1
                );
            }
            actual == expected
        });
        if !same {
            failed.push(name);
        }
    }
    println!("{} of {} matched", cases.len() - failed.len(), cases.len());
    assert!(failed.is_empty(), "{failed:?}");
}
