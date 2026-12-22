use super::{Edges, Length::*, declaration::declarations, tests::style};

#[test]
fn sums_resolve_before_inheritance_and_clamp_only_the_final_padding() {
    let html = "<html style='font-size:20px'><div style='font-size:12px;
        margin:CALC(+1EM + 2ex - 2rem) auto calc(-1px - -2px);
        padding:calc(-2em + 1rem) calc(2rem - 3em)'>
        <p id=x style='font-size:30px;margin:inherit;padding:inherit;padding-left:2px'>";
    let x = style(html, "x");
    assert_eq!(x.margin, Edges::from([Px(-16.), Auto, Px(1.), Auto]));
    assert_eq!(x.padding, Edges::from([Px(0.), Px(4.), Px(0.), Px(2.)]));
}

#[test]
fn mixed_edges_retain_their_range_and_resolved_font_terms_through_the_cascade() {
    let page = "<style>div {margin:calc(25% - 1em)!important;padding:calc(1em - 25%)}
        </style><div style='font-size:20px;margin:3px'><p id=x
        style='margin:inherit;padding:inherit;font-size:10px'>";
    let x = style(page, "x");
    assert_eq!(
        x.margin,
        Edges::all(Calc {
            px: -20.,
            percent: 25.,
            nonnegative: false
        })
    );
    assert_eq!(
        x.padding,
        Edges::all(Calc {
            px: 20.,
            percent: -25.,
            nonnegative: true
        })
    );
}

#[test]
fn calc_is_scoped_to_edges_and_rejects_incomplete_or_unsupported_sums() {
    for value in [
        "",
        "1px +",
        "1px +2px",
        "1px- 2px",
        "1px/**/+ 2px",
        "1px +/**/2px",
        "1px + 0",
        "0",
        "2",
        "0% 2px",
        "+ 2px",
        "1em * 3",
        "1px / 0",
        "calc(1px)",
        "(2em)",
        "auto",
        "1deg",
        "1px + 1vw",
        "1px,2px",
        "1e999px",
        "1e308em + 1e308em",
        "1px; color:red",
    ] {
        let css = format!("margin:1px calc({value}) 3px!important");
        assert!(declarations(&css).is_empty(), "{css}");
    }
    for css in [
        "width:calc(1px)",
        "height:calc(1px)",
        "border:calc(1px) solid",
        "font-size:calc(1em)",
        "line-height:calc(1em)",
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
    assert_eq!(x.margin, Edges::all(Px(5.)));
    assert_eq!(x.padding, Edges::all(Px(10.)));
    assert_eq!(x.width, Px(9.));
}

#[test]
fn over_budget_sums_leave_the_prior_edge_and_following_declaration_intact() {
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
    let page = format!("<div id=x style='margin:7px;margin:calc({args});padding:5px'>");
    let x = style(&page, "x");
    assert_eq!(x.margin, Edges::all(Px(expected)));
    assert_eq!(x.padding, Edges::all(Px(5.)));
}
