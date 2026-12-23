use super::{Float, Length, LineHeight, TextAlign::*, declaration::declarations, tests::style};

#[test]
fn cascade_keeps_logical_names_and_resolves_inherited_resets() {
    assert_eq!(style("<main id=x>", "x").text_align(), Start);
    for (keyword, expected) in [
        ("start", Start),
        ("LEFT", Left),
        (r"c\65 nter", Center),
        ("right", Right),
        ("end", End),
        ("initial", Start),
        ("unset", End),
        ("inherit", End),
        ("revert", End),
        ("revert-layer", End),
    ] {
        let page = format!(
            "<style>body{{text-align:end}}#x{{text-align:left!important}}</style>\
            <div id=x style='TEXT-ALIGN:{keyword}!important;text-align:right'><b id=y>X</b></div>"
        );
        assert_eq!(style(&page, "x").text_align(), expected, "{keyword}");
        assert_eq!(style(&page, "y").text_align(), expected, "{keyword}");
    }
}

#[test]
fn unsupported_and_malformed_values_cannot_displace_a_winner() {
    for bad in [
        "",
        "justify",
        "match-parent",
        "left right",
        "right right",
        "end,",
        "start()",
        "l/**/eft",
        "unset end",
        "2px",
        "\"left\"",
        "var(--x)",
    ] {
        let css = format!("text-align:{bad}!important");
        assert!(declarations(&css).is_empty(), "{bad}");
        let page = format!("<p id=x style='text-align:center;{css};width:21px'>");
        let x = style(&page, "x");
        assert_eq!((x.text_align(), x.width()), (Center, Length::Px(21.)));
    }
}

#[test]
fn line_height_and_alignment_tags_round_trip_independently() {
    for (value, align) in [
        ("start", Start),
        ("left", Left),
        ("center", Center),
        ("right", Right),
        ("end", End),
    ] {
        for (css, height) in [
            ("normal", LineHeight::Normal),
            ("1.25", LineHeight::Factor(1.25)),
            ("20px", LineHeight::Px(20.)),
        ] {
            let page = format!(
                "<div id=x style='text-align:{value};line-height:{css};float:right;white-space:break-spaces discard-inner'>"
            );
            let x = style(&page, "x");
            assert_eq!((x.text_align(), x.computed_line_height()), (align, height));
            assert_eq!(x.float(), Float::Right);
            assert_eq!(x.white_space(), super::WhiteSpace::BreakSpaces);
            assert!(x.white_space_trim().inner());
        }
    }
}
