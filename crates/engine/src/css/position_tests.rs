use super::{Display, Length, declaration::declarations, tests::style};

#[test]
fn position_is_non_inherited_and_precedes_outer_role_adjustment() {
    let page = r"<style>
        #outer {position:absolute!important}
        #child {position:inherit}
        #reset {position:fixed;position:unset}
        #initial {position:absolute;position:initial}
        </style><span id=outer style='position:static'>
        <span id=child></span><span id=reset></span><span id=initial></span>
        <span id=rollback style='position:absolute;position:revert'></span>
        <span id=layer style='position:fixed;position:revert-layer'></span><span id=ordinary></span></span>
        <i style='display:run-in'><b id=grid style='position:fixed;display:inline-grid'></b></i>
        <i hidden id=hidden style='position:absolute'></i>
        <img id=image style='position:fixed;display:contents'>
        <div id=gone style='position:absolute;display:none'></div>";
    for id in ["outer", "child"] {
        assert_eq!(style(page, id).display, Display::Block, "{id}");
    }
    for id in ["reset", "initial", "ordinary", "rollback", "layer"] {
        assert_eq!(style(page, id).display, Display::Inline, "{id}");
    }
    assert_eq!(style(page, "grid").display, Display::Grid);
    for id in ["hidden", "image", "gone"] {
        assert_eq!(style(page, id).display, Display::None, "{id}");
    }
}

#[test]
fn position_rejects_whole_invalid_values_and_recovers() {
    assert_eq!(declarations("position:sticky").len(), 1);
    assert_eq!(declarations("position:relative").len(), 1);
    let relative = style("<span id=x style='position:fixed;position:relative'>", "x");
    assert_eq!(relative.display, Display::Inline);
    assert!(!relative.positioned());
    assert_eq!(
        style("<span id=x style='position:sticky'>", "x").display,
        Display::Inline
    );
    for value in ["FiXeD", r"\61 bsolute", " /**/ ABSOLUTE /**/"] {
        let page = format!("<span id=x style='position:{value}'>");
        assert_eq!(style(&page, "x").display, Display::Block);
    }
    for value in [
        "relative fixed",
        "sticky sticky",
        "abs/**/olute",
        "static fixed",
        "fixed()",
        "fixed,static",
        "initial auto",
        "inherit unset",
        "fixed!important junk",
        "fixed2",
    ] {
        let css = format!("position:{value}");
        assert!(declarations(&css).is_empty());
        let page = format!("<span id=x style='position:fixed;{css};width:37px'>");
        let result = style(&page, "x");
        assert_eq!(result.display, Display::Block, "{value}");
        assert_eq!(result.width(), Length::Px(37.));
    }
    let page = "<span id=x style='position:absolute;position:static'>";
    assert_eq!(style(page, "x").display, Display::Inline);
}

#[test]
fn position_percentages_do_not_claim_the_static_parents_query_width() {
    let page = "<div style='width:80px'><span style='position:fixed;width:50%;container-type:inline-size'>\
        <i id=x style='line-height:25px;line-height:calc(10cqw)'></i></span></div>";
    assert_eq!(style(page, "x").line_height, 25.);
}

#[test]
fn sticky_top_tracks_only_supported_block_start_values() {
    let page = "<!doctype html><div id=a style='position:sticky;inset-block:7px auto;\
        inset-inline:8px;inset-block-start:10%'></div>\
        <div id=b style='position:sticky;top:8px;inset-block:revert'></div>";
    let header = style(page, "a");
    assert_eq!(header.top(), Some(7.));
    assert_eq!(header.insets().top, Length::Percent(10.));
    assert_eq!(style(page, "b").top(), None);
}
