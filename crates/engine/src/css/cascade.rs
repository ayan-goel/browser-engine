//! Author rules, filed by the most selective name each selector needs. A
//! theme has thousands of rules and an element matches a few, so testing
//! every pair dominated the cascade.
use super::{
    declaration::{Declaration, Specified, with_faces},
    selector::{
        Key, Selector, Side,
        tree::{Atom, Map, Spot, Tree},
    },
    typography::Faces,
    variables::{Environment, Recent},
};
use std::cell::OnceCell;
use std::rc::Rc;

mod import;
mod media;
mod sheet;
mod source;
mod supports;
#[cfg(test)]
mod tests;
pub(super) use media::{View, matches as holds};
pub(super) use sheet::stylesheets;
pub(super) use source::references;

/// Rules outside every layer override all layered ones.
const UNLAYERED: u32 = u32::MAX;

struct Rule<'a> {
    source: &'a str,
    layer: u32,
    /// Read on the first match. Most rules of a theme never have one.
    body: OnceCell<Vec<Declaration<'a>>>,
}

type Index = u32;

/// Stands for the element's own style attribute where a rule is expected.
const INLINE: Index = u32::MAX;

#[derive(Default)]
pub(super) struct Rules<'a> {
    faces: Faces,
    list: Vec<Rule<'a>>,
    /// Each arm with the rule it belongs to, in source order.
    arms: Vec<(Rc<Selector<'a>>, Index)>,
    ids: Map<Atom, Vec<Index>>,
    classes: Map<Atom, Vec<Index>>,
    tags: Map<Atom, Vec<Index>>,
    attributes: Map<String, Vec<Index>>,
    rest: Vec<Index>,
    layered: bool,
    /// Arms for a generated box, which most documents have few of.
    sided: bool,
    // Siblings match a similar number of rules. Reuse the capacity.
    matches: Vec<Match>,
    ordered: Vec<(Index, Index)>,
    recent: Recent<'a>,
}

/// Compared in this order: layer, specificity, then source position.
type Match = (u32, u32, Index);

impl<'a> Rules<'a> {
    fn new(list: Vec<Rule<'a>>, arms: Vec<(Rc<Selector<'a>>, Index)>, faces: Faces) -> Self {
        let mut rules = Self {
            faces,
            layered: list.iter().any(|rule| rule.layer != UNLAYERED),
            list,
            ..Self::default()
        };
        for (at, (selector, _)) in arms.iter().enumerate() {
            rules.sided |= selector.side.is_some();
            // The full match still runs, so a bucket only has to hold every
            // arm that could match an element carrying its name.
            let bucket = match selector.key() {
                Key::Id(id) => rules.ids.entry(id).or_default(),
                Key::Class(class) => rules.classes.entry(class).or_default(),
                Key::Tag(tag) => rules.tags.entry(tag).or_default(),
                Key::Attribute(name) => rules.attributes.entry(name.into()).or_default(),
                Key::Any => &mut rules.rest,
            };
            bucket.push(at as Index);
        }
        rules.arms = arms;
        rules
    }

    fn declarations(&self, rule: Index) -> &[Declaration<'a>] {
        let rule = &self.list[rule as usize];
        rule.body
            .get_or_init(|| with_faces(rule.source, &self.faces))
    }

    /// Visit each arm that could match the element, once.
    fn candidates(&self, tree: &Tree<'_>, spot: Spot, mut visit: impl FnMut(Index)) {
        let element = tree.get(spot).expect("a listed element");
        let mut all = |bucket: Option<&Vec<Index>>| {
            bucket.into_iter().flatten().for_each(|at| visit(*at));
        };
        all(Some(&self.rest));
        all(self.tags.get(&element.name));
        all(self.ids.get(&element.id));
        if !self.classes.is_empty() {
            for class in tree.classes(element) {
                all(self.classes.get(class));
            }
        }
        if !self.attributes.is_empty() {
            for name in tree.attributes(element).keys() {
                all(self.attributes.get(name));
            }
        }
    }

    /// The boxes that some rule gives content to beside this element.
    pub(super) fn sides(&self, tree: &Tree<'_>, spot: Spot) -> [bool; 2] {
        let mut sides = [false; 2];
        if self.sided {
            self.candidates(tree, spot, |at| {
                let (selector, rule) = &self.arms[at as usize];
                if let Some(side) = selector.side
                    && !sides[side as usize]
                    && selector.matches(tree, spot)
                {
                    let mut body = self.declarations(*rule).iter();
                    sides[side as usize] = body.any(Declaration::sets_content);
                }
            });
        }
        sides
    }

    pub(super) fn apply(
        &mut self,
        tree: &Tree<'_>,
        (spot, side): (Spot, Option<Side>),
        element: &str,
        inline: &'a str,
        style: &mut Specified,
        parent: &Environment<'a>,
    ) -> Environment<'a> {
        let mut matches = std::mem::take(&mut self.matches);
        let mut recent = std::mem::take(&mut self.recent);
        matches.clear();
        self.candidates(tree, spot, |at| {
            let (selector, rule) = &self.arms[at as usize];
            if selector.side == side && selector.matches(tree, spot) {
                let layer = self.list[*rule as usize].layer;
                matches.push((layer, selector.specificity, *rule));
            }
        });
        // Author declarations override the UA defaults, inline wins within
        // each importance level, and important rules follow all normal ones.
        // A rule reached through several arms applies again at its heaviest.
        matches.sort_unstable();
        let inline = if inline.is_empty() {
            Vec::new()
        } else {
            with_faces(inline, &self.faces)
        };
        // Importance reverses the order of layers but not what is in them.
        let mut reversed = Vec::new();
        if self.layered {
            reversed.clone_from(&matches);
            reversed.sort_unstable_by_key(|&(layer, score, rule)| (!layer, score, rule));
        }
        let strong = if self.layered { &reversed } else { &matches };
        // Places of declarations in the order they apply. The buffer serves
        // every element, because a page has far more of those than rules.
        let mut ordered = std::mem::take(&mut self.ordered);
        ordered.clear();
        for (list, important) in [(&matches, false), (strong, true)] {
            for &(.., rule) in list {
                let body = self.declarations(rule).iter().enumerate();
                let kept = body.filter(|(_, d)| d.important == important);
                ordered.extend(kept.map(|(at, _)| (rule, at as Index)));
            }
            let own = inline.iter().enumerate();
            let kept = own.filter(|(_, d)| d.important == important);
            ordered.extend(kept.map(|(at, _)| (INLINE, at as Index)));
        }
        let at = |&(rule, at): &(Index, Index)| match rule {
            INLINE => &inline[at as usize],
            rule => &self.declarations(rule)[at as usize],
        };
        // A reference can precede its definition.
        let env = if ordered.iter().any(|place| at(place).custom().is_some()) {
            let own = inline.iter().any(|d| d.custom().is_some());
            let recent = (!own).then_some(&mut recent);
            parent.cascade(ordered.iter().filter_map(|p| at(p).custom()), recent)
        } else {
            parent.clone()
        };
        for place in &ordered {
            at(place).apply(style, &env, element, &self.faces);
        }
        self.ordered = ordered;
        self.matches = matches;
        self.recent = recent;
        env
    }
}
