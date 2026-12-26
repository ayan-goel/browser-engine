use super::*;
use crate::css;

#[test]
fn repeated_class_tokens_and_selector_arms_keep_one_ordered_candidate() {
    let html = format!(
        "<style>.b, .a, #x {{color:red}} P {{color:green}} .a {{color:blue}}</style>\
        <p id=x class='{}'>",
        "a b ".repeat(4096)
    );
    let doc = crate::html::parse([html.as_bytes()], None).unwrap();
    let elements = css::elements(&doc);
    let (mut rules, _) = stylesheets(&doc, &elements, &|_| None, Default::default(), None);
    let id = *elements.last().unwrap();
    rules.collect_candidates(&doc, id);
    assert_eq!(rules.candidates, [0, 1, 2]);
    assert_eq!(css::compute(&doc, &|_| None)[&id].color, 0xff0000ff);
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
