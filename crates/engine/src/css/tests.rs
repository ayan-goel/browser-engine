use super::*;
use crate::html::parse;

pub(super) fn style(html: &str, target: &str) -> Computed {
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = compute(&doc, &|_| None);
    styles
        .into_iter()
        .find_map(|(id, style)| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            (attributes.get("id")? == target).then_some(style)
        })
        .expect("fixture must contain the requested element")
}

#[test]
fn sheets_keep_document_order_across_missing_resources() {
    let html = r#"<style>p { color:red }</style>
        <link rel=icon href=icon><link rel="STYLESHEET" href=first.css>
        <link rel=stylesheet href=missing><style>p{background:#1234}</style>
        <p>visible</p>"#;
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = compute(&doc, &|href| match href {
        "first.css" => Some("p{ color:blue; background:green }"),
        "missing" => None,
        _ => panic!("unexpected resource"),
    });
    assert_eq!(styles.len(), 9);
    for (id, computed) in styles {
        let NodeKind::Element { name, .. } = &doc.get(id).unwrap().kind else {
            panic!()
        };
        if name == "p" {
            assert_eq!(computed.color, 0x0000ffff);
            assert_eq!(computed.background, 0x11223344);
        }
    }
}

#[test]
fn highest_matching_arm_and_importance_outrank_later_rules() {
    let page = "<style>
        #absent, * { color: red !important }
        #x, p { color: green ! important; background: green !IMPORTANT }
        p.a.a.a { color: blue !important }
        </style><p id=x class=a style='color:blue; background:white!important'>ok";
    let p = style(page, "x");
    assert_eq!(p.color, 0x008000ff);
    assert_eq!(p.background, 0xffffffff);
}

#[test]
fn nonmatching_id_does_not_raise_specificity_and_inline_beats_id() {
    let p = style(
        "<style>.a{color:#123} #b, p{color:red} #x{display:none}</style>
        <p class=a id=x style='display:block;display:inline'>",
        "x",
    );
    assert_eq!(p.color, 0x112233ff);
    assert_eq!(p.display, Display::Inline);
}

#[test]
fn mixed_combinators_retry_earlier_descendants_and_preserve_case() {
    let p = style(
        "<!doctype html><style>main > div.a /**/ P#X.b.c{color:blue}
        main > p, p#x, .B, .bb {color:red!important}</style>
        <main><div class=a><div class=a><p class='b c' id=X>",
        "X",
    );
    assert_eq!(p.color, 0x0000ffff);
}

#[test]
fn unsupported_selector_arms_invalidate_whole_rule() {
    for invalid in [
        "p:unknown",
        "p[attr=]",
        "p | *",
        "p >",
        "p,,p",
        "p::first-word",
        "p/**/p",
        "p#123",
        ".9a",
        "p > > p",
        "",
    ] {
        let page =
            format!("<style>p, {invalid} {{color:red}} p {{background:blue}}</style><p id=x>");
        let p = style(&page, "x");
        assert_eq!(p.color, 0x000000ff, "{invalid}");
        assert_eq!(p.background, 0x0000ffff, "{invalid}");
    }
}

#[test]
fn recovery_respects_component_boundaries_and_invalid_important_values() {
    let p = style(
        r#"<style>
        @import "x"; @media all {p{color:red!important}}
        p {broken; color: #045; color: r/**/ed!important; fake:fn(";}";color:red);
           unknown: {color:red;}; background:#12345678;display:none !bogus}
        p{display:inline}
        </style><p id=x style='color:#fxx;display:block garbage'>"#,
        "x",
    );
    assert_eq!(p.color, 0x004455ff);
    assert_eq!(p.background, 0x12345678);
    assert_eq!(p.display, Display::Inline);
}

#[test]
fn inheritance_resets_and_ua_origin() {
    let page = "<style>*{display:block} div{color:red;background:green}
        p{color:initial; background:inherit} b{display:initial}</style>
        <div><p id=x></p><b id=y></b><script id=z>hidden</script></div>";
    assert_eq!(style(page, "x").color, 0x000000ff);
    assert_eq!(style(page, "x").background, 0x008000ff);
    let b = style(page, "y");
    assert_eq!(b.display, Display::Inline);
    assert_eq!(b.color, 0xff0000ff);
    assert_eq!(b.background, 0);
    assert_eq!(style(page, "z").display, Display::None);
}

#[test]
fn nested_at_rule_does_not_consume_following_declarations() {
    let p = style(
        "<style>p { @media print { color:red } color:blue; }
        } p {background:currentColor}</style><p id=x>",
        "x",
    );
    assert_eq!(p.color, 0x0000ffff);
    assert_eq!(p.background, p.color);
}

#[test]
fn unsupported_sheets_cannot_request_a_resource() {
    let page = "<link rel='alternate stylesheet' href=unused>
        <link rel=stylesheet href=unused disabled>
        <link rel=stylesheet href=unused integrity=sha384-invalid>
        <link rel=stylesheet href=unused media=print>
        <style type=text/plain>p{display:none}</style><p id=x>";
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = compute(&doc, &|_| panic!("unexpected lookup"));
    assert!(styles.values().any(|s| s.display == Display::Block));
    assert_eq!(style(page, "x").display, Display::Block);
}

#[test]
fn comments_preserve_token_boundaries_but_do_not_become_descendants() {
    use super::token::{Token::*, tokenize};
    assert_eq!(
        tokenize("p/**/.c #x {x:'}';y:fn(;)} -0.5em 25% .7 +1e3px"),
        [
            Name("p"),
            Delim('.'),
            Name("c"),
            Space,
            Hash("x"),
            Space,
            Block("x:'}';y:fn(;)"),
            Space,
            Number(-0.5, "em"),
            Space,
            Number(25., "%"),
            Space,
            Number(0.7, ""),
            Space,
            Number(1000., "px")
        ]
    );
}

#[test]
fn escaped_color_functions_respect_hex_length_and_one_terminator() {
    for name in [r"r\gb", r"r\67 b", r"\72 gb", r"R\000047B", r"r\g\62 a"] {
        let html = format!("<p id=x style='color:{name}(0,51,102)'>");
        assert_eq!(style(&html, "x").color, 0x003366ff, "{name}");
    }
    for name in [
        r"r\67b",
        r"r\67  b",
        r"r\0 b",
        r"rgb/**/",
        r"r\g b",
        r"r\d800 b",
    ] {
        let html = format!("<p id=x style='color:red;color:{name}(0,51,102)'>");
        assert_eq!(style(&html, "x").color, 0xff0000ff, "{name}");
    }
    let html = r"<style>.f\6f o { color:red }</style><p id=x class=foo>";
    assert_eq!(style(html, "x").color, 0xff0000ff);
}

#[test]
fn a_described_sheet_applies_only_if_it_is_that_sheet() {
    // printf 'p{color:#f00}' | openssl dgst -sha256 -binary | base64
    let page = "<link rel=stylesheet href=a integrity=\"sha256-GLQdtUtqalg17YvtdkwvFwXLz3qP3KJYZoDUe6CPFKE=\"><p id=x>";
    let doc = parse([page.as_bytes()], None).unwrap();
    for (sheet, applies) in [("p{color:#f00}", true), ("p{color:#f00} ", false)] {
        let styles = compute(&doc, &|_| Some(sheet));
        let red = styles.values().any(|style| style.color == 0xff0000ff);
        assert_eq!(red, applies, "{sheet}");
    }
}
