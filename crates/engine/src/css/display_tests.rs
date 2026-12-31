#[path = "../../tests/wpt/display_cases.rs"]
mod display_cases;

use super::{Display, Length, declaration::declarations, tests::style};
use display_cases::Reference;

#[test]
fn pinned_display_declarations_before_cascade() {
    let mut accepted = 0;
    let mut invalid = 0;
    for case in display_cases::cases() {
        let expected = match case.reference {
            Reference::AffectedBy(_) => continue,
            Reference::Invalid => {
                invalid += 1;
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
    assert_eq!((accepted, invalid), (216, 55));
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
        "flow-root flow",
        "flow flow-root",
        "flow-root flow-root",
        "flow-root block inline",
        "flow-root contents",
        "flow-root()",
        "flow-/**/root",
        "flow-root,block",
        "run-in flow-root flow",
        "inline flow-root inline",
        "flow list-item inline block",
        "run-in flow run-in",
        "run-in block",
        "run-in inline",
        "run-in/**/flow flow",
        "run-/**/in",
        "run-in none",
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
    assert_eq!(style(html, "c").display, Display::Block);
    for id in ["e", "f"] {
        assert_eq!(style(html, id).display, Display::None, "{id}");
    }
}

#[test]
fn contents_requires_a_single_identifier() {
    for value in [
        " /**/ConTenTs/**/ ",
        r"\63 ontents",
        r"con\tents",
        r"content\73",
    ] {
        assert_eq!(
            declarations(&format!("display:{value}")).len(),
            1,
            "{value}"
        );
        let html = format!("<div id=x style='display:none;display:{value}'>");
        assert_eq!(style(&html, "x").display, Display::Contents, "{value}");
    }
    for value in [
        "contents flow",
        "flow contents",
        "inline contents",
        "contents block",
        "none contents",
        "contents contents",
        "contents,block",
        "contents()",
        "content",
        "contents2",
        "con/**/tents",
        r"con\0 tents",
        "contents\u{a0}",
        "contents inherit",
        "contents !important junk",
    ] {
        let css = format!("display:{value}");
        assert!(declarations(&css).is_empty(), "{value}");
        let html = format!("<div id=x style='display:none;{css};width:31px'>");
        let target = style(&html, "x");
        assert_eq!(target.display, Display::None, "{value}");
        assert_eq!(target.width(), Length::Px(31.), "{value}");
    }
}

#[test]
fn contents_preserves_the_dom_cascade_and_width_context() {
    let html = "<style>
        #box { display:contents !important; width:10px; color:red }
        #box > div { container-type:inline-size; width:50% }
        main > div > #half { color:blue !important }
        span {line-height:17px;line-height:calc(10cqw)}
        </style><main style='width:400px;container-type:inline-size'>\
        <div id=box style='display:none'>\
        <section id=inherited style='display:inherit'></section>\
        <div id=block><span id=half></span></div>\
        <div id=reset style='display:unset'></div>\
        <span id=outer></span></div>\
        <div style='display:contents;container-type:inline-size;width:100px'>\
        <span id=unavailable></span></div></main>";
    for id in ["inherited", "box"] {
        assert_eq!(style(html, id).display, Display::Contents);
    }
    assert_eq!(style(html, "block").display, Display::Block);
    assert_eq!(style(html, "reset").display, Display::Inline);
    assert_eq!(style(html, "half").color, 0xff0000ff);
    assert_eq!(style(html, "half").line_height, 20.);
    assert_eq!(style(html, "outer").line_height, 40.);
    assert_eq!(style(html, "unavailable").line_height, 17.);
}

#[test]
fn contents_adjustments_follow_the_cascade_including_inherit() {
    let html = "<html id=root style='display:inline;display:contents'>\
        <body id=body style='display:contents'>\
        <button id=button style='display:inherit'></button>\
        <div hidden id=hidden style='display:contents!important'></div>\
        <script id=script style='display:contents!important'>hidden</script>";
    assert_eq!(style(html, "root").display, Display::Block);
    for id in ["button", "body"] {
        assert_eq!(style(html, id).display, Display::Contents);
    }
    for id in ["hidden", "script"] {
        assert_eq!(style(html, id).display, Display::None, "{id}");
    }
    for tag in [
        "br", "wbr", "meter", "progress", "canvas", "embed", "object", "audio", "iframe", "img",
        "video", "input", "textarea", "select", "svg", "math",
    ] {
        for value in ["contents", "inherit"] {
            let page =
                format!("<div style='display:contents'><{tag} id=x style='display:{value}'>");
            assert_eq!(style(&page, "x").display, Display::None, "{tag} {value}");
        }
    }
    // The parser skips frame tags, but an edit can still create the element.
    for tag in ["frame", "frameset"] {
        let page = "<div id=p style='display:contents'></div>";
        let mut doc = crate::html::parse([page.as_bytes()], None).unwrap();
        let frame = doc.create_element(tag).unwrap();
        doc.set_attribute(frame, "style", "display:contents")
            .unwrap();
        let [html] = doc.get(doc.root()).unwrap().children[..] else {
            panic!()
        };
        let body = doc.get(html).unwrap().children[1];
        let parent = doc.get(body).unwrap().children[0];
        doc.append_child(parent, frame).unwrap();
        assert_eq!(
            crate::css::compute(&doc, &|_| None)[&frame].display,
            Display::None,
            "{tag}"
        );
    }
}

#[path = "display_tests_table.rs"]
mod table;

#[path = "flex_tests.rs"]
mod flex;
#[path = "display_tests_grid.rs"]
mod grid;
