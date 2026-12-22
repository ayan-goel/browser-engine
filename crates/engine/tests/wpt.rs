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

const FALLBACK: u32 = 0x123456ff;

#[test]
fn escaped_names_use_the_same_reference_as_the_literal_name() {
    let cases = corpus::cases();
    for (case, name) in cases[6..9].iter().zip(["rgb", r"r\gb", r"r\67 b"]) {
        assert_eq!(case.input, format!("{name}(00, 51, 102)"));
        assert_eq!(case.expected, Some(0x003366ff));
        assert_eq!(computed(case), 0x003366ff);
    }
}

#[test]
fn pinned_css_colors() {
    let cases = corpus::cases();
    assert_eq!(cases.len(), 90);
    let mut selected = std::collections::HashSet::new();
    let mut failures = 0;
    for case in &cases {
        assert!(selected.insert((case.file, case.line)), "duplicate vector");
        let actual = computed(case);
        let expected = case.expected.unwrap_or(FALLBACK);
        if actual != expected {
            failures += 1;
            println!(
                "{}:{} {:?} expected #{expected:08x}, got #{actual:08x}",
                case.file, case.line, case.input
            );
        }
    }
    println!(
        "CSS color vectors: selected={}, passed={}, failed={failures}, skipped=0",
        cases.len(),
        cases.len() - failures
    );
    assert_eq!(failures, 0);
}

fn computed(case: &Case) -> u32 {
    // Invalid values must preserve a distinct prior declaration. Inheriting
    // the parent's red or resetting to initial black would both be errors.
    let fallback = if case.expected.is_none() {
        "color:#123456;"
    } else {
        ""
    };
    let page = format!(
        r#"<div id="container" style="color:rgb(255, 0, 0)">
             <div id="target" style="{fallback}color:{}"></div>
           </div>"#,
        case.input
    );
    target_style(&page).color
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
