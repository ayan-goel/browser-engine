mod attribute;
pub(super) mod child;
#[cfg(test)]
mod structural_tests;
#[cfg(test)]
mod tests;

use crate::html::{Document, NodeId, NodeKind};
use attribute::Attribute;
use child::{Child, Positions};

use super::token::{
    Token::{self, *},
    identifier, trim,
};

pub(super) type Specificity = (usize, usize, usize);

pub(super) struct Selector<'a> {
    // Each chain uses only child combinators. Whitespace separates chains.
    chains: Vec<Vec<Compound<'a>>>,
    specificity: Specificity,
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
}

struct Budget {
    attributes: usize,
    children: usize,
}

#[derive(Default)]
struct Compound<'a> {
    root: bool,
    predicates: Vec<Predicate<'a>>,
    tag: Option<&'a str>,
    ids: Vec<&'a str>,
    classes: Vec<&'a str>,
}

impl<'a> Compound<'a> {
    fn parse(
        tokens: &mut &[Token<'a>],
        score: &mut Specificity,
        remaining: &mut Budget,
    ) -> Option<Self> {
        let mut part = Self::default();
        let before = tokens.len();
        match tokens {
            [Name(tag), tail @ ..] => {
                part.tag = Some(tag);
                *tokens = tail;
                score.2 += 1;
            }
            [Delim('*'), tail @ ..] => *tokens = tail,
            _ => {}
        }
        loop {
            match tokens {
                [Brackets(body), tail @ ..] => {
                    remaining.attributes = remaining.attributes.checked_sub(1)?;
                    part.predicates
                        .push(Predicate::Attribute(Attribute::parse(body)?));
                    *tokens = tail;
                    score.1 += 1;
                }
                [Delim(':'), Name(pseudo), tail @ ..] if pseudo.eq_ignore_ascii_case("root") => {
                    part.root = true;
                    *tokens = tail;
                    score.1 += 1;
                }
                [Delim(':'), token, tail @ ..] => {
                    remaining.children = remaining.children.checked_sub(1)?;
                    part.predicates
                        .push(Predicate::Child(Child::parse(*token)?));
                    *tokens = tail;
                    score.1 += 1;
                }
                [Delim('.'), Name(class), tail @ ..] => {
                    part.classes.push(class);
                    *tokens = tail;
                    score.1 += 1;
                }
                [Hash(id), tail @ ..] if identifier(id) => {
                    part.ids.push(id);
                    *tokens = tail;
                    score.0 += 1;
                }
                _ => break,
            }
        }
        (before != tokens.len()).then_some(part)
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
            && self
                .ids
                .iter()
                .all(|id| attributes.get("id").map(String::as_str) == Some(*id))
            && self.classes.iter().all(|class| {
                attributes
                    .get("class")
                    .is_some_and(|list| list.split_ascii_whitespace().any(|c| c == *class))
            })
            && self.predicates.iter().all(|test| match test {
                Predicate::Attribute(test) => test.matches(attributes),
                Predicate::Child(test) => positions.is_some_and(|path| test.matches(path, up)),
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
        let mut tokens = trim(tokens);
        let mut specificity = Specificity::default();
        // Share the comparison budget across ancestor and subject compounds.
        // Reset at commas so each list arm has the same admission rules.
        let mut remaining = Budget {
            attributes: 16,
            children: 16,
        };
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
        })
    }

    pub(super) fn needs_positions(&self) -> bool {
        self.chains.iter().flatten().any(|part| {
            part.predicates
                .iter()
                .any(|p| matches!(p, Predicate::Child(_)))
        })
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
                        Predicate::Child(_) => None,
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
