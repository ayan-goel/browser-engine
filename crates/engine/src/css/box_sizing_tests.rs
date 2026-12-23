use super::{BoxSizing::*, Length, declaration::declarations, tests::style};

#[test]
fn sizing_cascades_independently_of_dimensions_and_hidden_roles() {
    for (value, expected) in [
        (r"\62 order-box", BorderBox),
        ("CoNtEnT-BoX", ContentBox),
        (r"inh\65 rit", BorderBox),
        ("initial", ContentBox),
        ("unset", ContentBox),
        ("revert", ContentBox),
        ("revert-layer", ContentBox),
    ] {
        let prior = if expected == BorderBox {
            "content-box"
        } else {
            "border-box"
        };
        let html = format!(
            "<style>main{{box-sizing:border-box}}#x{{box-sizing:{prior}!important}}</style>\
             <main><div hidden id=x style='width:0%;BOX-SIZING:{value}!important;height:0'></div></main>"
        );
        let x = style(&html, "x");
        assert_eq!(x.box_sizing(), expected, "{value}");
        assert_eq!(
            (x.width(), x.height()),
            (Length::Percent(0.), Length::Px(0.))
        );
        assert_eq!(x.display, super::Display::None);
    }
    let html = "<style>div{box-sizing:border-box!important}</style>\
                <div id=x style='box-sizing:content-box'><span id=y></span></div>";
    assert_eq!(style(html, "x").box_sizing(), BorderBox);
    assert_eq!(style(html, "y").box_sizing(), ContentBox);
}

#[test]
fn invalid_sizing_preserves_the_prior_value_and_following_declaration() {
    for invalid in [
        "",
        "content",
        "padding-box",
        "border-box()",
        "border-/**/box",
        "content-box,",
        "content-box border-box",
        "initial content-box",
        "0",
        "inherit!important extra",
    ] {
        let css = format!("box-sizing:{invalid}!important");
        assert!(declarations(&css).is_empty(), "{invalid}");
        let html = format!("<div id=x style='box-sizing:border-box;{css};width:50%'>");
        let x = style(&html, "x");
        assert_eq!(
            (x.box_sizing(), x.width()),
            (BorderBox, Length::Percent(50.))
        );
    }
}

#[test]
fn content_queries_require_known_horizontal_padding_and_width() {
    for (parent, dimensions, expected) in [
        ("", "width:120px;padding:8px", 10.),
        ("width:400px", "width:50%;padding:calc(5% - 2px)", 16.),
        ("", "width:100px;padding:10%", 17.),
        ("", "width:2px;padding-top:10%", 0.),
        ("width:400px", "width:120px;position:fixed;padding:5%", 17.),
    ] {
        let html = format!(
            "<main style='{parent}'><section style='box-sizing:border-box;border:2px solid;\
             container-type:inline-size;{dimensions}'><i id=x style='line-height:17px;\
             line-height:calc(10cqw)'></i></section></main>"
        );
        assert_eq!(style(&html, "x").line_height, expected, "{dimensions}");
    }
}

#[test]
fn both_axis_tags_round_trip_at_zero_under_either_mode() {
    // Zero has the same coefficient in every representation. Reading
    // both axes catches a swapped or discarded tag even on empty boxes.
    let values = [
        ("auto", Length::Auto),
        ("0px", Length::Px(0.)),
        ("0%", Length::Percent(0.)),
    ];
    for (mode, sizing) in [("border-box", BorderBox), ("content-box", ContentBox)] {
        for (width, w) in values {
            for (height, h) in values {
                let page =
                    format!("<div id=x style='box-sizing:{mode};width:{width};height:{height}'>");
                let x = style(&page, "x");
                assert_eq!((x.box_sizing(), x.width(), x.height()), (sizing, w, h));
            }
        }
    }
}
