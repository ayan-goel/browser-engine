use super::box_cases::{self, Case, Expected};
use engine::css::{Edges, Length, Length::*};

#[test]
fn pinned_margin_and_padding() {
    let cases = box_cases::cases();
    assert_eq!(cases.len(), 56);
    let mut failures = 0;
    for case in &cases {
        let (prior, expected) = reference(case);
        let page = format!(
            r#"<div id="target" style="{prior}{}:{};width:73px"></div>"#,
            case.property, case.input
        );
        let style = super::target_style(&page);
        let actual = (style.margin, style.padding);
        if actual != expected || style.width != Px(73.) {
            failures += 1;
            println!(
                "{}:{} {}:{} expected {expected:?} and 73px, got {actual:?} and {:?}",
                case.file, case.line, case.property, case.input, style.width
            );
        }
    }
    println!(
        "CSS box vectors: selected={}, passed={}, failed={failures}, skipped=0",
        cases.len(),
        cases.len() - failures
    );
    assert_eq!(failures, 0);
}

type BoxEdges = (Edges<Length>, Edges<Length>);

fn reference(case: &Case) -> (&'static str, BoxEdges) {
    let (name, side) = case.property.split_once('-').unwrap_or((case.property, ""));
    let values = match case.expected {
        Expected::Longhands(values) => values.map(length),
        Expected::Literal => literal(side, case.input),
        // Distinct prior values expose partial writes or resets on either property.
        // The following width declaration must still apply after an invalid input.
        Expected::Invalid => {
            return (
                "margin:51px 52px 53px 54px;padding:61px 62px 63px 64px;",
                (
                    edges([51., 52., 53., 54.].map(Px)),
                    edges([61., 62., 63., 64.].map(Px)),
                ),
            );
        }
    };
    let zero = edges([Px(0.); 4]);
    let expected = match name {
        "margin" => (edges(values), zero),
        "padding" => (zero, edges(values)),
        _ => panic!("unexpected property {}", case.property),
    };
    ("margin:0;padding:0;", expected)
}

// Map the WPT order independently of the engine's array conversion.
fn edges([top, right, bottom, left]: [Length; 4]) -> Edges<Length> {
    Edges {
        top,
        right,
        bottom,
        left,
    }
}

// The selected two-argument calls use the input as the reference. WPT
// supplies explicit longhands for all two- and three-value shorthands.
fn literal(side: &str, input: &str) -> [Length; 4] {
    if side.is_empty() {
        let values = input.split(' ').map(length).collect::<Vec<_>>();
        return match values.as_slice() {
            [value] => [*value; 4],
            [t, r, b, l] => [*t, *r, *b, *l],
            _ => panic!("unexpected reference {input}"),
        };
    }
    let mut values = [Px(0.); 4];
    let index = ["top", "right", "bottom", "left"]
        .iter()
        .position(|&name| name == side)
        .expect("unknown longhand");
    values[index] = length(input);
    values
}

fn length(value: &str) -> Length {
    let number = |n: &str| f64::from(n.parse::<i32>().unwrap());
    if value == "auto" {
        Auto
    } else if let Some(n) = value.strip_suffix('%') {
        Percent(number(n))
    } else {
        Px(number(value.strip_suffix("px").unwrap()))
    }
}
