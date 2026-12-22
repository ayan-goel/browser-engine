use engine::css;
use engine::html::{self, NodeKind};

#[path = "wpt/corpus.rs"]
mod corpus;

use corpus::Case;

#[derive(Debug, PartialEq)]
enum Outcome {
    Pass,
    ExpectedFailure,
    UnexpectedFailure,
    UnexpectedPass,
}

#[test]
fn only_the_reviewed_mismatch_is_expected() {
    let cases = corpus::cases();
    let normal = &cases[6];
    let escaped = &cases[7];
    assert_eq!(classify(normal, 0x003366ff), Outcome::Pass);
    assert_eq!(classify(normal, 0xff0000ff), Outcome::UnexpectedFailure);
    assert_eq!(classify(escaped, 0xff0000ff), Outcome::ExpectedFailure);
    assert_eq!(classify(escaped, 0x003366ff), Outcome::UnexpectedPass);
    assert_eq!(classify(escaped, 0x000000ff), Outcome::UnexpectedFailure);
}

#[test]
fn pinned_css_colors() {
    let cases = corpus::cases();
    assert_eq!(cases.len(), 90);
    let mut selected = std::collections::HashSet::new();
    let mut passed = 0;
    let mut expected_failures = 0;
    let mut failures = 0;
    let mut unexpected_passes = 0;
    for case in &cases {
        assert!(selected.insert((case.file, case.line)), "duplicate vector");
        let actual = computed(case);
        let status = classify(case, actual);
        match status {
            Outcome::Pass => {
                passed += 1;
                continue;
            }
            Outcome::ExpectedFailure => expected_failures += 1,
            Outcome::UnexpectedFailure => failures += 1,
            Outcome::UnexpectedPass => unexpected_passes += 1,
        }
        println!(
            "{status:?} {}:{} {:?} expected #{:08x}, got #{actual:08x}",
            case.file,
            case.line,
            case.input,
            case.expected.unwrap_or(FALLBACK)
        );
    }
    println!(
        "CSS color vectors: selected={}, passed={passed}, expected failures={expected_failures}, \
         unexpected failures={failures}, unexpected passes={unexpected_passes}, skipped=0",
        cases.len()
    );
    assert_eq!(failures + unexpected_passes, 0, "review changed results");
    assert_eq!(expected_failures, 2, "missing expected failure cases");
}

const FALLBACK: u32 = 0x123456ff;

fn classify(case: &Case, actual: u32) -> Outcome {
    // The tokenizer currently rejects escaped function names, leaving the
    // inherited red. A different wrong color must still fail the suite.
    let escaped = case.file == "color-computed-rgb.html"
        && case.expected == Some(0x003366ff)
        && matches!(
            (case.line, case.input.as_str()),
            (49, r"r\gb(00, 51, 102)") | (50, r"r\67 b(00, 51, 102)")
        );
    match (escaped, actual) {
        (true, 0xff0000ff) => Outcome::ExpectedFailure,
        (true, 0x003366ff) => Outcome::UnexpectedPass,
        (false, color) if color == case.expected.unwrap_or(FALLBACK) => Outcome::Pass,
        _ => Outcome::UnexpectedFailure,
    }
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
    let document = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&document, &|_| panic!("unexpected stylesheet request"));
    styles
        .into_iter()
        .find_map(|(id, style)| {
            let NodeKind::Element { attributes, .. } = &document.get(id)?.kind else {
                return None;
            };
            (attributes.get("id")? == "target").then_some(style.color)
        })
        .expect("missing target")
}
