//! Limits, and invariants over generated markup.
use super::*;
use crate::html::MAX_DEPTH;

fn depth(doc: &Document, id: NodeId) -> usize {
    let mut depth = 0;
    let mut next = Some(id);
    while let Some(id) = next {
        let node = doc.get(id).unwrap();
        depth += usize::from(node.kind.nests());
        next = node.parent;
    }
    depth
}

/// Visit every node once and return the deepest element.
pub(super) fn verify(doc: &Document) -> usize {
    let mut deepest = 0;
    let mut seen = std::collections::HashSet::new();
    let mut pending = vec![(doc.root(), 0)];
    while let Some((id, depth)) = pending.pop() {
        assert!(seen.insert(id));
        let node = doc.get(id).unwrap();
        let element = node.kind.nests();
        deepest = deepest.max(depth);
        for &child in &node.children {
            let below = doc.get(child).unwrap();
            assert_eq!(below.parent, Some(id));
            let step = usize::from(below.kind.nests());
            assert!(element || id == doc.root());
            pending.push((child, depth + step));
        }
    }
    deepest
}

pub(super) fn error(source: &str) -> ParseError {
    match build(Tokens::new(source)) {
        Ok(_) => panic!("a limit applies"),
        Err(error) => error,
    }
}

#[test]
fn generated_markup_keeps_every_invariant() {
    const NAMES: [&str; 48] = [
        "table",
        "tr",
        "td",
        "th",
        "tbody",
        "thead",
        "caption",
        "colgroup",
        "col",
        "a",
        "b",
        "i",
        "font",
        "nobr",
        "p",
        "div",
        "ul",
        "li",
        "dl",
        "dd",
        "h1",
        "h2",
        "form",
        "button",
        "select",
        "option",
        "object",
        "template",
        "span",
        "ruby",
        "rt",
        "br",
        "input",
        "html",
        "body",
        "head",
        "noscript",
        "section",
        "table",
        "td",
        "svg",
        "math",
        "g",
        "mi",
        "title",
        "foreignobject",
        "annotation-xml",
        "desc",
    ];
    // A fixed generator keeps a failure repeatable from its seed.
    for seed in 1..=3000_u64 {
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut random = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as usize % n
        };
        let mut tree = Builder::new().unwrap();
        // Restrict some runs to few names, which nests them more often.
        let names = 8 + random(NAMES.len() - 7);
        let mut log = Vec::new();
        for _ in 0..60 {
            let name = NAMES[random(names)].to_owned();
            let token = match random(8) {
                0..4 => Token::Start(name, Attributes::new()),
                4..7 => Token::End(name),
                _ => Token::Text("x".into()),
            };
            log.push(format!("{token:?}"));
            tree.feed(token).unwrap();
            for entry in &tree.open {
                assert_eq!(
                    entry.depth,
                    depth(&tree.document, entry.id),
                    "{seed} {log:?}"
                );
            }
        }
        tree.feed(Token::Eof).unwrap();
        verify(&tree.document);
        assert!(tree.templates.is_empty());
    }
}

#[test]
fn tree_depth_is_limited_even_when_little_is_open() {
    // Each form leaves the open list but keeps its content one level down.
    let round = "<form><div></form>";
    let doc = build(Tokens::new(&round.repeat(127))).unwrap();
    assert_eq!(verify(&doc), MAX_DEPTH);
    assert_eq!(error(&round.repeat(128)), ParseError::Limit("nesting"));
}

#[test]
fn reopened_formatting_reaches_the_depth_limit() {
    let page = |n: usize| (0..n).map(|i| format!("<p><b id={i}>")).collect::<String>();
    // The document, body and paragraph leave 253 levels.
    let doc = build(Tokens::new(&page(253))).unwrap();
    assert_eq!(verify(&doc), MAX_DEPTH);
    assert_eq!(error(&page(254)), ParseError::Limit("nesting"));
}

#[test]
fn copied_attributes_share_one_budget() {
    // Each paragraph copies 64 + 1 + 1023 bytes, or 1/3855 of the budget.
    let page = |n: usize| format!("<p><b a={}>{}", "x".repeat(1023), "<p>1".repeat(n));
    let fits = MAX_COPIED / 1088;
    build(Tokens::new(&page(fits))).unwrap();
    assert_eq!(
        error(&page(fits + 1)),
        ParseError::Limit("copied attributes")
    );
}

#[test]
fn hostile_searches_stop_at_the_step_limit() {
    let deep = "<div>".repeat(250);
    let ends = format!("{deep}{}", "</li>".repeat(200_000));
    assert_eq!(error(&ends), ParseError::Limit("tree steps"));
    // The same tags cost little where nothing is open.
    build(Tokens::new(&"</li>".repeat(200_000))).unwrap();
}

#[test]
fn many_moved_nodes_stay_cheap() {
    let mut tree = Builder::new().unwrap();
    let source = format!("<table>{}", "<br>x".repeat(40_000));
    let mut tokens = Tokens::new(&source);
    loop {
        let token = tokens.next().unwrap();
        let done = token == Token::Eof;
        tree.feed(token).unwrap();
        if done {
            break;
        }
    }
    // Each search starts at the end, next to the table.
    assert!(tree.steps < 16 * 80_000, "{}", tree.steps);
}

#[test]
fn joined_text_stays_within_one_token() {
    let half = "x".repeat(crate::html::MAX_TOKEN / 2);
    let texts = |source: &str| {
        let doc = build(Tokens::new(source)).unwrap();
        let html = doc.get(doc.root()).unwrap().children[0];
        let body = doc.get(html).unwrap().children[1];
        doc.get(body).unwrap().children.len()
    };
    assert_eq!(texts(&format!("{half}</x>{half}")), 1);
    assert_eq!(texts(&format!("{half}</x>{half}</x>y")), 2);
}
