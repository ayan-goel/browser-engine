use super::*;
use crate::css::{Length, declaration::declarations, tests::style};

fn px(n: f64) -> Breadth {
    Breadth::Size(Length::Px(n))
}

fn columns(value: &str) -> Option<Tracks> {
    let page = format!("<p id=x style='font-size:10px;grid-template-columns:{value}'>");
    style(&page, "x").grid()?.template[0].clone()
}

#[test]
fn track_lists_keep_each_side_and_compress_repetition() {
    use Breadth::*;
    let list = columns(
        "10px 20% 2FR auto min-content max-content minmax(1em,1fr) \
         minmax( auto , calc(1rem + 5%) )repeat(3,1px 2px)repeat(996,0)",
    );
    assert_eq!(list, None);
    let list = columns(
        "10px 20% 2FR auto min-content max-content minmax(1em,1fr) \
         minmax( auto , calc(1rem + 5%) )repeat(3,1px 2px)repeat(986,0)",
    )
    .unwrap();
    let percent = Size(Length::Percent(20.));
    let calc = Size(Length::Calc {
        px: 16.,
        percent: 5.,
        nonnegative: true,
    });
    let expected = [
        [px(10.), px(10.)],
        [percent, percent],
        [Auto, Flex(2.)],
        [Auto, Auto],
        [MinContent, MinContent],
        [MaxContent, MaxContent],
        [px(10.), Flex(1.)],
        [Auto, calc],
        [px(1.), px(1.)],
        [px(2.), px(2.)],
        [px(0.), px(0.)],
    ];
    assert_eq!(list.len(), expected.len());
    for (index, track) in expected.into_iter().enumerate() {
        assert_eq!(list.track(index), track, "{index}");
    }
    assert_eq!(
        list.runs()[8..],
        [(8..10, Repeat::Count(3)), (10..11, Repeat::Count(986))]
    );
    let fit = columns("5px repeat(auto-fit, minmax(20px, 1fr) 2%)").unwrap();
    assert_eq!(fit.runs()[1], (1..3, Repeat::Fit));
    assert!(columns("repeat(auto-fill,minmax(auto,3px))").is_some());
}

#[test]
fn unsupported_grid_values_are_rejected_as_a_unit() {
    for bad in [
        "10px -1px",
        "3",
        "1fr -1fr",
        "subgrid",
        "masonry",
        "none 1px",
        "1px inherit",
        "minmax(1fr,10px)",
        "minmax(1px)",
        "minmax(1px,2px,3px)",
        "minmax(1px 2px)",
        "minmax(1px,minmax(1px,2px))",
        "repeat(0,1px)",
        "repeat(-1,1px)",
        "repeat(1.5,1px)",
        "repeat(1001,1px)",
        "repeat(501,1px 1px)",
        "repeat(1000,1px) 1px",
        "repeat(99999999999,1px)",
        "repeat(2,)",
        "repeat(2)",
        "repeat(2 1px)",
        "repeat(2,repeat(2,1px))",
        "repeat(auto-fill,1fr)",
        "repeat(auto-fill,auto)",
        "repeat(auto-fill,minmax(auto,1fr))",
        "repeat(auto-fill,1px) 1fr",
        "repeat(auto-fill,1px) auto",
        "repeat(auto-fill,1px) repeat(auto-fit,1px)",
        "1px / 2px",
        "",
    ] {
        for name in ["columns", "rows"] {
            let css = format!("grid-template-{name}:{bad}");
            assert!(declarations(&css).is_empty(), "{css}");
        }
    }
    for bad in [
        "grid-auto-rows:none",
        "grid-auto-rows:repeat(2,1px)",
        "grid-auto-flow:row column",
        "grid-column:0",
        "grid-column:1.5",
        "grid-column:1px",
        "grid-column:span",
        "grid-column:span 0",
        "grid-column:span -2",
        "grid-column:span a",
        "grid-column:span 2 a",
        "grid-column:span span",
        "grid-column:a b",
        "grid-area:1 / 2 / 3 / 4 / 5",
        "grid-template-areas:'a b' 'c'",
        "grid-template:1px / 2px / 3px",
        "place-items:center nowhere",
        "grid-column:1 2",
        "grid-column:1 / 2 / 3",
        "grid-column:1 /",
        "grid-column:/ 1",
        "grid-column:1 / inherit",
        "grid-column-start:1 / 2",
        "grid-row-end:auto auto",
        "grid-foo:initial",
        "justify-items:auto",
        "justify-items:legacy",
        "justify-items:safe center",
        "justify-self:last baseline",
        "justify-self:space-between",
    ] {
        assert!(declarations(bad).is_empty(), "{bad}");
    }
    let page = "<p id=x style='grid-template-columns:7px;grid-template-columns:7px [a'>";
    let grid = style(page, "x").grid().cloned().unwrap();
    assert_eq!(grid.template[0].as_ref().unwrap().track(0), [px(7.); 2]);
}

#[test]
fn placement_reads_lines_spans_and_both_longhands() {
    use Line::*;
    for (value, expected) in [
        ("grid-column:2", [Number(2), Auto]),
        ("grid-column:-3 / span 2", [Number(-3), Span(2)]),
        ("grid-column:2 SPAN/auto", [Span(2), Auto]),
        ("grid-column:span 5000", [Span(1000), Auto]),
        ("grid-column:99999999999/1", [Number(i32::MAX), Number(1)]),
        ("grid-column:1/2;grid-column-end:initial", [Number(1), Auto]),
        (
            "grid-column:1/2;grid-column-start:span 3",
            [Span(3), Number(2)],
        ),
        ("grid-column:1/2;grid-column:3", [Number(3), Auto]),
    ] {
        let page = format!("<p id=x style='{value}'>");
        assert_eq!(
            style(&page, "x").grid().unwrap().lines[0],
            expected,
            "{value}"
        );
    }
}

