//! Selector matching over the numbered tree. Parsing resolves every name
//! first, so matching reads no strings except attribute values.
mod attribute;
#[cfg(test)]
mod links;
#[cfg(test)]
mod list_tests;
mod nth;
mod parse;
mod pseudo;
mod simple;
#[cfg(test)]
mod structural_tests;
#[cfg(test)]
mod tests;
pub(super) mod tree;

use attribute::Attribute;
use nth::Nth;
pub(super) use parse::{Place, list};
pub(super) use pseudo::Side;
pub use simple::SimpleSelector;
use std::rc::Rc;
use tree::{Atom, Element, Kind, Spot, Tree, mark};

/// Counts of IDs, then classes, then names, packed to compare as one.
pub(super) type Specificity = u32;

#[derive(Clone, Copy, PartialEq)]
enum Combinator {
    Descendant,
    Child,
    Next,
    Later,
}

pub(super) struct Selector<'a> {
    /// The subject first. Each entry says how the next one relates to it.
    chain: Vec<(Compound<'a>, Combinator)>,
    pub specificity: Specificity,
    pub side: Option<Side>,
    /// Marks of names that some ancestor of the subject must carry.
    needs: u64,
    /// The first combinator of a relative selector inside `:has`.
    lead: Combinator,
}

pub(super) type List<'a> = Rc<[Rc<Selector<'a>>]>;

enum Test<'a> {
    Attribute(Attribute<'a>),
    Nth(Nth),
    Root,
    /// The element that `:has` or a relative selector starts from.
    Scope,
    Empty,
    Hyperlink,
    Checked,
    Enabled(bool),
    Required(bool),
    Placeholder,
    Editable(bool),
    Language(&'a str),
    Is(List<'a>),
    Not(List<'a>),
    Has(List<'a>),
    Never,
}

/// A zero name places no demand on the element.
#[derive(Default)]
struct Compound<'a> {
    tag: Atom,
    id: Atom,
    classes: Vec<Atom>,
    tests: Vec<Test<'a>>,
}

/// The most selective name an element must carry to match a selector.
pub(super) enum Key<'s> {
    Id(Atom),
    Class(Atom),
    Tag(Atom),
    Attribute(&'s str),
    Any,
}

#[derive(PartialEq)]
enum Outcome {
    Yes,
    /// Another candidate for the previous compound may still match.
    No,
    /// No ancestor is left, so every other candidate fails as well.
    Exhausted,
}

impl Selector<'_> {
    pub(super) fn key(&self) -> Key<'_> {
        let subject = &self.chain[0].0;
        if subject.id != 0 {
            Key::Id(subject.id)
        } else if let Some(class) = subject.classes.first() {
            Key::Class(*class)
        } else if subject.tag != 0 {
            Key::Tag(subject.tag)
        } else {
            subject
                .tests
                .iter()
                .find_map(|test| match test {
                    Test::Attribute(test) => Some(Key::Attribute(&test.name)),
                    _ => None,
                })
                .unwrap_or(Key::Any)
        }
    }

    pub(super) fn matches(&self, tree: &Tree<'_>, spot: Spot) -> bool {
        self.within(tree, spot, 0)
    }

    fn within(&self, tree: &Tree<'_>, spot: Spot, scope: Spot) -> bool {
        tree.get(spot).is_some_and(|e| self.needs & !e.above == 0)
            && self.run(tree, spot, 0, scope) == Outcome::Yes
    }

    /// Match the compound at `at` on this element and the rest from there.
    fn run(&self, tree: &Tree<'_>, spot: Spot, at: usize, scope: Spot) -> Outcome {
        let Some(element) = tree.get(spot) else {
            return Outcome::No;
        };
        let (compound, relation) = &self.chain[at];
        if !compound.matches(tree, (spot, element), scope) {
            return Outcome::No;
        }
        if at + 1 == self.chain.len() {
            return Outcome::Yes;
        }
        let step = |e: &Element| match relation {
            Combinator::Descendant | Combinator::Child => e.parent,
            Combinator::Next | Combinator::Later => e.previous,
        };
        let mut other = step(element);
        let once = matches!(relation, Combinator::Child | Combinator::Next);
        while let Some(next) = tree.get(other) {
            match self.run(tree, other, at + 1, scope) {
                Outcome::No if !once => other = step(next),
                outcome => return outcome,
            }
        }
        match relation {
            Combinator::Descendant | Combinator::Child => Outcome::Exhausted,
            Combinator::Next | Combinator::Later => Outcome::No,
        }
    }

    /// Whether some element placed relative to `from` matches.
    fn found_from(&self, tree: &Tree<'_>, spot: Spot, from: &Element) -> bool {
        // Only the part of the page that the first combinator can reach.
        let last = match self.lead {
            Combinator::Descendant | Combinator::Child => from.last,
            Combinator::Next | Combinator::Later => tree
                .get(from.parent)
                .map_or(from.last, |parent| parent.last),
        };
        (spot + 1..=last).any(|other| self.within(tree, other, spot))
    }
}

impl Compound<'_> {
    fn matches(&self, tree: &Tree<'_>, (spot, e): (Spot, &Element), scope: Spot) -> bool {
        (self.tag == 0 || self.tag == e.name)
            && (self.id == 0 || self.id == e.id)
            && (self.classes.is_empty() || {
                let own = tree.classes(e);
                self.classes.iter().all(|class| own.contains(class))
            })
            && self
                .tests
                .iter()
                .all(|test| test.matches(tree, (spot, e), scope))
    }

    /// Marks this compound demands of whatever element it lands on.
    fn marks(&self) -> u64 {
        let one = |kind, atom| if atom == 0 { 0 } else { mark(kind, atom) };
        self.classes
            .iter()
            .fold(one(Kind::Tag, self.tag) | one(Kind::Id, self.id), |m, c| {
                m | one(Kind::Class, *c)
            })
    }
}

