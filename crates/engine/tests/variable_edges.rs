//! Each authored declaration is paired with its expected literal longhands.
use engine::map::HashMap;
use engine::{css, html, styled};
use std::collections::HashSet;

const SIZE: [(&str, &str); 12] = [
    ("width:var(--space)", "width:8px"),
    ("height:var(--half)", "height:50%"),
    ("width:var(--missing, auto)", "width:auto"),
    ("box-sizing:var(--box)", "box-sizing:border-box"),
    ("--w:var(--other);--other:6em;width:var(--w)", "width:72px"),
    ("--w:var(--gap);--gap:2rem;height:var(--w)", "height:32px"),
    ("--space:12px;width:var(--parent)", "width:8px"),
    ("--SPACE:7px;width:var(--SPACE)", "width:7px"),
    ("width:var(--missing,var(--space))", "width:8px"),
    ("height:var(--missing,0)", "height:0"),
    ("width:var(--missing,inherit)", "width:160px"),
    ("width:var(--half)!important;width:3px", "width:50%"),
];

const EDGES: [(&str, &str); 12] = [
    ("padding:var(--pair)", "padding:2px 8px"),
    ("margin:var(--pair) 5px", "margin:2px 8px 5px 8px"),
    ("margin:var(--pair) var(--pair)", "margin:2px 8px"),
    (
        "padding-inline:var(--pair)",
        "padding-left:2px;padding-right:8px",
    ),
    (
        "margin-block:var(--pair)",
        "margin-top:2px;margin-bottom:8px",
    ),
    (
        "margin-inline:var(--space) auto",
        "margin-left:8px;margin-right:auto",
    ),
    (
        "padding-left:15px;padding-inline:var(--space)",
        "padding-left:8px;padding-right:8px",
    ),
    (
        "padding:var(--space);padding-top:1px",
        "padding:1px 8px 8px",
    ),
    (
        "margin-left:4px!important;margin:var(--space)",
        "margin:8px 8px 8px 4px",
    ),
    ("padding-block-start:var(--missing,1em)", "padding-top:12px"),
    (
        "margin-inline-end:var(--missing,-1.5em)",
        "margin-right:-18px",
    ),
    (
        "padding:var(--missing,1px 3px 5px 7px)",
        "padding:1px 3px 5px 7px",
    ),
];

const MATH_AND_RULES: [(&str, &str); 12] = [
    ("margin-left:calc(var(--space) + 1em)", "margin-left:20px"),
    ("padding:var(--sum)", "padding:calc(10% - 12px)"),
    (
        "padding-inline:calc(var(--half) - 2em)",
        "padding-inline:calc(50% - 24px)",
    ),
    ("margin:calc(1rem - var(--space))", "margin:8px"),
    ("--args:1em + 4px;padding:calc(var(--args))", "padding:16px"),
    ("padding:calc(var(--space) - 20px)", "padding:0"),
    ("margin:calc(0px - var(--space))", "margin:-8px"),
    ("border-width:var(--pair)", "border-width:2px 8px"),
    (
        "border-style:var(--s,none solid)",
        "border-style:none solid",
    ),
    ("border-left-width:var(--space)", "border-left-width:8px"),
    ("border-top-style:var(--s,none)", "border-top-style:none"),
    (
        "border-width:var(--rule,thin);border-style:var(--s,solid)",
        "border:1px solid red",
    ),
];

const RECOVERY: [(&str, &str); 12] = [
    ("width:var(--absent)", "width:auto"),
    ("--x:;height:var(--x,20px)", "height:auto"),
    ("--x:blue;padding:var(--x,2px)", "padding:0"),
    ("--x:2;margin:var(--x)px", "margin:0"),
    ("--x:3;width:var(--x)%", "width:auto"),
    (
        "--x:var(--y);--y:var(--x);padding:var(--x,5px)",
        "padding:5px",
    ),
    (
        "--x:var(--space,var(--x));margin:var(--x,2px)",
        "margin:2px",
    ),
    (
        "padding-inline:var(--space) -1px",
        "padding-left:0;padding-right:0",
    ),
    ("padding-block-end:var(not-custom,2px)", ""),
    ("width:var(--bad x,3px)", ""),
    ("border-width:var(--space) 20%", "border-width:medium"),
    ("border-style:var(--space)", "border-style:none"),
];

fn render(declaration: &str) -> (html::Document, HashMap<html::NodeId, css::Computed>) {
    let source = format!(
        "<style>:root{{--space:8px;--half:50%;--pair:2px 8px;--box:border-box;\
        --parent:var(--space);--sum:calc(10% - 1em)}}body{{margin:0}}\
        main{{width:160px;height:100px}}a{{display:block;font-size:12px;width:73px;height:23px;\
        padding:4px;margin:3px;border:4px solid red}}</style>\
        <main><a href=read style='{declaration}'>Read</a></main>"
    );
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    (doc, styles)
}

fn link<'a>(
    doc: &html::Document,
    styles: &'a HashMap<html::NodeId, css::Computed>,
) -> &'a css::Computed {
    styles
        .iter()
        .find_map(|(id, s)| match &doc.get(*id)?.kind {
            html::NodeKind::Element { name, .. } if name == "a" => Some(s),
            _ => None,
        })
        .unwrap()
}

#[test]
fn local_variable_boxes() {
    let mut seen = HashSet::new();
    let mut failed = Vec::new();
    for (declaration, literal) in SIZE
        .into_iter()
        .chain(EDGES)
        .chain(MATH_AND_RULES)
        .chain(RECOVERY)
    {
        assert!(seen.insert(declaration));
        let (doc, styles) = render(declaration);
        let (reference, expected) = render(literal);
        let measure = |s: &str, _| s.len() as f64 * 6.;
        if link(&doc, &styles) != link(&reference, &expected)
            || styled::layout(&doc, &styles, 200., &measure)
                != styled::layout(&reference, &expected, 200., &measure)
        {
            failed.push(declaration);
        }
    }
    assert_eq!(seen.len(), 48);
    println!(
        "Local variable boxes selected=48 passed={} failed={} skipped=0",
        48 - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "{failed:?}");
}

#[path = "variable_edges/limits.rs"]
mod limits;
