use super::box_cases::{self, Case, Expected};
use engine::css::{Edges, Length, Length::*};
use engine::{css, html, styled};

#[test]
fn pinned_margin_and_padding() {
    let cases = box_cases::cases();
    assert_eq!(cases.len(), 72);
    let mut failures = 0;
    let mut resolved = 0;
    for case in &cases {
        let (prior, expected) = reference(case);
        let page = format!(
            r#"<div id="target" style="{prior}{}:{};width:73px"></div>"#,
            case.property, case.input
        );
        let style = super::target_style(&page);
        let actual = if matches!(case.expected, Expected::Resolved(_)) {
            resolved += 1;
            used_edges(case)
        } else {
            (style.margin(), style.padding())
        };
        if actual != expected || style.width() != Px(73.) {
            failures += 1;
            println!(
                "{}:{} {}:{} expected {expected:?} and 73px, got {actual:?} and {:?}",
                case.file,
                case.line,
                case.property,
                case.input,
                style.width()
            );
        }
    }
    assert_eq!(resolved, 9);
    println!(
        "CSS box vectors: selected={}, passed={}, failed={failures}, skipped=0",
        cases.len(),
        cases.len() - failures
    );
    assert_eq!(failures, 0);
}

type BoxEdges = (Edges<Length>, Edges<Length>);

fn used_edges(case: &Case) -> BoxEdges {
    // Both pinned computed fixtures use a 200px containing width and 40px
    // font. Auto width exposes both horizontal margins in normal flow.
    // A nonzero prior value distinguishes zero clamping from rejection.
    let page = format!(
        r#"<body style="margin:0"><div style="font-size:40px;background:red;{0}:11px;{0}:{1}">
        <div style="height:1px;background:blue"></div></div>
        <div style="height:1px;background:green"></div>"#,
        case.property, case.input
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| panic!("unexpected stylesheet request"));
    let scene = styled::layout(&doc, &styles, 200., &|_, _| panic!("unexpected text"));
    let [outer, inner, next] = scene.items.as_slice() else {
        panic!("expected three blocks at {}:{}", case.file, case.line)
    };
    let (outer, inner) = (outer.bounds, inner.bounds);
    let margin = [
        outer.y,
        200. - outer.x - outer.width,
        next.bounds.y - outer.y - outer.height,
        outer.x,
    ];
    let padding = [
        inner.y - outer.y,
        outer.x + outer.width - inner.x - inner.width,
        outer.y + outer.height - inner.y - inner.height,
        inner.x - outer.x,
    ];
    (edges(margin.map(Px)), edges(padding.map(Px)))
}

fn reference(case: &Case) -> (&'static str, BoxEdges) {
    let (name, side) = case.property.split_once('-').unwrap_or((case.property, ""));
    let length = |s: &str| length(s, name == "padding");
    let values = match case.expected {
        Expected::Longhands(values) => values.map(length),
        Expected::Literal(value) | Expected::Resolved(value) => literal(side, value, length),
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

fn literal(side: &str, input: &str, length: impl Fn(&str) -> Length) -> [Length; 4] {
    if side.is_empty() {
        // Each pinned validity reference has at most one flat addition.
        // Keep the surrounding shorthand spaces separate from its operator.
        let grouped = input.replace(" + ", "+");
        let values = grouped.split(' ').map(length).collect::<Vec<_>>();
        return match values.as_slice() {
            [value] => [*value; 4],
            [v, h] => [*v, *h, *v, *h],
            [t, h, b] => [*t, *h, *b, *h],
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

fn length(value: &str, nonnegative: bool) -> Length {
    let number = |n: &str| f64::from(n.parse::<i32>().unwrap());
    if value == "auto" {
        Auto
    } else if let Some(n) = value.strip_suffix('%') {
        Percent(number(n))
    } else if let Some(sum) = value.strip_prefix("calc(") {
        // Only the valid calls need a computed-style oracle for addition.
        // Use the initial 16px font and the CSS half-em ex fallback.
        let (a, b) = sum.strip_suffix(')').unwrap().split_once('+').unwrap();
        let term = |s: &str| {
            if let Some(n) = s.trim().strip_suffix("em") {
                number(n) * 16.
            } else {
                number(s.trim().strip_suffix("ex").unwrap()) * 8.
            }
        };
        if let Some(percent) = a.trim().strip_suffix('%') {
            Calc {
                px: term(b),
                percent: number(percent),
                nonnegative,
            }
        } else {
            Px(term(a) + term(b))
        }
    } else {
        Px(number(value.strip_suffix("px").unwrap()))
    }
}
