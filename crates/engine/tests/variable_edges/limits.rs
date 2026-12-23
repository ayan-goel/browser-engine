use super::{link, render};
use engine::css::{Edges, Length::Px};

#[test]
fn substituted_sums_keep_the_operator_and_term_limits() {
    for count in [31, 32, 33] {
        // Splitting across definitions keeps each input legal. At 33 terms
        // the expanded sum crosses the component ceiling as well.
        let half = |n: usize| vec!["1px"; n].join(" + ");
        let source = format!(
            "--a:{};--b:{};padding:calc(var(--a) + var(--b))",
            half(16),
            half(count - 16)
        );
        let (doc, styles) = render(&source);
        assert_eq!(
            link(&doc, &styles).padding(),
            Edges::all(Px(if count <= 32 { count as f64 } else { 0. }))
        );
    }
    for expr in [
        "var(--space)+ 1px",
        "var(--space) +1px",
        "var(--space)px",
        "var(--space) * 2",
    ] {
        let (doc, styles) = render(&format!("padding:calc({expr})"));
        assert_eq!(link(&doc, &styles).padding(), Edges::all(Px(0.)));
    }
}

#[test]
fn computed_failure_cannot_claim_unrecognized_sides() {
    for name in [
        "margin-mid",
        "padding-inline-top",
        "border-bogus-style",
        "border-top-unknown",
        "width-foo",
    ] {
        let (doc, styles) = render(&format!("{name}:var(--missing);height:8px"));
        let item = link(&doc, &styles);
        assert_eq!(item.margin(), Edges::all(Px(3.)));
        assert_eq!(item.padding(), Edges::all(Px(4.)));
        assert_eq!(item.border_width, Edges::all(4.));
        assert_eq!(item.border_colors(), Edges::all(0xff0000ff));
        assert_eq!(item.height(), Px(8.));
    }
}

#[test]
fn expansion_budget_counts_repeated_spaces_before_shorthand_splitting() {
    for total in [127, 128, 129] {
        // Keep the definition below the limit. Two leading tokens in
        // the consumer cross the boundary only in the third observation.
        let gaps = " /**/".repeat(total - 4);
        let (doc, styles) = render(&format!("--pair:2px{gaps}3px;padding:1px var(--pair)"));
        let expected = if total <= 128 {
            [1., 2., 3., 2.]
        } else {
            [0.; 4]
        };
        assert_eq!(link(&doc, &styles).padding(), expected.map(Px).into());
    }
}
