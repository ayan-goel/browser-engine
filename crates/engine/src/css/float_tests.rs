use super::{Display, Float, Length, declaration::declarations, tests::style};

#[test]
fn float_cascade_before_blockification_and_invalid_recovery() {
    for (value, expected) in [
        (r"\6c eft", Float::Left),
        ("RIGHT", Float::Right),
        ("none", Float::None),
        ("inherit", Float::Right),
        ("initial", Float::None),
        ("unset", Float::None),
        ("revert", Float::None),
        ("revert-layer", Float::None),
    ] {
        let page = format!(
            "<style>div{{float:right}} #x{{float:left!important}}</style>\
            <div><span id=x style='float:{value}!important;display:inline-flex'></span></div>"
        );
        let x = style(&page, "x");
        assert_eq!(x.float(), expected, "{value}");
        assert_eq!(
            x.display,
            if expected == Float::None {
                Display::InlineFlex
            } else {
                Display::Flex
            }
        );
    }
    for value in [
        "",
        "left right",
        "left left",
        "left,none",
        "none()",
        "center",
        "inline-start",
        "le/**/ft",
        "unset left",
    ] {
        let css = format!("float:{value}!important");
        assert!(declarations(&css).is_empty(), "{value}");
        let page = format!("<span id=x style='float:right;{css};width:31px'></span>");
        let x = style(&page, "x");
        assert_eq!((x.float(), x.width()), (Float::Right, Length::Px(31.)));
    }
}

#[test]
fn float_is_not_inherited_and_preserves_hidden_and_boxless_roles() {
    let html = "<div style='float:left;display:inline-grid'><span id=i style='display:inherit'></span>\
        <span id=h hidden style='float:right'></span><span id=b style='display:contents;float:left'></span>\
        <img id=p style='display:contents;float:right'></div>";
    assert_eq!(style(html, "i").float(), Float::None);
    assert_eq!(style(html, "i").display, Display::Grid);
    assert_eq!(style(html, "b").display, Display::Contents);
    assert_eq!(style(html, "h").display, Display::None);
    assert_eq!(style(html, "p").display, Display::None);
}

#[test]
fn float_and_text_flags_round_trip_together() {
    for (mode, side) in [
        ("left", Float::Left),
        ("right", Float::Right),
        ("none", Float::None),
    ] {
        let html = format!(
            "<span id=x style='white-space:preserve-breaks nowrap discard-inner discard-before discard-after;float:{mode}'>"
        );
        let x = style(&html, "x");
        assert_eq!(x.float(), side);
        assert_eq!(x.white_space(), super::WhiteSpace::PreserveBreaksNoWrap);
        assert_eq!(x.white_space_trim().keywords().count(), 3);
    }
}

#[test]
fn positioned_float_computes_to_none_before_inheritance() {
    for scheme in ["absolute", "fixed"] {
        for declarations in [
            format!("float:right!important;position:{scheme}"),
            format!("position:{scheme};float:left"),
        ] {
            let html = format!(
                "<span id=p style='{declarations}'><i id=x style='float:inherit'></i></span>"
            );
            let parent = style(&html, "p");
            assert_eq!(
                (parent.display, parent.float()),
                (Display::Block, Float::None)
            );
            let child = style(&html, "x");
            assert_eq!(
                (child.display, child.float()),
                (Display::Inline, Float::None)
            );
        }
    }
}