impl Test<'_> {
    fn matches(&self, tree: &Tree<'_>, (spot, e): (Spot, &Element), scope: Spot) -> bool {
        let attributes = || tree.attributes(e);
        let has = |name: &str| attributes().contains_key(name);
        let tag = |names: &[&str]| names.iter().any(|n| tree.is(e, n));
        let any = |list: &List<'_>| list.iter().any(|s| s.within(tree, spot, scope));
        match self {
            Self::Attribute(test) => test.matches(attributes()),
            Self::Nth(nth) => nth.matches(tree, e),
            Self::Root => e.parent == 0,
            Self::Scope => spot == scope || scope == 0 && e.parent == 0,
            Self::Empty => tree.hollow(e),
            Self::Hyperlink => tag(&["a", "area"]) && has("href"),
            Self::Checked => {
                tag(&["input"]) && has("checked") || tag(&["option"]) && has("selected")
            }
            Self::Enabled(wanted) => {
                tag(&[
                    "input", "button", "select", "textarea", "fieldset", "option",
                ]) && has("disabled") != *wanted
            }
            Self::Required(wanted) => {
                tag(&["input", "select", "textarea"]) && has("required") == *wanted
            }
            Self::Placeholder => {
                tag(&["input", "textarea"])
                    && has("placeholder")
                    && attributes().get("value").is_none_or(String::is_empty)
            }
            Self::Editable(wanted) => {
                let field = tag(&["input", "textarea"]) && !has("readonly") && !has("disabled");
                (field || has("contenteditable")) == *wanted
            }
            Self::Language(wanted) => tree.language(e).is_some_and(|actual| {
                let head = actual.get(..wanted.len());
                head.is_some_and(|head| head.eq_ignore_ascii_case(wanted))
                    && matches!(actual.as_bytes().get(wanted.len()), None | Some(b'-'))
            }),
            Self::Is(list) => any(list),
            Self::Not(list) => !any(list),
            Self::Has(list) => list.iter().any(|s| s.found_from(tree, spot, e)),
            Self::Never => false,
        }
    }
}

impl Tree<'_> {
    fn is(&self, element: &Element, name: &str) -> bool {
        self.atom(name, Kind::Tag) == Some(element.name)
    }

    /// Comments do not count. Any character of text does.
    fn hollow(&self, element: &Element) -> bool {
        use crate::html::NodeKind;
        let node = self.doc.get(element.node).expect("a live element");
        node.children.iter().all(|id| {
            matches!(
                self.doc.get(*id).map(|n| &n.kind),
                Some(NodeKind::Comment(_)) | None
            )
        })
    }

    fn language(&self, element: &Element) -> Option<&str> {
        let mut at = Some(element);
        while let Some(element) = at {
            if let Some(value) = self.attributes(element).get("lang") {
                return Some(value);
            }
            at = self.get(element.parent);
        }
        None
    }
}
