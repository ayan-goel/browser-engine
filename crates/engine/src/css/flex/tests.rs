use super::*;
use crate::css::{declaration::declarations, tests::style};

#[test]
fn alignment_values_reset_without_inheriting() {
    let page = "<div style='gap:4px 10%;justify-content:space-between;align-items:center'>\
        <p id=plain></p><p id=copy style='gap:inherit;justify-content:inherit;align-items:inherit'></p>\
        <p id=one style='font-size:10px;gap:2em;column-gap:1rem;align-self:first baseline'></p>\
        <p id=reset style='gap:5px;align-self:end;row-gap:initial;column-gap:unset;align-self:revert'></p></div>";
    assert_eq!(style(page, "plain").flex(), &INITIAL);
    assert!(style(page, "plain").effects().is_none());
    assert_eq!(style(page, "reset").flex(), &INITIAL);
    assert!(style(page, "reset").effects().is_none());
    let copy = style(page, "copy");
    assert_eq!(copy.flex().row_gap(None), 4.);
    assert_eq!(copy.flex().column_gap(Some(50.)), 5.);
    assert_eq!(copy.flex().column_gap(None), 0.);
    assert_eq!(copy.flex().justify, Content::Between);
    assert_eq!(copy.flex().items, Align::Center);
    let one = style(page, "one");
    assert_eq!(
        (one.flex().row_gap(None), one.flex().column_gap(None)),
        (20., 16.)
    );
    assert_eq!(one.flex().own, Align::Baseline);
}

#[test]
fn unsupported_alignment_is_rejected_as_a_unit() {
    for bad in [
        "gap:-1px",
        "gap:1px 2px 3px",
        "gap:1px inherit",
        "gap:auto",
        "gap:3",
        "row-gap:1px 2px",
        "column-gap:calc(1px + 2px)",
        "justify-content:safe center",
        "justify-content:baseline",
        "justify-content:center center",
        "align-items:auto",
        "align-items:last baseline",
        "align-items:firstbaseline",
        "align-items:unsafe end",
        "align-self:left",
        "align-self:space-between",
    ] {
        assert!(declarations(bad).is_empty(), "{bad}");
    }
    let page = r"<p id=x style='GAP:3px;gap:4px -1px;align-items:C\65nter;align-items:safe end'>";
    let value = style(page, "x");
    assert_eq!(value.flex().row_gap(None), 3.);
    assert_eq!(value.flex().items, Align::Center);
}

#[test]
fn gaps_substitute_variables_and_unset_an_invalid_result() {
    let page = "<main style='--g:6px;--bad:red'><p id=a style='gap:var(--g) var(--none,2px)'></p>\
        <p id=b style='gap:9px;gap:var(--bad)'></p></main>";
    let a = style(page, "a");
    assert_eq!(
        (a.flex().row_gap(None), a.flex().column_gap(None)),
        (6., 2.)
    );
    assert_eq!(style(page, "b").flex(), &INITIAL);
}

#[test]
fn shorthand_sets_every_flexible_component() {
    let px = |n| Basis::Size(Length::Px(n));
    for (value, grow, shrink, basis) in [
        ("none", 0., 0., Basis::Auto),
        ("auto", 1., 1., Basis::Auto),
        ("content", 1., 1., Basis::Content),
        ("initial", 0., 1., Basis::Auto),
        ("2", 2., 1., px(0.)),
        ("0", 0., 1., px(0.)),
        ("2 3", 2., 3., px(0.)),
        ("10px", 1., 1., px(10.)),
        ("2 1em", 2., 1., px(16.)),
        ("5% 2 0", 2., 0., Basis::Size(Length::Percent(5.))),
        (".5 0 0", 0.5, 0., px(0.)),
        ("0px 4", 4., 1., px(0.)),
    ] {
        let page = format!("<p id=x style='flex:7 7 7px;flex:{value}'>");
        let flex = style(&page, "x").flex().clone();
        assert_eq!(
            (flex.grow, flex.shrink, flex.basis),
            (grow, shrink, basis),
            "{value}"
        );
    }
    for bad in [
        "flex:",
        "flex:1 1 1",
        "flex:1 1 1 1",
        "flex:1 auto 1",
        "flex:-1",
        "flex:1px 2px",
        "flex:none 1",
        "flex:1 -1",
        "flex:1 inherit",
        "flex:1/2",
        "flex-grow:-1",
        "flex-grow:1px",
        "flex-shrink:1 1",
        "flex-basis:-1px",
        "flex-basis:1",
        "flex-basis:min-content",
        "flex-basis:calc(1px + 2px)",
    ] {
        assert!(declarations(bad).is_empty(), "{bad}");
    }
    let page = "<main style='flex:3 4 5px;--n:2'><p id=a style='flex:inherit;flex-shrink:unset'></p>\
        <p id=b style='flex:var(--n)'></p></main>";
    let a = style(page, "a").flex().clone();
    assert_eq!((a.grow, a.shrink, a.basis), (3., 1., px(5.)));
    assert_eq!(style(page, "b").flex().grow, 2.);
}

#[test]
fn direction_is_a_single_keyword_without_inheritance() {
    let page = r"<main style='flex-direction:COLUMN\2dreverse'><p id=a></p>
        <p id=b style='flex-direction:inherit;flex-direction:row column'></p></main>";
    assert_eq!(style(page, "a").flex().direction, Direction::Row);
    assert_eq!(style(page, "b").flex().direction, Direction::ColumnReverse);
    for bad in ["block", "column reverse", "row row", "1"] {
        assert!(declarations(&format!("flex-direction:{bad}")).is_empty());
    }
}

#[test]
fn flow_shorthand_resets_the_omitted_component() {
    use Direction::*;
    for (value, direction, wrap) in [
        ("flex-flow:wrap", Row, Wrap::Forward),
        ("flex-flow:wrap-reverse column", Column, Wrap::Reverse),
        ("flex-flow:column-reverse", ColumnReverse, Wrap::None),
        (
            "flex-direction:column;flex-wrap:wrap",
            Column,
            Wrap::Forward,
        ),
        (
            "flex-flow:column wrap;flex-direction:unset",
            Row,
            Wrap::Forward,
        ),
        ("flex-flow:column wrap;flex-flow:initial", Row, Wrap::None),
        ("flex-flow:row wrap;flex-flow:wrap wrap", Row, Wrap::Forward),
    ] {
        let flex = style(&format!("<p id=x style='{value}'>"), "x")
            .flex()
            .clone();
        assert_eq!((flex.direction, flex.wrap), (direction, wrap), "{value}");
    }
    for bad in [
        "flex-flow:",
        "flex-flow:row column",
        "flex-flow:row wrap wrap",
        "flex-flow:row inherit",
        "flex-wrap:row",
        "flex-wrap:balance",
        "flex-direction:wrap",
        "align-content:left",
        "align-content:baseline",
        "align-content:auto",
        "flex-order:1",
    ] {
        assert!(declarations(bad).is_empty(), "{bad}");
    }
    let page = "<main style='flex-flow:column wrap;align-content:end'>\
        <p id=x style='flex-flow:inherit;align-content:inherit'></p></main>";
    let flex = style(page, "x").flex().clone();
    assert_eq!(
        (flex.direction, flex.wrap, flex.lines),
        (Column, Wrap::Forward, Content::End)
    );
}
