//! Authored controls use deterministic advances so every border box is independent of font data.
use engine::{
    css, html,
    layout::{Rect, Scene},
    styled,
};
use std::collections::HashSet;

fn scene(source: &str, width: f64) -> Scene {
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| panic!("unexpected sheet"));
    styled::with_images(
        &doc,
        &styles,
        width,
        &|s, _| {
            assert!(!s.contains("Q9"), "unmasked measurement");
            s.chars().count() as f64 * 8.
        },
        &|_| panic!("unexpected image"),
    )
}

#[test]
fn authored_controls() {
    // One observation per distinct source. Never print the supplied markup
    // or actual runs on failure, including in the password cases.
    let cases = [
        ("empty", "<input>", 170, 26, ""),
        ("text", "<input value='A  B'>", 170, 26, "A  B"),
        (
            "lines",
            "<input type=Text value='a&#13;b&#10;c'>",
            170,
            26,
            "abc",
        ),
        ("small", "<input size=1 value=x>", 18, 26, "x"),
        ("zero", "<input size=0>", 170, 26, ""),
        ("upper", "<input size=256>", 2058, 26, ""),
        ("oversize", "<input size=257>", 170, 26, ""),
        (
            "password",
            "<input type=PassWord value='Q9é'>",
            170,
            26,
            "•••",
        ),
        (
            "masked",
            "<input type=password size=4 value='Q9&#10;λ'>",
            42,
            26,
            "•••",
        ),
        ("blank", "<input type=password>", 170, 26, ""),
        ("check", "<input type=checkbox value=unused>", 16, 16, ""),
        ("tick", "<input type=CHECKBOX checked=false>", 16, 16, ""),
        ("radio", "<input type=radio>", 16, 16, ""),
        ("dot", "<input type=RADIO checked>", 16, 16, ""),
        ("submit", "<input type=submit>", 66, 26, "Submit"),
        (
            "caption",
            "<input type=submit value='Go now'>",
            66,
            26,
            "Go now",
        ),
        ("empty caption", "<input type=submit value=''>", 18, 26, ""),
        ("button", "<input type=button value=Go>", 34, 26, "Go"),
        (
            "child",
            "<button value=ignore>  A  B </button>",
            42,
            26,
            "A B",
        ),
        ("disabled", "<button disabled>Go</button>", 34, 26, "Go"),
        (
            "content",
            "<input style='width:50%;height:16px;padding:2px'>",
            166,
            22,
            "",
        ),
        (
            "border",
            "<input style='box-sizing:border-box;width:50%;height:16px;padding:2px'>",
            160,
            16,
            "",
        ),
        (
            "floor",
            "<input style='box-sizing:border-box;width:1px;height:0;padding:4px' value=skip>",
            10,
            10,
            "",
        ),
        (
            "resize",
            "<input type=checkbox checked style='width:20px;height:8px;border:2px solid red'>",
            24,
            12,
            "",
        ),
    ];
    let mut names = HashSet::new();
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    for (name, source, width, height, text) in cases {
        assert!(names.insert(name) && seen.insert(source));
        let markup = format!("<body style='margin:0;line-height:20px'><a href=read>{source}</a>");
        let result = scene(&markup, 320.);
        let top = (20 - height).max(0);
        let rect = Rect {
            x: 0.,
            y: f64::from(top),
            width: f64::from(width),
            height: f64::from(height),
        };
        if result.link_bounds(0) != Some(rect)
            || result.hit_test(rect.width - 0.5, rect.y) != Some(0)
            || result.hit_test(rect.width, rect.y).is_some()
            || result.runs.len() != usize::from(!text.is_empty())
            || result
                .runs
                .iter()
                .any(|r| r.text != text || r.link != Some(0))
        {
            failures.push(name);
        }
    }
    assert_eq!(seen.len(), 24);
    println!(
        "Local form paint selected={}, passed={}, failed={}, skipped=0",
        seen.len(),
        seen.len() - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[path = "form_paint/replay.rs"]
mod replay;
