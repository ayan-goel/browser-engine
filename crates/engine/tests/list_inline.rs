//! One observation is a page that relies on list markers, text lines or box
//! alignment, compared with unknown elements that write the same geometry
//! out. The reference side has no list item, no decorated text and no
//! `align`. Inline placement compares with coordinates worked out by hand.
use engine::{
    css,
    html::parse,
    image::Images,
    layout::{Font, Scene},
    paint::{Painter, View},
    styled,
};
use std::collections::HashSet;

#[path = "list_inline/align.rs"]
mod align;
#[path = "list_inline/controls.rs"]
mod controls;
#[path = "list_inline/lines.rs"]
mod lines;
#[path = "list_inline/lists.rs"]
mod lists;
#[path = "list_inline/loose.rs"]
mod loose;
#[path = "list_inline/shift.rs"]
mod shift;

/// Name, page, reference.
type Case = (&'static str, &'static str, &'static str);

const BASE: &str = "<style>body{margin:0;line-height:20px}</style>";

// Text advances 10 px per character. A marker ends 8 px, half its font
// size, before the item, so `m1` hangs one character and `m2` two.
const EXPLICIT: &str = "<style>d{display:block}l{display:block;margin:16px 0;padding-left:40px}\
    n{display:block;padding-left:40px}m1{margin:0 8px 0 -18px}m2{margin:0 8px 0 -28px}\
    m3{margin:0 8px 0 -38px}</style>";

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
    let mut painter = Painter::new().unwrap();
    painter.render(scene, &Images::default(), view).unwrap()
}

type Observed = (Vec<(String, f64, f64, Font)>, f64, Vec<u8>);

fn observe(html: &str, width: usize) -> Observed {
    let scene = render(html, width as f64);
    let runs = scene
        .runs
        .iter()
        .map(|r| (r.text.clone(), r.x, r.y, r.font))
        .collect();
    (runs, scene.height, pixels(&scene, width))
}

fn check(cases: &[Case], doctype: &str) {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for &(name, source, reference) in cases {
        assert!(names.insert(name) && sources.insert(source), "{name}");
        let same = [160, 640].into_iter().all(|width| {
            let actual = observe(&format!("{doctype}{BASE}{source}"), width);
            let expected = observe(&format!("{doctype}{BASE}{EXPLICIT}{reference}"), width);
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

const STANDARD: &str = "<!doctype html>";
