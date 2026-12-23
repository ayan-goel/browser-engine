//! Bounded custom property computation for solid colors and box values.
mod syntax;

use super::{declaration::Choice, token::Token};
use std::rc::Rc;
pub(super) use syntax::{Component, Template, tokens};

// One bit per local winner bounds transitive closure. The depth limit fits
// an RGB function, a calculation and its existing 32 nested math groups.
const MAX_NAMES: usize = u32::BITS as usize;
const MAX_DEPTH: usize = 34;
const MAX_COMPONENTS: usize = 128;

pub(super) struct Custom<'a> {
    key: Rc<str>,
    value: Choice<Template<'a>>,
}

impl<'a> Custom<'a> {
    pub(super) fn parse(raw: &str, input: &[Token<'a>]) -> Option<Self> {
        let value = match input {
            [Token::Name(s)] if s.eq_ignore_ascii_case("initial") => Choice::Initial,
            [Token::Name(s)]
                if s.eq_ignore_ascii_case("inherit") || s.eq_ignore_ascii_case("unset") =>
            {
                Choice::Inherit
            }
            _ => Choice::Value(Template::parse(input)?),
        };
        Some(Self {
            key: syntax::name(raw)?,
            value,
        })
    }
}

type Values<'a> = Vec<(Rc<str>, Rc<Vec<Component<'a>>>)>;

// Share the parent's already substituted values. Ordinary documents never
// allocate a map, and no property storage escapes the ancestry stack.
#[derive(Clone, Default)]
pub(super) struct Environment<'a>(Option<Rc<Values<'a>>>);

impl<'a> Environment<'a> {
    fn get(&self, key: &str) -> Option<&[Component<'a>]> {
        self.0
            .as_ref()?
            .iter()
            .find_map(|(name, value)| (name.as_ref() == key).then_some(value.as_slice()))
    }

    pub(super) fn cascade<'s>(&self, declarations: impl Iterator<Item = &'s Custom<'a>>) -> Self
    where
        'a: 's,
    {
        let mut winners: Vec<&Custom<'a>> = Vec::new();
        let mut names = self.0.as_ref().map_or(0, |values| values.len());
        for declaration in declarations {
            if let Some(slot) = winners.iter_mut().find(|d| d.key == declaration.key) {
                *slot = declaration;
                continue;
            }
            if self.get(&declaration.key).is_none() {
                if names == MAX_NAMES {
                    continue;
                }
                names += 1;
            }
            winners.push(declaration);
        }
        if winners.is_empty() {
            return self.clone();
        }

        let mut result = self.clone();
        // A local invalid value must shadow an inherited value. Only explicit
        // inheritance and unset retain the parent's computed tokens.
        let map = Rc::make_mut(result.0.get_or_insert_with(Rc::default));
        for winner in &winners {
            if !matches!(winner.value, Choice::Inherit) {
                map.retain(|(name, _)| *name != winner.key);
            }
        }
        for index in dependency_order(&winners) {
            let winner = winners[index];
            if let Choice::Value(template) = &winner.value
                && let Some(parts) = result.expand(template)
            {
                Rc::make_mut(result.0.get_or_insert_with(Rc::default))
                    .push((winner.key.clone(), Rc::new(parts)));
            }
        }
        result
    }

    pub(super) fn expand(&self, template: &Template<'a>) -> Option<Vec<Component<'a>>> {
        let mut output = Vec::new();
        let mut remaining = MAX_COMPONENTS;
        self.append(&template.parts, &mut output, 0, &mut remaining)?;
        Some(output)
    }

    fn append(
        &self,
        parts: &[Component<'a>],
        output: &mut Vec<Component<'a>>,
        depth: usize,
        remaining: &mut usize,
    ) -> Option<()> {
        // Charge every copied component before allocation, including repeated
        // references inside nested math. Never build an unbounded intermediate.
        if depth > MAX_DEPTH {
            return None;
        }
        for part in parts {
            if let Component::Reference(key, fallback) = part {
                let source = self.get(key).or(fallback.as_deref())?;
                self.append(source, output, depth, remaining)?;
                continue;
            }
            *remaining = remaining.checked_sub(1)?;
            output.push(match part {
                Component::Leaf(token) => Component::Leaf(*token),
                Component::Nested(name, args) => {
                    let mut children = Vec::new();
                    self.append(args, &mut children, depth + 1, remaining)?;
                    Component::Nested(name, children)
                }
                Component::Reference(..) => unreachable!(),
            });
        }
        Some(())
    }
}

fn dependency_order(winners: &[&Custom<'_>]) -> Vec<usize> {
    let mut edges = [0u32; MAX_NAMES];
    for (i, winner) in winners.iter().enumerate() {
        if let Choice::Value(template) = &winner.value {
            for key in &template.dependencies {
                if let Some(j) = winners.iter().position(|d| d.key == *key) {
                    edges[i] |= 1 << j;
                }
            }
        }
    }
    // Transitive closure marks only cycle members as self-reachable. A
    // downstream reference may still recover through its own fallback.
    for j in 0..winners.len() {
        for i in 0..winners.len() {
            if edges[i] & (1 << j) != 0 {
                edges[i] |= edges[j];
            }
        }
    }
    let mut order: Vec<_> = (0..winners.len())
        .filter(|&i| edges[i] & (1 << i) == 0)
        .collect();
    // Every acyclic dependency reaches a strict subset of its user's keys.
    order.sort_unstable_by_key(|&i| edges[i].count_ones());
    order
}
