//! Details that ordinary pages lean on: stretched cards, breaks inside
//! words, pictures on a line, default sizes and form groups. One observation
//! is a page whose words must start where Chrome starts them.
use engine::{css, html::parse, layout::Scene, paint::Painter, styled};
use std::collections::HashSet;

#[path = "page_details/boxes.rs"]
mod boxes;
#[path = "page_details/controls.rs"]
mod controls;
#[path = "page_details/pictures.rs"]
mod pictures;
#[path = "page_details/stretch.rs"]
mod stretch;
#[path = "page_details/type.rs"]
mod type_sizes;
#[path = "page_details/words.rs"]
mod words;

type Case = (
    &'static str,
    &'static str,
    &'static [(&'static str, f64, f64)],
);

const BASE: &str = "<!doctype html><style>body{margin:0;font:16px/20px serif;width:600px}</style>";

fn render(html: &str) -> Scene {
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let painter = Painter::new().unwrap();
    styled::layout(&doc, &styles, 600., &painter.line_measure())
}

/// Browsers round each font's ascent, so centers can differ by a pixel. A
/// word that breaks after a hyphen counts where its first part starts.
fn starts(scene: &Scene, (word, x, center): (&str, f64, f64)) -> bool {
    let painter = Painter::new().unwrap();
    let measure = painter.line_measure();
    scene.runs.iter().any(|run| {
        let mut parts = run.text.match_indices(|c: char| c != ' ');
        (run.y + run.height / 2. - center).abs() < 1.1
            && parts.any(|(at, _)| {
                let part = run.text[at..].split(' ').next().unwrap();
                (word.starts_with(part) || part.starts_with(word))
                    && (run.x + measure(&run.text[..at], run.font) - x).abs() < 0.1
            })
    })
}

#[test]
fn authored_page_details() {
    let mut names = HashSet::new();
    let mut failed = Vec::new();
    let groups = [
        stretch::CASES,
        words::CASES,
        pictures::CASES,
        type_sizes::CASES,
        boxes::CASES,
    ];
    for &(name, body, expected) in groups.into_iter().flatten() {
        assert!(names.insert(name) && !expected.is_empty(), "{name}");
        let scene = render(&format!("{BASE}{body}"));
        let wrong: Vec<_> = expected
            .iter()
            .filter(|word| !starts(&scene, **word))
            .collect();
        if !wrong.is_empty() {
            println!("{name}: {wrong:?}");
            failed.push(name);
        }
    }
    println!("{} of {} matched", names.len() - failed.len(), names.len());
    assert!(failed.is_empty(), "{failed:?}");
}
