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
                assert_eq!(x.auto_dimensions(), w == Length::Auto && h == Length::Auto);
                assert_eq!((x.box_sizing(), x.width(), x.height()), (sizing, w, h));
            }
        }
    }
}

#[test]
fn block_edges_keep_distinct_sides_and_resolve_the_bottom_margin_on_resize() {
    // Nonzero, asymmetric values expose swapped coefficients. A single
    // different unit must still use its own basis and range restriction.
    for (bottom, expected) in [
        ("-7px", [Some(-7.), Some(-7.)]),
        ("auto", [None, None]),
        ("5%", [Some(8.), Some(16.)]),
        ("calc(5% - 10px)", [Some(-2.), Some(6.)]),
    ] {
        let page =
            format!("<div id=x style='margin:1px 2px {bottom} 4px;padding:5px 6px 7px 8px'>");
        let x = style(&page, "x");
        let m = x.margin();
        assert_eq!([m.top, m.right, m.left], [1., 2., 4.].map(Length::Px));
        assert_eq!(x.padding(), [5., 6., 7., 8.].map(Length::Px).into());
        assert_eq!(x.bottom_margin(), m.bottom);
        for (basis, bottom) in [160., 320.].into_iter().zip(expected) {
            assert_eq!(x.bottom_margin().pixels(Some(basis)), bottom);
            let (margin, padding) = x.block_edges(basis);
            assert_eq!(margin, [Some(1.), Some(2.), bottom, Some(4.)].into());
            assert_eq!(padding, [5., 6., 7., 8.].into());
        }
    }
}

#[test]
fn a_mixed_padding_side_keeps_its_range_when_margins_are_pixels() {
    let x = style(
        "<div id=x style='padding:1px 2px 3px calc(5% - 10px)'>",
        "x",
    );
    for (basis, left) in [(160., 0.), (320., 6.)] {
        let (margin, padding) = x.block_edges(basis);
        assert_eq!(margin, [Some(0.); 4].into());
        assert_eq!(padding, [1., 2., 3., left].into());
    }
}
