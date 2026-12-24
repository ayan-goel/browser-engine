use super::{
    declaration::{Declaration, Specified, with_faces},
    selector::{Key, Selector, Side, Specificity, child::Positions},
    typography::Faces,
    variables::Environment,
};
use crate::html::{Document, NodeId, NodeKind};
use std::collections::HashMap;

mod media;
mod sheet;
pub(super) use sheet::stylesheets;

struct Rule<'a> {
    selectors: Vec<Selector<'a>>,
    body: Body<'a>,
}

enum Body<'a> {
    Source(&'a str),
    Parsed(Vec<Declaration<'a>>),
}

impl<'a> Rule<'a> {
    fn declarations(&self) -> &[Declaration<'a>] {
        let Body::Parsed(declarations) = &self.body else {
            unreachable!("only indexed rules can match");
        };
        declarations
    }
}

/// Author rules reachable from the subject of each selector. A theme has
/// hundreds of rules and an element matches a few, so testing every pair
/// dominated the cascade.
#[derive(Default)]
pub(super) struct Rules<'a> {
    faces: Faces,
    has_custom: bool,
    pub(super) positions: Option<Positions>,
    list: Vec<Rule<'a>>,
    ids: HashMap<&'a str, Vec<usize>>,
    classes: HashMap<&'a str, Vec<usize>>,
    attribute_names: HashMap<String, Vec<usize>>,
    tags: HashMap<String, Vec<usize>>,
    rest: Vec<usize>,
    // Rules that can create a generated box, in source order. Other rules
    // for one, such as a universal box-sizing reset, never start a match.
    generators: Vec<usize>,
    // Siblings typically match the same small number of rules. Reuse only
    // buffer capacity, retaining the largest lists until this pass ends.
    candidates: Vec<usize>,
    matches: Vec<(Specificity, usize)>,
}

impl<'a> Rules<'a> {
    fn new(mut list: Vec<Rule<'a>>, faces: Faces) -> Self {
        let mut rules = Self {
            faces,
            ..Self::default()
        };
        for (index, rule) in list.iter_mut().enumerate() {
            // The last eligible sheet may define the first rule's family.
            // Replace each borrowed body in place before exposing the index.
            if let Body::Source(source) = rule.body {
                rule.body = Body::Parsed(with_faces(source, &rules.faces));
            }
            rules.has_custom |= rule.declarations().iter().any(|d| d.custom().is_some());
            if rule.selectors.iter().any(|s| s.side().is_some())
                && rule.declarations().iter().any(Declaration::sets_content)
            {
                rules.generators.push(index);
            }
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

    fn collect_candidates(&mut self, doc: &Document, id: NodeId) {
        let found = &mut self.candidates;
        found.clear();
        found.extend_from_slice(&self.rest);
        if let Some(NodeKind::Element { name, attributes }) = doc.get(id).map(|n| &n.kind) {
            let mut add = |bucket: Option<&Vec<usize>>| {
                if let Some(indices) = bucket {
                    found.extend_from_slice(indices);
                }
            };
            add(self.tags.get(name.as_str()));
            if !self.attribute_names.is_empty() {
                for name in attributes.keys() {
                    add(self.attribute_names.get(name));
                }
            }
            if let Some(id) = attributes.get("id") {
                add(self.ids.get(id.as_str()));
            }
            if !self.classes.is_empty()
                && let Some(list) = attributes.get("class")
            {
                // Charge each matching class only once, even on a long list
                // of repeats. One matching class needs no hash table storage.
                let mut first = None;
                let mut others = std::collections::HashSet::new();
                for class in list.split_ascii_whitespace() {
                    if first == Some(class) {
                        continue;
                    }
                    if let Some(bucket) = self.classes.get(class) {
                        if first.is_none() {
                            first = Some(class);
                        } else if !others.insert(class) {
                            continue;
                        }
                        add(Some(bucket));
                    }
                }
            }
        }
        // Restore source order and drop rules reached through several arms.
        found.sort_unstable();
        found.dedup();
    }

    /// The boxes that some rule gives content to beside this element.
    /// Call right after `apply` for the same element.
    pub(super) fn sides(&self, doc: &Document, id: NodeId) -> [bool; 2] {
        let mut sides = [false; 2];
        if self.generators.is_empty() {
            return sides;
        }
        for index in &self.candidates {
            if self.generators.binary_search(index).is_err() {
                continue;
            }
            for selector in &self.list[*index].selectors {
                if let Some(side) = selector.side() {
                    let found = &mut sides[side as usize];
                    *found = *found || selector.score(doc, id, self.positions.as_ref()).is_some();
                }
            }
        }
        sides
    }

    pub(super) fn apply(
        &mut self,
        doc: &Document,
        (id, side): (NodeId, Option<Side>),
        element: &str,
        inline: &'a str,
        style: &mut Specified,
        parent: &Environment<'a>,
    ) -> Environment<'a> {
        if self.list.is_empty() && inline.is_empty() {
            return parent.clone();
        }
        self.collect_candidates(doc, id);
        let matches = &mut self.matches;
        matches.clear();
        for &index in &self.candidates {
            let rule = &self.list[index];
            if let Some(score) = rule
                .selectors
                .iter()
                .filter(|s| s.side() == side)
                .filter_map(|s| s.score(doc, id, self.positions.as_ref()))
                .max()
            {
                matches.push((score, index));
            }
        }
        // Stable sorting preserves sheet and declaration order for equal scores.
        // Author declarations override the UA defaults, inline wins within each
        // importance level, and important rules follow all normal declarations.
        matches.sort_by_key(|&(score, _)| score);
        let inline = if inline.is_empty() {
            Vec::new()
        } else {
            with_faces(inline, &self.faces)
        };
        let ordered = || {
            [false, true].into_iter().flat_map(|important| {
                matches
                    .iter()
                    .flat_map(|&(_, index)| self.list[index].declarations().iter())
                    .chain(&inline)
                    .filter(move |d| d.important == important)
            })
        };
        // A reference can precede its definition. Only run the custom pass
        // where a sheet or attribute can contribute definitions.
        let env = if self.has_custom || inline.iter().any(|d| d.custom().is_some()) {
            parent.cascade(ordered().filter_map(Declaration::custom))
        } else {
            parent.clone()
        };
        for declaration in ordered() {
            declaration.apply(style, &env, element);
        }
        env
    }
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
    let (mut rules, _) = stylesheets(&doc, &elements, &|_| None, Default::default(), None);
    let id = *elements.last().unwrap();
    rules.collect_candidates(&doc, id);
    assert_eq!(rules.candidates, [0, 1, 2]);
    assert_eq!(super::compute(&doc, &|_| None)[&id].color, 0xff0000ff);
}

#[cfg(test)]
#[test]
fn a_match_cannot_carry_into_a_sibling_or_overwrite_its_inline_variable() {
    let html = "<style>.a,.b,#x{--ink:red;color:var(--ink)!important}
        .b{color:green!important}</style>
        <p id=x class='b a b'></p><p id=y></p>
        <p id=z class=b style='--ink:blue;color:var(--ink)!important'></p>";
    let doc = crate::html::parse([html.as_bytes()], None).unwrap();
    let ids = super::elements(&doc);
    let styles = super::compute(&doc, &|_| None);
    let last = &ids[ids.len() - 3..];
    assert_eq!(styles[&last[0]].color, 0xff0000ff);
    assert_eq!(styles[&last[1]].color, 0x000000ff);
    assert_eq!(styles[&last[2]].color, 0x0000ffff);
}
