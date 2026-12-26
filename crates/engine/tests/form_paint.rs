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
        ("empty", "<input>", 168, 22, ""),
        ("text", "<input value='A  B'>", 168, 22, "A  B"),
        (
            "lines",
            "<input type=Text value='a&#13;b&#10;c'>",
            168,
            22,
            "abc",
        ),
        ("small", "<input size=1 value=x>", 16, 22, "x"),
        ("zero", "<input size=0>", 168, 22, ""),
        ("upper", "<input size=256>", 2056, 22, ""),
        ("oversize", "<input size=257>", 168, 22, ""),
        (
            "password",
            "<input type=PassWord value='Q9é'>",
            168,
            22,
            "•••",
        ),
        (
            "masked",
            "<input type=password size=4 value='Q9&#10;λ'>",
            40,
            22,
            "•••",
        ),
        ("blank", "<input type=password>", 168, 22, ""),
        ("check", "<input type=checkbox value=unused>", 13, 13, ""),
        ("tick", "<input type=CHECKBOX checked=false>", 13, 13, ""),
        ("radio", "<input type=radio>", 13, 13, ""),
        ("dot", "<input type=RADIO checked>", 13, 13, ""),
        ("submit", "<input type=submit>", 64, 22, "Submit"),
        (
            "caption",
            "<input type=submit value='Go now'>",
            64,
            22,
            "Go now",
        ),
        ("empty caption", "<input type=submit value=''>", 16, 22, ""),
        ("button", "<input type=button value=Go>", 32, 22, "Go"),
        (
            "child",
            "<button value=ignore>  A  B </button>",
            40,
            22,
            "A B",
        ),
        ("disabled", "<button disabled>Go</button>", 32, 22, "Go"),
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
            20,
            8,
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
        // A box shares the baseline of its line, which the replay suite
        // measures. Only the size and the hit edges are pinned here.
        let rect = result.link_bounds(0).unwrap_or_default();
        let left = match name {
            "check" | "tick" | "resize" => 4.,
            "radio" | "dot" => 5.,
            _ => 0.,
        };
        let end = left + f64::from(width);
        if (rect.x, rect.width) != (left, f64::from(width))
            || rect.height != f64::from(height)
            || result.hit_test(end - 0.5, rect.y) != Some(0)
            || result.hit_test(end, rect.y).is_some()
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
