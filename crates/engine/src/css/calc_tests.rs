use super::{Edges, Length::*, declaration::declarations, tests::style};

#[test]
fn sums_resolve_before_inheritance_and_clamp_only_the_final_padding() {
    let html = "<html style='font-size:20px'><div style='font-size:12px;
        margin:CALC(+1EM + 2ex - 2rem) auto calc(-1px - -2px);
        padding:calc(-2em + 1rem) calc(2rem - 3em)'>
        <p id=x style='font-size:30px;margin:inherit;padding:inherit;padding-left:2px'>";
    let x = style(html, "x");
    assert_eq!(x.margin(), Edges::from([Px(-16.), Auto, Px(1.), Auto]));
    assert_eq!(x.padding(), Edges::from([Px(0.), Px(4.), Px(0.), Px(2.)]));
}

#[test]
fn mixed_edges_retain_their_range_and_resolved_font_terms_through_the_cascade() {
    let page = "<style>div {margin:calc(25% - 1em)!important;padding:calc(1em - 25%)}
        </style><div style='font-size:20px;margin:3px'><p id=x
        style='margin:inherit;padding:inherit;font-size:10px'>";
    let x = style(page, "x");
    assert_eq!(
        x.margin(),
        Edges::all(Calc {
            px: -20.,
            percent: 25.,
            nonnegative: false
        })
    );
    assert_eq!(
        x.padding(),
        Edges::all(Calc {
            px: 20.,
            percent: -25.,
            nonnegative: true
        })
    );
}

#[test]
fn calc_rejects_incomplete_sums_and_unsupported_properties() {
    for value in [
        "",
        "1px +",
        "1px +2px",
        "1px- 2px",
        "1px/**/+ 2px",
        "1px +/**/2px",
        "1px + 0",
        "0% 2px",
        "+ 2px",
        "1px / 0",
        "calc(1px)",
        "auto",
        "1deg",
        "1px + 1vw",
        "1px,2px",
        "1e999px",
        "1e308em + 1e308em",
        "1px; color:red",
    ] {
        for css in [
            format!("margin:1px calc({value}) 3px!important"),
            format!("width:calc({value})"),
            format!("height:calc({value})"),
            format!("line-height:calc({value})!important"),
        ] {
            assert!(declarations(&css).is_empty(), "{css}");
        }
    }
    // The expanded grammar applies only to line height.
    for (args, pixels) in [("0", 0.), ("2", 32.), ("1em * 3", 48.), ("(2em)", 32.)] {
        let css = format!("margin:1px calc({args}) 3px!important");
        assert!(declarations(&css).is_empty(), "{css}");
        let page =
            format!("<div id=x style='line-height:17px;line-height:calc({args})!important'>");
        assert_eq!(style(&page, "x").line_height, pixels, "{args}");
    }
    for css in [
        "width:calc(1px) 2px",
        "height:calc(2px * 2)",
        "border:calc(1px) solid",
        "font-size:calc(1em)",
        "line-height:calc(1em) 2px",
        "line-height:calc(1em",
        "line-height:1ex",
        "margin:1ex",
        "padding:calc(1px) -1px",
        "margin-left:calc(1px) 0",
        "padding:calc (1px)",
        "padding:calc/**/(1px)",
        "padding:calc(1px)extra",
        "padding:calc(1px",
    ] {
        assert!(declarations(css).is_empty(), "{css}");
    }
    let x = style(
        "<div id=x style='margin:5px;margin:calc(1px) calc(2% + 1);
        padding:calc(.5em /*x*/ + /*y*/ 2px);width:9px'>",
        "x",
    );
    assert_eq!(x.margin(), Edges::all(Px(5.)));
    assert_eq!(x.padding(), Edges::all(Px(10.)));
    assert_eq!(x.width(), Px(9.));
}

#[test]
fn over_budget_sums_preserve_prior_values_and_following_declarations() {
    for count in [31, 32, 33] {
        let args = vec!["1px"; count].join(" + ");
        check_limit(&args, if count <= 32 { count as f64 } else { 7. });
    }
    for bytes in [1023, 1024, 1025] {
        let args = format!("1px{}", " ".repeat(bytes - 3));
        check_limit(&args, if bytes <= 1024 { 1. } else { 7. });
    }
}

