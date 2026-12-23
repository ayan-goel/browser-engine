use super::{WhiteSpace::*, declaration::declarations, tests::style};

#[test]
fn mode_inherits_but_only_explicit_inheritance_copies_the_trim_flags() {
    let html = r"<style>div{white-space:preserve discard-inner discard-before nowrap!important}</style>
        <div id=x style='white-space:normal'><span id=a></span>
        <span id=b style='white-space:inherit'></span>
        <span id=c style='white-space:initial'></span>
        <span id=d style='white-space:discard-after;white-space:unset'></span>
        <span id=e style='white-space:nowrap;white-space-trim:inherit'></span>
        <span id=f style='white-space-trim:discard-after;white-space:preserve-breaks'></span>
        <span id=g style='white-space-trim:discard-after!important;white-space:pre-wrap'></span>
        <span id=h style='white-space:inherit;white-space-trim:unset'></span></div>";
    for (id, mode, trim) in [
        ("x", Pre, "discard-before discard-inner"),
        ("a", Pre, ""),
        ("b", Pre, "discard-before discard-inner"),
        ("c", Normal, ""),
        ("d", Pre, ""),
        ("e", NoWrap, "discard-before discard-inner"),
        ("f", PreLine, ""),
        ("g", PreWrap, "discard-after"),
        ("h", Pre, ""),
    ] {
        let computed = style(html, id);
        assert_eq!(computed.white_space(), mode, "{id}");
        assert_eq!(
            computed
                .white_space_trim()
                .keywords()
                .collect::<Vec<_>>()
                .join(" "),
            trim,
            "{id}"
        );
    }
}

#[test]
fn one_contiguous_trim_component_combines_with_supported_modes_only() {
    for value in [
        "discard-before wrap discard-inner",
        "discard-after preserve discard-before",
        "discard-inner discard-inner",
        "none none",
        "none discard-after",
        "discard-before none",
        "none pre",
        "break-spaces discard-after break-spaces",
        "break-spaces preserve",
        "wrap break-spaces nowrap",
        "discard-inner preserve-breaks nowrap nowrap",
        "discard-before collapse discard",
        "discard-inner inherit",
        "discard-after,discard-inner",
        "discard-before/**/discard-unknown",
        "discard-after discard-inner preserve wrap wrap",
    ] {
        let css = format!("white-space:{value}!important");
        assert!(declarations(&css).is_empty(), "{css}");
    }
    for value in [
        "wrap",
        "discard-after none",
        "discard-inner preserve",
        "none none",
    ] {
        assert!(declarations(&format!("white-space-trim:{value}")).is_empty());
    }
    let html = r"<span id=a style='white-space:preserve-breaks DISCARD-\69 nner/**/discard-AFTER wrap'></span>
        <span id=b style='white-space:discard-before;white-space:preserve none nowrap'></span>
        <span id=c style='white-space:pre;white-space:none'></span>";
    let a = style(html, "a");
    assert_eq!(a.white_space(), PreLine);
    assert_eq!(
        a.white_space_trim().keywords().collect::<Vec<_>>(),
        ["discard-after", "discard-inner"]
    );
    assert_eq!(style(html, "b").white_space(), Pre);
    assert_eq!(style(html, "b").white_space_trim(), Default::default());
    assert_eq!(style(html, "c").white_space(), Normal);
}

#[test]
fn break_spaces_and_preserved_breaks_cascade_with_independent_trim_flags() {
    for (value, expected) in [
        (r"WRAP/**/br\65 ak-spaces", BreakSpaces),
        (r"no\77 rap preserve-breaks", PreserveBreaksNoWrap),
    ] {
        let html = format!(
            "<style>div{{white-space:discard-inner {value}!important}}</style>\
             <div id=x style='white-space:normal'><span id=a></span>\
             <pre id=b style='white-space:inherit'></pre>\
             <b id=c style='white-space:initial'></b>\
             <b id=d style='white-space:pre;white-space:unset'></b>\
             <i id=e style='white-space:{value} discard-before;white-space:break-spaces preserve!important'></i></div>"
        );
        for (id, mode, trim) in [
            ("x", expected, "discard-inner"),
            ("a", expected, ""),
            ("b", expected, "discard-inner"),
            ("c", Normal, ""),
            ("d", expected, ""),
            ("e", expected, "discard-before"),
        ] {
            let computed = style(&html, id);
            assert_eq!(computed.white_space(), mode, "{id}");
            assert_eq!(
                computed
                    .white_space_trim()
                    .keywords()
                    .collect::<Vec<_>>()
                    .join(" "),
                trim,
                "{id}"
            );
        }
    }
    assert!(BreakSpaces.wraps() && !BreakSpaces.collapses());
    assert!(!PreserveBreaksNoWrap.wraps() && PreserveBreaksNoWrap.collapses());
}
