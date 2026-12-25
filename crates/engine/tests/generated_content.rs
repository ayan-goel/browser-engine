//! One observation compares generated boxes with a document that writes the
//! same boxes out as ordinary elements.
use engine::{css, html::parse, image::Images, layout::Scene, paint, styled};
use std::collections::HashSet;

#[path = "generated_content/boxes.rs"]
mod boxes;
#[path = "generated_content/controls.rs"]
mod controls;
#[path = "generated_content/counters.rs"]
mod counters;

struct Case {
    name: &'static str,
    /// Shared rules, then the declarations of each generated box.
    rules: &'static str,
    before: &'static str,
    after: &'static str,
    /// The page, with `{b}` and `{a}` where each generated box belongs.
    body: &'static str,
    /// Text that the explicit elements hold in document order.
    texts: &'static [&'static str],
}

const COUNT: usize = 35;

fn render(rules: &str, body: &str) -> Scene {
    let html = format!("<style>body{{margin:0;line-height:20px}}{rules}</style>{body}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 160., &|s, _| 10. * s.chars().count() as f64)
}

fn generated(case: &Case) -> Scene {
    let rules = format!(
        "{}.t::before{{{}}}.t::after{{{}}}",
        case.rules, case.before, case.after
    );
    render(&rules, &case.body.replace("{b}", "").replace("{a}", ""))
}

fn explicit(case: &Case) -> Scene {
    // The replacement elements carry the same declarations. Content has no
    // effect on them, so their text comes only from the literal column. The
    // wrap mode keeps their runs apart from the text beside them, as the mark
    // does for generated ones. No case overflows, so it moves nothing.
    let rules = format!(
        "{}.b,.a{{overflow-wrap:break-word}}.b{{{}}}.a{{{}}}",
        case.rules, case.before, case.after
    );
    let mut texts = case.texts.iter();
    let mut html = String::new();
    let mut rest = case.body;
    while let Some(at) = rest.find('{') {
        let class = &rest[at + 1..at + 2];
        let text = texts.next().expect("one text for each generated box");
        html += &rest[..at];
        html += &format!("<span class={class}>{text}</span>");
        rest = &rest[at + 3..];
    }
    assert!(texts.next().is_none(), "{}", case.name);
    render(&rules, &(html + rest))
}

fn pixels(scene: &Scene) -> Vec<u8> {
    let view = paint::View {
        width: 160,
        height: 120,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let mut painter = paint::Painter::new().unwrap();
    painter.render(scene, &Images::default(), view).unwrap()
}

/// Drop the mark, which only the generated scene carries. Every other field
/// of an ordinary effect stays part of the comparison.
fn unmarked(mut scene: Scene) -> Scene {
    for run in &mut scene.runs {
        if let Some(effect) = &mut run.effect {
            effect.generated = false;
            if **effect == Default::default() {
                run.effect = None;
            }
        }
    }
    scene
}

#[test]
fn authored_generated_content_matrix() {
    let mut names = HashSet::new();
    let mut count = 0;
    let mut failed = 0;
    for case in boxes::CASES.iter().chain(counters::CASES) {
        assert!(names.insert(case.name));
        let scene = generated(case);
        let expected = explicit(case);
        let marked = scene.runs.iter().filter(|run| run.generated());
        let texts = case.texts.iter().filter(|text| !text.trim().is_empty());
        let mut equal = pixels(&scene) == pixels(&expected)
            && marked.count() >= texts.count()
            && !expected.runs.iter().any(|run| run.generated());
        for (x, y) in (0..160).flat_map(|x| (0..120).map(move |y| (x as f64, y as f64))) {
            equal &= scene.hit_test(x, y) == expected.hit_test(x, y);
        }
        let scene = unmarked(scene);
        count += 1;
        if !equal || scene != expected {
            failed += 1;
            eprintln!("{}: expected {expected:#?}, got {scene:#?}", case.name);
        }
    }
    eprintln!(
        "authored generated content: {}/{count} passed, {failed} failed, 0 skipped",
        count - failed
    );
    assert_eq!((count, failed), (COUNT, 0));
}
