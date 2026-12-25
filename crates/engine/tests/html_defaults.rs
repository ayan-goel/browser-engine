//! One observation is a page that relies on HTML defaults or legacy
//! attributes, compared with unknown elements that carry the same values as
//! ordinary CSS. The reference side never names an HTML table element.
use engine::{
    css,
    html::parse,
    image::Images,
    layout::Scene,
    paint::{Painter, View},
    styled,
};
use std::collections::HashSet;

#[path = "html_defaults/attributes.rs"]
mod attributes;
#[path = "html_defaults/controls.rs"]
mod controls;
#[path = "html_defaults/elements.rs"]
mod elements;
#[path = "support/loose.rs"]
mod loose;
#[path = "html_defaults/page.rs"]
mod page;

/// Name, page, reference.
type Case = (&'static str, &'static str, &'static str);

const BASE: &str = "<!doctype html><style>body{margin:0;line-height:20px}</style>";

// Every default is written out once here. Unknown elements start inline,
// with no edges, and stand in for the table elements.
const EXPLICIT: &str = "<style>t{display:table;border-spacing:2px;box-sizing:border-box}\
    r{display:table-row}g{display:table-row-group}\
    c,h{display:table-cell;padding:1px;vertical-align:middle}\
    h{font-weight:bold;text-align:center}k{display:table-column}q{display:table-column-group}\
    n{display:table-caption;text-align:center}d{display:block}</style>";

const HEIGHT: usize = 200;

fn render(html: &str, width: f64) -> Scene {
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, width, &|text, _| {
        text.chars().count() as f64 * 10.
    })
}

fn pixels(scene: &Scene, width: usize) -> Vec<u8> {
    let view = View {
        width,
        height: HEIGHT,
        scroll: 0.,
        scale: 1.,
        focus: None,
    };
    Painter::new()
        .unwrap()
        .render(scene, &Images::default(), view)
        .unwrap()
}

type Observed = (Vec<(String, f64, f64, engine::layout::Font)>, f64, Vec<u8>);

fn observe(html: &str, width: usize) -> Observed {
    let scene = render(html, width as f64);
    let runs = scene
        .runs
        .iter()
        .map(|r| (r.text.clone(), r.x, r.y, r.font))
        .collect();
    (runs, scene.height, pixels(&scene, width))
}

fn check(cases: &[Case]) {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for &(name, source, reference) in cases {
        assert!(names.insert(name) && sources.insert(source), "{name}");
        let same = [160, 640].into_iter().all(|width| {
            let actual = observe(&format!("{BASE}{source}"), width);
            let expected = observe(&format!("{BASE}{EXPLICIT}{reference}"), width);
            // A blank pair would match without showing anything.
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