#[test]
fn values_reset_without_storage_and_inherit_only_on_request() {
    let page = "<main style='font-size:10px;grid-template-rows:2em 1rem;grid-auto-columns:3px;\
        grid-auto-flow:column;grid-row:2/4;justify-items:right;justify-self:center'>\
        <p id=plain></p><p id=copy style='font-size:30px;grid-template-rows:inherit;\
        grid-auto-columns:inherit;grid-auto-flow:inherit;grid-row:inherit;\
        justify-items:inherit;justify-self:inherit'></p>\
        <p id=reset style='grid-template-columns:none;grid-auto-rows:auto;grid-row:unset;\
        justify-self:revert;grid-auto-flow:initial'></p>\
        <p id=undone style='grid-template-columns:5px;grid-template-columns:none'></p></main>";
    for id in ["plain", "reset", "undone"] {
        assert_eq!(style(page, id).grid(), None, "{id}");
    }
    assert!(style(page, "reset").effects().is_none());
    let copy = style(page, "copy").grid().cloned().unwrap();
    let rows = copy.template[1].as_ref().unwrap();
    assert_eq!([rows.track(0), rows.track(1)], [[px(20.); 2], [px(16.); 2]]);
    assert_eq!(copy.auto[0].as_ref().unwrap().track(0), [px(3.); 2]);
    assert_eq!((copy.items, copy.own), (Align::End, Align::Center));
    assert_eq!(
        (copy.flow, copy.lines[1]),
        (Flow::Column, [Line::Number(2), Line::Number(4)])
    );
}

#[test]
fn variables_expand_inside_nested_track_functions() {
    let page = "<main style='--w:20px;--n:2;--bad:red'>\
        <p id=a style='grid-template-columns:repeat(var(--n),minmax(var(--w),1fr))'></p>\
        <p id=b style='grid-template-columns:9px;grid-template-columns:var(--bad)'></p>\
        <p id=c style='grid-row:var(--n) / span var(--n)'></p></main>";
    let a = style(page, "a").grid().cloned().unwrap();
    let list = a.template[0].as_ref().unwrap();
    assert_eq!(list.runs(), [(0..1, Repeat::Count(2))]);
    assert_eq!(list.track(0), [px(20.), Breadth::Flex(1.)]);
    assert_eq!(style(page, "b").grid(), None);
    let c = style(page, "c").grid().unwrap().lines[1];
    assert_eq!(c, [Line::Number(2), Line::Span(2)]);
}

/// The edges of the item `x` inside a grid with these declarations.
fn placed(container: &str, item: &str) -> [[Line; 2]; 2] {
    let page = format!("<div style=\"display:grid;{container}\"><p id=x style='{item}'></div>");
    style(&page, "x")
        .grid()
        .map_or([[Line::Auto; 2]; 2], |g| g.lines)
}

#[test]
fn names_resolve_to_the_lines_of_the_container() {
    use Line::*;
    let areas = "grid-template-areas:'head head' 'side main'";
    let whole = |columns: [i32; 2], rows: [i32; 2]| [columns.map(Number), rows.map(Number)];
    assert_eq!(placed(areas, "grid-area:head"), whole([1, 3], [1, 2]));
    assert_eq!(placed(areas, "grid-area:main"), whole([2, 3], [2, 3]));
    assert_eq!(placed(areas, "grid-area:none-such"), [[Auto; 2]; 2]);
    assert_eq!(
        placed(areas, "grid-column:side/main")[0],
        [Number(1), Number(3)]
    );
    let lines = "grid-template-columns:[full-start] 1px [a] repeat(2,[b] 2px) [full-end]";
    assert_eq!(placed(lines, "grid-column:full")[0], [Number(1), Number(4)]);
    assert_eq!(
        placed(lines, "grid-column:a/b 2")[0],
        [Number(2), Number(3)]
    );
    assert_eq!(placed(lines, "grid-column:b -1")[0][0], Number(3));
    let filled = "grid-template-columns:[a] repeat(auto-fill,9px) [b] 3px [c]";
    assert_eq!(
        placed(filled, "grid-column:b/c")[0],
        [Number(-2), Number(-1)]
    );
    // An element without a box passes the names on.
    let page = format!(
        "<div style=\"display:grid;{areas}\"><div style='display:contents'>\
         <p id=x style='grid-area:side'></div></div>"
    );
    let grid = style(&page, "x").grid().cloned().unwrap();
    assert_eq!(grid.lines, whole([1, 2], [2, 3]));
}

#[test]
fn shorthands_set_both_axes() {
    let page = "<p id=x style='place-items:center end;place-content:space-between center;\
        grid-template:10px 1fr / 3px'>";
    let x = style(page, "x");
    let grid = x.grid().unwrap();
    assert_eq!((x.flex().items, grid.items), (Align::Center, Align::End));
    assert_eq!(
        (x.flex().lines, x.flex().justify),
        (crate::css::Content::Between, crate::css::Content::Center)
    );
    let lengths = [&grid.template[0], &grid.template[1]].map(|t| t.as_ref().unwrap().len());
    assert_eq!(lengths, [1, 2]);
}
