mod attribute;
pub(super) mod child;
mod compound;
mod pseudo;
pub(super) use pseudo::Side;
#[cfg(test)]
mod list_tests;
#[cfg(test)]
mod structural_tests;
#[cfg(test)]
mod tests;

use crate::html::{Document, NodeId, NodeKind, Quirks};
use attribute::Attribute;
use child::{Child, Positions};
use compound::Budget;
use std::collections::BTreeMap;

use super::token::{
    Token::{self, *},
    trim,
};

pub(super) type Specificity = (usize, usize, usize);

pub(super) struct Selector<'a> {
    // Each chain uses only child combinators. Whitespace separates chains.
    chains: Vec<Vec<Compound<'a>>>,
    specificity: Specificity,
    side: Option<Side>,
}

/// The most selective name an element must carry to match a selector.
pub(super) enum Key<'a> {
    Id(&'a str),
    Class(&'a str),
    Tag(&'a str),
    Attribute(String),
    Any,
}

enum Predicate<'a> {
    Attribute(Attribute<'a>),
    Child(Child),
    List {
        arms: Vec<Compound<'a>>,
        negate: bool,
    },
}

#[derive(Default)]
struct Compound<'a> {
    root: bool,
    predicates: Vec<Predicate<'a>>,
    tag: Option<&'a str>,
    ids: Vec<&'a str>,
    classes: Vec<&'a str>,
}

impl Compound<'_> {
    fn names_match(&self, doc: &Document, attributes: &BTreeMap<String, String>) -> bool {
        // Quirk: class and ID selectors ignore ASCII case.
        let fold = doc.quirks() == Quirks::Full;
        let same = |a: &str, b: &str| a == b || fold && a.eq_ignore_ascii_case(b);
        self.ids
            .iter()
            .all(|id| attributes.get("id").is_some_and(|value| same(value, id)))
            && self.classes.iter().all(|class| {
                attributes
                    .get("class")
                    .is_some_and(|list| list.split_ascii_whitespace().any(|c| same(c, class)))
            })
    }

    fn needs_positions(&self) -> bool {
        self.predicates.iter().any(|test| match test {
            Predicate::Child(_) => true,
            Predicate::List { arms, .. } => arms.iter().any(Self::needs_positions),
            Predicate::Attribute(_) => false,
        })
    }

    fn matches(
        &self,
        doc: &Document,
        id: NodeId,
        positions: Option<&Positions>,
        up: usize,
    ) -> bool {
        let Some(node) = doc.get(id) else {
            return false;
        };
        let NodeKind::Element { name, attributes } = &node.kind else {
            return false;
        };
        if self.root && node.parent != Some(doc.root()) {
            return false;
        }
        self.tag.is_none_or(|tag| tag.eq_ignore_ascii_case(name))
            && self.names_match(doc, attributes)
            && self.predicates.iter().all(|test| match test {
                Predicate::Attribute(test) => test.matches(attributes),
                Predicate::Child(test) => positions.is_some_and(|path| test.matches(path, up)),
                // Alternatives test the same element and position. Keeping the
                // tree intact avoids multiplying chained lists into selectors.
                Predicate::List { arms, negate } => {
                    arms.iter().any(|arm| arm.matches(doc, id, positions, up)) != *negate
                }
            })
    }
}

impl<'a> Selector<'a> {
    pub(super) fn list(tokens: &[Token<'a>]) -> Option<Vec<Self>> {
        // INVARIANT: partial parsing would broaden invalid selectors to their
        // supported prefixes. A single bad arm invalidates the entire list.
        tokens
            .split(|t| *t == Delim(','))
            .map(Self::parse)
            .collect()
    }

    fn parse(tokens: &[Token<'a>]) -> Option<Self> {
        let (subject, side) = pseudo::split(trim(tokens));
        let mut tokens = &subject[..];
        // A pseudo-element counts as one type selector.
        let mut specificity = (0, 0, usize::from(side.is_some()));
        // Share the comparison budget across ancestor and subject compounds.
        // Reset only at outer commas. Nested alternatives share this budget.
        let mut remaining = Budget::new();
        let mut chains = Vec::new();
        loop {
            let mut chain = vec![Compound::parse(
                &mut tokens,
                &mut specificity,
                &mut remaining,
            )?];
            while let [Delim('>'), tail @ ..] = trim(tokens) {
                tokens = trim(tail);
                chain.push(Compound::parse(
                    &mut tokens,
                    &mut specificity,
                    &mut remaining,
                )?);
            }
            chains.push(chain);
            match tokens {
                [] => break,
                [Space, ..] => tokens = trim(tokens),
                _ => return None,
            }
        }
        Some(Self {
            chains,
            specificity,
            side,
        })
    }

    /// The generated box this selector addresses, or the element itself.
    pub(super) fn side(&self) -> Option<Side> {
        self.side
    }

    pub(super) fn needs_positions(&self) -> bool {
        self.chains.iter().flatten().any(Compound::needs_positions)
    }

    pub(super) fn key(&self) -> Key<'a> {
        let subject = self.chains.last().and_then(|chain| chain.last());
        subject.map_or(Key::Any, |part| {
            match (&part.ids[..], &part.classes[..], part.tag) {
                ([id, ..], _, _) => Key::Id(id),
                (_, [class, ..], _) => Key::Class(class),
                (_, _, Some(tag)) => Key::Tag(tag),
                _ => part
                    .predicates
                    .iter()
                    .find_map(|test| match test {
                        Predicate::Attribute(test) => Some(Key::Attribute(test.name.clone())),
                        // Inner keys can be optional or negated.
                        Predicate::Child(_) | Predicate::List { .. } => None,
                    })
                    .unwrap_or(Key::Any),
            }
        })
    }

    pub(super) fn score(
        &self,
        doc: &Document,
        id: NodeId,
        positions: Option<&Positions>,
    ) -> Option<Specificity> {
        let mut candidate = (id, 0);
        for (index, chain) in self.chains.iter().rev().enumerate() {
            loop {
                // Retry a full child chain at the next ancestor. The nearest
                // complete match leaves every higher ancestor available.
                let matched = chain.iter().rev().try_fold(candidate, |(id, up), part| {
                    if !part.matches(doc, id, positions, up) {
                        return None;
                    }
                    Some((doc.get(id)?.parent?, up + 1))
                });
                if let Some(parent) = matched {
                    candidate = parent;
                    break;
                }
                if index == 0 {
                    return None;
                }
                candidate = (doc.get(candidate.0)?.parent?, candidate.1 + 1);
            }
        }
        Some(self.specificity)
    }
}

/// A single fixture DOM test, with the same matching rules as the cascade.
pub struct SimpleSelector<'a>(Compound<'a>);

impl<'a> SimpleSelector<'a> {
    pub fn parse(source: &'a str) -> Option<Self> {
        // Allow the full attribute body plus its brackets. The stylesheet
        // scanner discards even an unterminated comment, so exclude comment
        // openers here before a malformed suffix can disappear.
        if source.len() > 514 || source.contains("/*") {
            return None;
        }
        let tokens = super::token::tokenize(source);
        let mut rest = trim(&tokens);
        match rest {
            [Name(name) | Hash(name)] | [Delim('.'), Name(name)] if name.is_ascii() => {}
            [Brackets(_)] => {}
            _ => return None,
        }
        let part = Compound::parse(&mut rest, &mut Specificity::default(), &mut Budget::new())?;
        rest.is_empty().then_some(Self(part))
    }

    pub fn matches(&self, doc: &Document, id: NodeId) -> bool {
        self.0.matches(doc, id, None, 0)
    }
}
