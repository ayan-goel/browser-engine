use super::{
    declaration::{Declaration, Specified, declarations},
    selector::{Key, Selector, child::Positions},
    token::{Token::*, tokenize, trim},
    variables::Environment,
};
use crate::html::{Document, NodeId, NodeKind};
use std::collections::HashMap;

pub(super) struct Rule<'a> {
    selectors: Vec<Selector<'a>>,
    declarations: Vec<Declaration<'a>>,
}

/// Author rules reachable from the subject of each selector. A theme has
/// hundreds of rules and an element matches a few, so testing every pair
/// dominated the cascade.
#[derive(Default)]
pub(super) struct Rules<'a> {
    has_custom: bool,
    pub(super) positions: Option<Positions>,
    list: Vec<Rule<'a>>,
    ids: HashMap<&'a str, Vec<usize>>,
    classes: HashMap<&'a str, Vec<usize>>,
    attribute_names: HashMap<String, Vec<usize>>,
    tags: HashMap<String, Vec<usize>>,
    rest: Vec<usize>,
}

impl<'a> Rules<'a> {
    fn new(list: Vec<Rule<'a>>) -> Self {
        let mut rules = Self::default();
        for (index, rule) in list.iter().enumerate() {
            rules.has_custom |= rule.declarations.iter().any(|d| d.custom().is_some());
            for selector in &rule.selectors {
                if rules.positions.is_none() && selector.needs_positions() {
                    rules.positions = Some(Positions::default());
                }
                // File each arm once under its most selective name. The full
                // match still runs, so a bucket only has to be a superset.
                let bucket = match selector.key() {
                    Key::Id(id) => rules.ids.entry(id).or_default(),
                    Key::Class(class) => rules.classes.entry(class).or_default(),
                    // HTML names are lowercase and selectors ignore case.
                    Key::Tag(tag) => rules.tags.entry(tag.to_ascii_lowercase()).or_default(),
                    Key::Attribute(name) => rules.attribute_names.entry(name).or_default(),
                    Key::Any => &mut rules.rest,
                };
                if bucket.last() != Some(&index) {
                    bucket.push(index);
                }
            }
        }
        rules.list = list;
        rules
    }

    fn candidates(&self, doc: &Document, id: NodeId) -> Vec<usize> {
        if self.list.is_empty() {
            return Vec::new();
        }
        let mut found = self.rest.clone();
        if let Some(NodeKind::Element { name, attributes }) = doc.get(id).map(|n| &n.kind) {
            let mut add = |list: Option<&Vec<usize>>| found.extend(list.into_iter().flatten());
            add(self.tags.get(name.as_str()));
            if !self.attribute_names.is_empty() {
                for name in attributes.keys() {
                    add(self.attribute_names.get(name));
                }
            }
            if let Some(id) = attributes.get("id") {
                add(self.ids.get(id.as_str()));
            }
            if let Some(list) = attributes.get("class") {
                // Repeated class tokens must not multiply the candidate
                // buffer by the length of an untrusted attribute.
                let mut seen = std::collections::HashSet::new();
                for class in list.split_ascii_whitespace() {
                    if let Some(bucket) = self.classes.get(class)
                        && seen.insert(class)
                    {
                        add(Some(bucket));
                    }
                }
            }
        }
        // Restore source order and drop rules reached through several arms.
        found.sort_unstable();
        found.dedup();
        found
    }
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
) -> Rules<'a> {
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
    Rules::new(rules)
}

pub(super) fn apply<'a>(
    doc: &Document,
    id: NodeId,
    rules: &Rules<'a>,
    element: &str,
    inline: &'a str,
    style: &mut Specified,
    parent: &Environment<'a>,
) -> Environment<'a> {
    let mut matches: Vec<_> = rules
        .candidates(doc, id)
        .into_iter()
        .filter_map(|index| {
            let rule = &rules.list[index];
            let score = rule
                .selectors
                .iter()
                .filter_map(|s| s.score(doc, id, rules.positions.as_ref()))
                .max()?;
            Some((score, &rule.declarations))
        })
        .collect();
    // Stable sorting preserves sheet and declaration order for equal scores.
    // Author declarations override the UA defaults, inline wins within each
    // importance level, and important rules follow all normal declarations.
    matches.sort_by_key(|&(score, _)| score);
    let inline = if inline.is_empty() {
        Vec::new()
    } else {
        declarations(inline)
    };
    let ordered = || {
        [false, true].into_iter().flat_map(|important| {
            matches
                .iter()
                .flat_map(|(_, list)| list.iter())
                .chain(&inline)
                .filter(move |d| d.important == important)
        })
    };
    // A reference can precede its definition. Only run the custom pass
    // where a sheet or attribute can contribute definitions.
    let env = if rules.has_custom || inline.iter().any(|d| d.custom().is_some()) {
        parent.cascade(ordered().filter_map(Declaration::custom))
    } else {
        parent.clone()
    };
    for declaration in ordered() {
        declaration.apply(style, &env, element);
    }
    env
}

#[cfg(test)]
#[test]
fn repeated_class_tokens_and_selector_arms_keep_one_ordered_candidate() {
    let html = format!(
        "<style>.b, .a, #x {{color:red}} P {{color:green}} .a {{color:blue}}</style>\
        <p id=x class='{}'>",
        "a b ".repeat(4096)
    );
    let doc = crate::html::parse([html.as_bytes()], None).unwrap();
    let elements = super::elements(&doc);
    let rules = stylesheets(&doc, &elements, &|_| None, Default::default());
    let id = *elements.last().unwrap();
    assert_eq!(rules.candidates(&doc, id), [0, 1, 2]);
    assert_eq!(super::compute(&doc, &|_| None)[&id].color, 0xff0000ff);
}
