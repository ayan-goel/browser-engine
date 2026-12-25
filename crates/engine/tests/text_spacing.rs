//! One observation is a complete frame and hit map against explicit geometry.
use engine::{
    css,
    html::parse,
    image::Images,
    layout::Scene,
    paint::{Painter, View},
    styled,
};
use std::collections::HashSet;

#[path = "text_spacing/cases.rs"]
mod cases;
use cases::CASES;

const WIDTH: usize = 120;
const HEIGHT: usize = 96;
// `s`, `u` and `p` only spell margins in references. Reset their defaults.
const SHEET: &str = "body{margin:0;font:20px/24px serif;color:black}a{color:black;text-decoration:none}\
    s,u,p{display:inline;margin:0;text-decoration:none}s{margin-right:3px}u{margin-right:-1px}p{margin-right:5px}";

fn render(fragment: &str) -> (Scene, Vec<u8>) {
    let html = format!("<!doctype html><style>{SHEET}</style><body>{fragment}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut painter = Painter::new().unwrap();
    let scene = styled::layout(&doc, &styles, WIDTH as f64, &|s, f| painter.measure(s, f));
    let view = View {
        width: WIDTH,
        height: HEIGHT,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let pixels = painter.render(&scene, &Images::default(), view).unwrap();
    (scene, pixels)
}

fn hits(scene: &Scene) -> Vec<Option<&str>> {
    (0..WIDTH * HEIGHT)
        .map(|i| {
            let (x, y) = ((i % WIDTH) as f64 + 0.5, (i / WIDTH) as f64 + 0.5);
            scene.hit_test(x, y).map(|link| scene.links[link].as_str())
        })
        .collect()
}

#[test]
fn authored_text_spacing_matrix() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = 0;
    for (name, source, reference) in CASES {
        assert!(names.insert(name) && sources.insert(source));
        // A reference that uses a tested property could repeat its mistake.
        for property in [
            "letter-spacing",
            "word-spacing",
            "text-transform",
            "text-indent",
        ] {
            assert!(!reference.contains(property), "{name}");
        }
        let (actual, pixels) = render(source);
        let (expected, ink) = render(reference);
        assert!(
            ink.chunks(4).any(|p| p == [0, 0, 0, 255]),
            "{name} is blank"
        );
        let same = [
            pixels == ink,
            hits(&actual) == hits(&expected),
            actual.height == expected.height,
        ];
        if same != [true; 3] {
            failed += 1;
            eprintln!("{name}: pixels, hits and height agree {same:?}");
        }
    }
    eprintln!(
        "authored text spacing: {}/{} passed, {failed} failed, 0 skipped",
        CASES.len() - failed,
        CASES.len()
    );
    assert_eq!(failed, 0);
}

#[path = "text_spacing/controls.rs"]
mod controls;
