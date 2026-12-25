//! One observation compares an effect with a page that reaches the same
//! pixels, hits and layout through plain boxes and literal colors.
use engine::{css, html::parse, image::Images, layout::Scene, paint, styled};
use std::collections::HashSet;

#[path = "box_effects/blur.rs"]
mod blur;
#[path = "box_effects/opacity.rs"]
mod opacity;
#[path = "box_effects/shadow.rs"]
mod shadow;
#[path = "box_effects/visibility.rs"]
mod visibility;

struct Case {
    name: &'static str,
    /// Page with the effect, then the page without it.
    effect: &'static str,
    plain: &'static str,
}

const COUNT: usize = 53;
const WIDTH: usize = 160;
const HEIGHT: usize = 120;

fn render(body: &str) -> Scene {
    let html = format!(
        "<style>body{{margin:0;line-height:20px}}p{{margin:0}}b,i{{display:block;\
         width:40px;height:20px}}b{{background:black}}i{{background:red}}</style>{body}"
    );
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, WIDTH as f64, &|s, _| {
        10. * s.chars().count() as f64
    })
}

fn view(scale: f64, scroll: f64) -> paint::View {
    paint::View {
        width: (WIDTH as f64 * scale) as usize,
        height: (HEIGHT as f64 * scale) as usize,
        scale,
        scroll,
        focus: None,
    }
}

fn pixels(scene: &Scene) -> Vec<u8> {
    let mut painter = paint::Painter::new().unwrap();
    painter
        .render(scene, &Images::default(), view(1., 0.))
        .unwrap()
}

/// Everything layout decides, apart from the display items themselves.
fn layout(scene: &Scene) -> String {
    format!(
        "{:?} {:?} {:?} {}",
        scene.runs, scene.anchors, scene.links, scene.height
    )
}

fn compare(cases: &[Case]) -> usize {
    let mut failed = 0;
    for case in cases {
        let (scene, plain) = (render(case.effect), render(case.plain));
        let (left, right) = (pixels(&scene), pixels(&plain));
        let first = left.iter().zip(&right).position(|(a, b)| a != b);
        let hit = (0..WIDTH)
            .flat_map(|x| (0..HEIGHT).map(move |y| (x as f64, y as f64)))
            .find(|&(x, y)| {
                // Compare destinations, since a hidden link takes no index.
                let target = |s: &Scene| s.hit_test(x, y).map(|i| s.links[i].clone());
                target(&scene) != target(&plain)
            });
        if first.is_some() || hit.is_some() || layout(&scene) != layout(&plain) {
            failed += 1;
            let at = first.map(|i| (i / 4 % WIDTH, i / 4 / WIDTH, left[i], right[i]));
            eprintln!(
                "{}: pixel {at:?}, hit {hit:?}\n{}\n{}",
                case.name,
                layout(&scene),
                layout(&plain)
            );
        }
    }
    failed
}

#[test]
fn authored_box_effects_matrix() {
    let groups = [visibility::CASES, opacity::CASES, shadow::CASES];
    let mut names = HashSet::new();
    let mut count = 0;
    let mut failed = 0;
    for cases in groups {
        assert!(cases.iter().all(|case| names.insert(case.name)));
        count += cases.len();
        failed += compare(cases);
    }
    eprintln!(
        "authored box effects: {}/{count} passed, {failed} failed, 0 skipped",
        count - failed
    );
    assert_eq!((count, failed), (COUNT, 0));
}
