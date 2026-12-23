use engine::css;
use engine::html::{self, NodeKind};

#[path = "wpt/box_cases.rs"]
mod box_cases;
#[path = "wpt/boxes.rs"]
mod boxes;
#[path = "wpt/corpus.rs"]
mod corpus;
#[path = "wpt/display.rs"]
mod display;
#[path = "wpt/line_cases.rs"]
mod line_cases;
#[path = "wpt/line_height.rs"]
mod line_height;
#[path = "wpt/white_space.rs"]
mod white_space;

use corpus::Case;

const PRIOR: [u32; 2] = [0xff0000ff, 0x123456ff];

#[test]
fn escaped_names_use_the_same_reference_as_the_literal_name() {
    let cases = corpus::cases();
    for (case, name) in cases[6..9].iter().zip(["rgb", r"r\gb", r"r\67 b"]) {
        assert_eq!(case.input, format!("{name}(00, 51, 102)"));
        assert_eq!(case.expected, Some(0x003366ff));
        assert_eq!(computed(case, ""), 0x003366ff);
    }
}

#[test]
fn pinned_css_colors() {
    let cases = corpus::cases();
    assert_eq!(cases.len(), 142);
    let mut selected = std::collections::HashSet::new();
    let mut passed = 0;
    let mut unexpected = 0;
    for case in &cases {
        assert!(selected.insert((case.file, case.line)), "duplicate vector");
        let id = format!("{}:{} {:?}", case.file, case.line, case.input);
        // Red is the pinned parent's color and also the reference on lines 96
        // and 113. A distinct prior value exposes a dropped red declaration.
        let actual = [computed(case, ""), computed(case, "color:#123456;")];
        let expected = case.expected.map_or(PRIOR, |rgba| [rgba; 2]);
        if actual == expected {
            passed += 1;
        } else {
            unexpected += 1;
            println!("{id} unexpected result: expected {expected:08x?}, got {actual:08x?}");
        }
    }
    println!(
        "CSS color vectors: selected={}, passed={passed}, known failures=0, \
         unexpected results={unexpected}, skipped=0",
        cases.len()
    );
    assert_eq!((passed, unexpected), (142, 0));
}

#[test]
fn pinned_variables_follow_the_root_values_even_when_the_reference_is_inherited_red() {
    // A computed-invalid color inherits red even over an explicit prior color.
    // Mutate only the two root numbers in a separate copy to expose that path.
    let source = include_str!("../../../tests/wpt/color-computed-rgb.html");
    let changed = source
        .replace(": 500;", ": 31;")
        .replace(": -100;", ": 47;");
    let rows = corpus::cases();
    let variables: Vec<_> = rows
        .iter()
        .filter(|c| c.file == "color-computed-rgb.html" && matches!(c.line, 113 | 114))
        .collect();
    assert_eq!(variables.len(), 2);
    for (case, expected) in variables.into_iter().zip([0x1f0000ff, 0x2f4080ff]) {
        let page = changed.replace(
            r#"<div id="target">"#,
            &format!(r#"<div id="target" style="color:{}">"#, case.input),
        );
        assert_eq!(target_style(&page).color, expected);
    }
}

fn computed(case: &Case, fallback: &str) -> u32 {
    let target = format!(
        r#"<div id="target" style="{fallback}color:{};width:73px">"#,
        case.input
    );
    let page = if case.file == "color-computed-rgb.html" {
        let source = include_str!("../../../tests/wpt/color-computed-rgb.html");
        let marker = r#"<div id="target">"#;
        assert_eq!(source.matches(marker).count(), 1);
        source.replace(marker, &target)
    } else {
        format!(r#"<div style="color:rgb(255, 0, 0)">{target}</div></div>"#)
    };
    let style = target_style(&page);
    assert_eq!(style.width(), css::Length::Px(73.), "{}", case.input);
    style.color
}

fn target_style(page: &str) -> css::Computed {
    let document = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&document, &|_| panic!("unexpected stylesheet request"));
    styles
        .into_iter()
        .find_map(|(id, style)| {
            let NodeKind::Element { attributes, .. } = &document.get(id)?.kind else {
                return None;
            };
            (attributes.get("id")? == "target").then_some(style)
        })
        .expect("missing target")
}
