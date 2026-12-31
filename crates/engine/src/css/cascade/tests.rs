use crate::css::{self, Length, tests::style};

#[test]
fn repeated_class_tokens_and_arms_leave_one_result() {
    let html = format!(
        "<style>.b, .a, #x {{color:red}} P {{color:green}} .a {{color:blue}}</style>\
        <p id=x class='{}'>",
        "a b ".repeat(4096)
    );
    assert_eq!(style(&html, "x").color, 0xff0000ff);
}

fn width(css: &str) -> Length {
    let html = format!("<style>{css}</style><div class=box><p id=x class='card md:wide'>");
    style(&html, "x").width()
}

#[test]
fn layers_order_before_specificity_and_reverse_for_important() {
    for (css, expected) in [
        ("p{width:1px}@layer a{#x{width:2px}}", 1.),
        (
            "@layer a,b;@layer b{p{width:1px}}@layer a{#x{width:2px}}",
            1.,
        ),
        (
            "@layer a{p{width:1px!important}}@layer b{#x{width:2px!important}}",
            1.,
        ),
        ("p{width:1px!important}@layer a{p{width:2px!important}}", 2.),
        (
            "@layer a{@layer b{p{width:1px}}p{width:2px}}@layer a.b{p{width:3px}}",
            3.,
        ),
    ] {
        assert_eq!(width(css), Length::Px(expected), "{css}");
    }
}

#[test]
fn nested_rules_carry_their_parent_and_its_weight() {
    for (css, expected) in [
        (".box{color:red;p{width:1px}}", 1.),
        (".box{& > p{width:2px}}p{width:1px}", 2.),
        (".card{width:1px;.box &{width:2px}}", 2.),
        (".card{&.card{width:2px}width:1px}", 2.),
        (".box{.card{width:3px;&:hover{width:4px}}}", 3.),
        (".card{@supports (width:1px){width:5px}}", 5.),
        (".card{width:1px;@layer z{width:9px}}", 1.),
        (":is(#x,b){&.card{width:6px}}#x{width:1px}", 6.),
    ] {
        assert_eq!(width(css), Length::Px(expected), "{css}");
    }
}

#[test]
fn support_answers_come_from_the_parsers() {
    for (query, held) in [
        ("(display:flex)", true),
        ("(display:nonsense)", false),
        ("not (display:nonsense)", true),
        ("(width:1px) and (--x:y)", true),
        ("(display:nonsense) or (width:1px)", true),
        ("(display:flex) and (width:1px) or (width:2px)", false),
        ("selector(:has(p))", true),
        ("selector(::-moz-range)", false),
        ("((width:1px) and (not (width:red)))", true),
        ("font-tech(color-COLRv1)", false),
        ("not nonsense", false),
    ] {
        let css = format!("p{{width:1px}}@supports {query}{{p{{width:2px}}}}");
        let expected = Length::Px(if held { 2. } else { 1. });
        assert_eq!(width(&css), expected, "{query}");
    }
}

#[test]
fn a_match_cannot_carry_into_a_sibling_or_overwrite_its_inline_variable() {
    let html = "<style>.a,.b,#x{--ink:red;color:var(--ink)!important}
        .b{color:green!important}</style>
        <p id=x class='b a b'></p><p id=y></p>
        <p id=z class=b style='--ink:blue;color:var(--ink)!important'></p>";
    let doc = crate::html::parse([html.as_bytes()], None).unwrap();
    let ids = css::elements(&doc);
    let styles = css::compute(&doc, &|_| None);
    let last = &ids[ids.len() - 3..];
    assert_eq!(styles[&last[0]].color, 0xff0000ff);
    assert_eq!(styles[&last[1]].color, 0x000000ff);
    assert_eq!(styles[&last[2]].color, 0x0000ffff);
}