fn check_limit(args: &str, expected: f64) {
    let page = format!(
        "<div id=x style='margin:7px;margin:calc({args});
         width:7px;width:calc({args});height:7px;height:calc({args});
         line-height:7px;line-height:calc({args});padding:5px'>"
    );
    let x = style(&page, "x");
    assert_eq!(x.margin(), Edges::all(Px(expected)));
    assert_eq!(x.width(), Px(expected));
    assert_eq!(x.height(), Px(expected));
    assert_eq!(x.line_height, expected);
    assert_eq!(x.padding(), Edges::all(Px(5.)));
}

#[test]
#[cfg(target_pointer_width = "64")]
fn computed_storage_fits_the_pre_calc_style_budget() {
    // At the node limit, each extra byte also widens unoccupied map buckets.
    // Use the 64-bit fixture baseline as a ceiling, independent of field order.
    let bytes = size_of::<super::Computed>();
    assert!(bytes <= 232, "computed style uses {bytes} bytes");
}

#[test]
fn distinct_edge_units_and_fractional_coefficients_survive_parent_removal() {
    // The helper drops the DOM and the remaining styles before returning.
    // A clone must still own both coefficients after its source is dropped.
    let html = "<div style='width:31.123456789%;height:8.000000001px;
        margin:auto 12.345678901% calc(3.000000001% - 4.000000001px) -2px;
        padding:calc(1px - 2%) 3px 4% calc(5.000000001px + 6.000000001%)'>
        <p id=x style='width:inherit;height:inherit;margin:inherit;padding:inherit'>";
    let x = style(html, "x").clone();
    assert_eq!(x.width(), Percent(31.123456789));
    assert_eq!(x.height(), Px(8.000000001));
    let calc = |px, percent, nonnegative| Calc {
        px,
        percent,
        nonnegative,
    };
    assert_eq!(
        x.margin(),
        Edges::from([
            Auto,
            Percent(12.345678901),
            calc(-4.000000001, 3.000000001, false),
            Px(-2.)
        ])
    );
    assert_eq!(
        x.padding(),
        Edges::from([
            calc(1., -2., true),
            Px(3.),
            Percent(4.),
            calc(5.000000001, 6.000000001, true)
        ])
    );
}

#[test]
fn dimensions_keep_both_coefficients_and_do_not_change_other_axis_bits() {
    let page = "<!doctype html><html style='font-size:20px'><div style='font-size:12px;\
        width:calc(43.125% - 2em);height:calc(1rem + 25% - 25%)'>\
        <li id=x style='width:inherit;height:inherit;font-size:8px;vertical-align:text-bottom;\
        list-style-position:inside;box-sizing:border-box;opacity:.5'>";
    let x = style(page, "x").clone();
    let dim = |px, percent| Calc {
        px,
        percent,
        nonnegative: true,
    };
    assert_eq!(x.width(), dim(-24., 43.125));
    assert_eq!(x.height(), dim(20., 0.));
    assert_eq!(x.vertical_align(), super::VerticalAlign::TextBottom);
    assert!(x.list_inside());
    assert_eq!(x.box_sizing(), super::BoxSizing::BorderBox);
    assert_eq!(x.opacity(), 0.5);
    let frame = x.collapsed_frame(Edges::all(0.));
    assert_eq!(frame.width(), x.width());
    assert_eq!(frame.height(), x.height());
}

#[test]
fn fixed_sums_keep_plain_storage_and_the_next_query_basis() {
    let page = "<!doctype html><main id=x style='width:calc(1px);height:calc(1px)'></main>\
      <main style='width:200px'><div style='width:calc(50% - 10px);container-type:inline-size'>\
      <span id=y style='line-height:15px;line-height:calc(10cqw)'></span></div></main>";
    let x = style(page, "x");
    assert_eq!((x.width(), x.height()), (Px(1.), Px(1.)));
    assert!(x.effects().is_none());
    assert_eq!(style(page, "y").line_height, 9.);
}
