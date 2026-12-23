use super::{
    Length,
    OverflowWrap::*,
    TextAlign,
    declaration::{Specified, declarations},
    tests::style,
};

#[test]
fn alias_shares_cascade_order_and_inherited_resets() {
    assert_eq!(style("<main id=x>", "x").overflow_wrap(), Normal);
    for (value, expected) in [
        ("normal", Normal),
        ("ANYWHERE", Anywhere),
        (r"break-\77 ord", BreakWord),
        ("initial", Normal),
        ("inherit", Anywhere),
        ("unset", Anywhere),
        ("revert", Anywhere),
        ("revert-layer", Anywhere),
    ] {
        let source = format!(
            "<style>body{{word-wrap:anywhere}}#x{{overflow-wrap:normal!important}}</style>\
            <div id=x style='WORD-WRAP:{value}!important;overflow-wrap:break-word;text-align:end;line-height:20px'><span id=y>Y</span></div>"
        );
        for id in ["x", "y"] {
            let result = style(&source, id);
            assert_eq!(result.overflow_wrap(), expected, "{value}");
            assert_eq!(result.text_align(), TextAlign::End);
            assert_eq!(result.line_height, 20.);
        }
    }
}

#[test]
fn invalid_values_drop_only_their_own_declaration() {
    for bad in [
        "",
        "break-all",
        "anywhere normal",
        "any/**/where",
        "anywhere,",
        "break-word()",
        "1",
        "\"normal\"",
        "var(--w)",
    ] {
        let css = format!("word-wrap:{bad}!important");
        assert!(declarations(&css).is_empty());
        let input = format!("<p id=x style='overflow-wrap:break-word;{css};width:17px'>");
        let value = style(&input, "x");
        assert_eq!(
            (value.overflow_wrap(), value.width()),
            (BreakWord, Length::Px(17.))
        );
    }
}

#[cfg(target_pointer_width = "64")]
#[test]
fn specified_text_fits_existing_storage() {
    // Each cascade retains this temporary choice alongside the other
    // text settings. Preserve the 64-bit fixture budget from ADR 188.
    assert!(size_of::<Specified>() <= 592);
}
