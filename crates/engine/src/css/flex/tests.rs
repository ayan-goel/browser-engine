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
