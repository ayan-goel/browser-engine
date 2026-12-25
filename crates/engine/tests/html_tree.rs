//! One observation is a page with omitted or misnested tags, compared with
//! well-formed markup that states the tree the HTML Standard gives it.
use engine::{
    css,
    html::parse,
    image::Images,
    layout::Scene,
    paint::{Painter, View},
    styled,
};
use std::collections::HashSet;

#[path = "html_tree/flow.rs"]
mod flow;
#[path = "html_tree/page.rs"]
mod page;
#[path = "html_tree/tables.rs"]
mod tables;

/// Name, page, reference.
type Case = (&'static str, &'static str, &'static str);

// Borders and colors make a misplaced box visible even without text.
const BASE: &str = "<!doctype html><style>body{margin:0;line-height:20px}table{background:silver}\
    td,th{border:1px solid blue}p{background:yellow}li{border:1px solid lime}\
    div{border:1px solid red;padding:2px}</style>";

const HEIGHT: usize = 260;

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

type Run = (String, f64, f64, engine::layout::Font, Option<usize>);
type Observed = (Vec<Run>, Vec<String>, f64, Vec<u8>);

fn observe(html: &str, width: usize) -> Observed {
    let scene = render(html, width as f64);
    let runs = scene
        .runs
        .iter()
        .map(|r| (r.text.clone(), r.x, r.y, r.font, r.link))
        .collect();
    let pixels = pixels(&scene, width);
    (runs, scene.links, scene.height, pixels)
}

fn check(cases: &[Case]) {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for &(name, source, reference) in cases {
        assert!(names.insert(name) && sources.insert(source), "{name}");
        assert_ne!(source, reference, "{name}");
        let same = [160, 640].into_iter().all(|width| {
            let actual = observe(&format!("{BASE}{source}"), width);
            let expected = observe(&format!("{BASE}{reference}"), width);
            // A blank pair would match without showing anything.
            assert!(expected.3.iter().any(|&b| b != 255), "{name} is blank");
            if actual != expected {
                println!(
                    "{name} at {width}: {:?} {} against {:?} {}",
                    actual.0, actual.2, expected.0, expected.2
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
