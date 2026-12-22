#[path = "../../tests/wpt/display_cases.rs"]
mod display_cases;

use super::{Display, Length, declaration::declarations, tests::style};
use display_cases::Reference;

#[test]
fn pinned_display_declarations_before_cascade() {
    let mut accepted = 0;
    let mut invalid = 0;
    let mut known = 0;
    for case in display_cases::cases() {
        let expected = match case.reference {
            Reference::AffectedBy(_) => continue,
            Reference::Invalid => {
                invalid += 1;
                0
            }
            Reference::Keyword(_) if case.known_gap() => {
                known += 1;
                0
            }
            Reference::Keyword(_) => {
                accepted += 1;
                1
            }
        };
        // A new parse result needs review even if the cascade still drops it.
        let css = format!("display:{}", case.input);
        let count = declarations(&css).len();
        assert_eq!(count, expected, "{}:{} {css}", case.file, case.line);
    }
    assert_eq!((accepted, invalid, known), (16, 55, 200));
}

#[test]
fn flow_keywords_respect_identifier_boundaries() {
    for (value, expected) in [
        (" /**/FlOw/**/ ", Display::Block),
        ("BLOCK/**/flow", Display::Block),
        ("flow \t/**/\n /**/\x0c InLiNe", Display::Inline),
        (r"\66 low", Display::Block),
        (r"f\low b\6c ock", Display::Block),
        (r"\000049nLine/**/flo\77", Display::Inline),
        (r"flo\77  inline", Display::Inline),
        (r"fl\6f w \69 nline", Display::Inline),
    ] {
        let css = format!("display:{value}");
        assert_eq!(declarations(&css).len(), 1, "{value}");
        let html = format!("<div id=x style='display:none;{css}'>");
        assert_eq!(style(&html, "x").display, expected, "{value}");
    }
}

#[test]
fn invalid_or_unsupported_flow_never_overrides_a_valid_declaration() {
    for value in [
        "flow flow",
        "block inline",
        "flow block flow",
        "none flow",
        "flow inherit",
        "initial flow",
        "flow-root",
        "inline flow-root",
        "flow list-item",
        "run-in flow",
        "flow inline-block",
        "flow flex",
        "flow grid",
        "blockflow",
        "fl/**/ow",
        "flow,inLine",
        "flow()",
        r#"flow "block""#,
        "flow\u{a0}inline",
        "flow\u{b}inline",
        r"flo\77 inline",
        r"flow\ inline",
        r"fl\0 ow",
        r"fl\d800 ow",
        "fl\\\now",
    ] {
        let css = format!("display:{value} !important");
        assert!(declarations(&css).is_empty(), "{value}");
        let html = format!("<div id=x style='display:none;{css};width:37px'>");
        let target = style(&html, "x");
        assert_eq!(target.display, Display::None, "{value}");
        assert_eq!(target.width(), Length::Px(37.), "{value}");
    }
}

#[test]
fn flow_uses_existing_cascade_and_visibility_rules() {
    let html = r"<style>
        #a { display:flow inline !important }
        div { display:flow !important }
        #b { display:flow inline !important }
        #b { display:flow block !important }
        #c, .\66 low { display:flow !important }
        </style>
        <div id=a style='display:block'><section id=child style='display:inherit'></section></div>
        <span id=b></span><span id=c style='display:none'></span>
        <div id=d style='display:inline flow !important'></div>
        <span id=e hidden style='display:flow !important'></span>
        <script id=f style='display:block flow !important'>hidden</script>";
    for id in ["a", "child", "d"] {
        assert_eq!(style(html, id).display, Display::Inline, "{id}");
    }
    assert_eq!(style(html, "b").display, Display::Block);
    for id in ["c", "e", "f"] {
        assert_eq!(style(html, id).display, Display::None, "{id}");
    }
}
