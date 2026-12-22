use super::{
    declaration::{Declaration, Specified, declarations},
    selector::Selector,
    token::{Token::*, tokenize, trim},
};
use crate::html::{Document, NodeId, NodeKind};

pub(super) struct Rule<'a> {
    selectors: Vec<Selector<'a>>,
    declarations: Vec<Declaration>,
}

fn sheet<'a>(source: &'a str, rules: &mut Vec<Rule<'a>>) {
    let tokens = tokenize(source);
    let mut start = 0;
    for (i, token) in tokens.iter().enumerate() {
        match token {
            Delim('}') if trim(&tokens[start..i]).is_empty() => start = i + 1,
            Block(body) => {
                let header = trim(&tokens[start..i]);
                start = i + 1;
                if let Some(selectors) = Selector::list(header) {
                    rules.push(Rule {
                        selectors,
                        declarations: declarations(body),
                    });
                }
            }
            Delim(';') if matches!(trim(&tokens[start..i]).first(), Some(Delim('@'))) => {
                start = i + 1;
            }
            _ => {}
        }
    }
}

pub(super) fn stylesheets<'a>(
    doc: &'a Document,
    elements: &[NodeId],
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: super::InlinePolicy,
) -> Vec<Rule<'a>> {
    let mut rules = Vec::new();
    for &id in elements {
        let node = doc.get(id).unwrap();
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        if attributes
            .get("type")
            .is_some_and(|s| !s.is_empty() && !s.eq_ignore_ascii_case("text/css"))
            || attributes.get("media").is_some_and(|s| {
                !s.is_empty() && !s.eq_ignore_ascii_case("all") && !s.eq_ignore_ascii_case("screen")
            })
        {
            continue;
        }
        if name == "style" && !policy.block_elements {
            for child in &node.children {
                if let NodeKind::Text(css) = &doc.get(*child).unwrap().kind {
                    sheet(css, &mut rules);
                }
            }
        } else if name == "link" && !attributes.contains_key("disabled") {
            // Discovery and paint share this check. The name-only loader
            // cannot verify integrity metadata, even for a cached sheet.
            if attributes
                .get("integrity")
                .is_some_and(|value| !value.trim_ascii().is_empty())
            {
                continue;
            }
            let Some(rel) = attributes.get("rel") else {
                continue;
            };
            let has = |word| {
                rel.split_ascii_whitespace()
                    .any(|s| s.eq_ignore_ascii_case(word))
            };
            if has("stylesheet") && !has("alternate") {
                // Only the caller's fixture table can supply bytes. CSS has
                // no URL loader and a missing sheet cannot block later sheets.
                if let Some(css) = attributes.get("href").and_then(|href| linked(href)) {
                    sheet(css, &mut rules);
                }
            }
        }
    }
    rules
}

pub(super) fn apply(
    doc: &Document,
    id: NodeId,
    rules: &[Rule<'_>],
    inline: &str,
    style: &mut Specified,
) {
    let mut matches: Vec<_> = rules
        .iter()
        .filter_map(|rule| {
            let score = rule
                .selectors
                .iter()
                .filter_map(|s| s.score(doc, id))
                .max()?;
            Some((score, &rule.declarations))
        })
        .collect();
    // Stable sorting preserves sheet and declaration order for equal scores.
    // Author declarations override the UA defaults, inline wins within each
    // importance level, and important rules follow all normal declarations.
    matches.sort_by_key(|&(score, _)| score);
    let inline = declarations(inline);
    for important in [false, true] {
        for declaration in matches
            .iter()
            .flat_map(|(_, list)| list.iter())
            .chain(&inline)
        {
            declaration.apply(style, important);
        }
    }
}
