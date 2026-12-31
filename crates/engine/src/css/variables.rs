//! Custom properties. Each element that declares some adds one layer over
//! its parent's, so a theme on the root is stored once for the whole page.
mod syntax;

use super::{declaration::Choice, selector::tree::Map, token::Token};
use std::rc::Rc;
pub(super) use syntax::{Component, Template, tokens};

// One substitution may copy this much and nest this deep. References inside
// references multiply, so the count covers everything a value expands to.
const MAX_DEPTH: usize = 34;
const MAX_COMPONENTS: usize = 4096;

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

/// None marks a value that became invalid, which still hides the inherited
/// one of the same name.
type Values<'a> = Map<Rc<str>, Option<Vec<Component<'a>>>>;

struct Layer<'a> {
    values: Values<'a>,
    parent: Environment<'a>,
}

/// Recent layers with the parent and the declarations each came from.
/// Siblings usually match the same rules and then share one result.
#[derive(Default)]
pub(super) struct Recent<'a> {
    entries: Vec<(Environment<'a>, Vec<*const Custom<'a>>, Environment<'a>)>,
    next: usize,
}

const RECENT: usize = 8;

#[derive(Clone, Default)]
pub(super) struct Environment<'a>(Option<Rc<Layer<'a>>>);

impl<'a> Environment<'a> {
    fn is(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }

    fn get(&self, key: &str) -> Option<&[Component<'a>]> {
        let mut layer = self.0.as_deref();
        while let Some(own) = layer {
            if let Some(value) = own.values.get(key) {
                return value.as_deref();
            }
            layer = own.parent.0.as_deref();
        }
        None
    }

    /// Pass `recent` only if every declaration belongs to a sheet's rule.
    pub(super) fn cascade<'s>(
        &self,
        declarations: impl Iterator<Item = &'s Custom<'a>>,
        recent: Option<&mut Recent<'a>>,
    ) -> Self
    where
        'a: 's,
    {
        let mut winners: Vec<&Custom<'a>> = Vec::new();
        let mut places: Map<&str, usize> = Map::default();
        for declaration in declarations {
            match places.get(&*declaration.key) {
                Some(&at) => winners[at] = declaration,
                None => {
                    places.insert(&declaration.key, winners.len());
                    winners.push(declaration);
                }
            }
        }
        // Only an explicit inheritance keeps the parent's value.
        winners.retain(|winner| !matches!(winner.value, Choice::Inherit));
        if winners.is_empty() {
            return self.clone();
        }
        // INVARIANT: Rules outlive the whole style pass, so equal addresses
        // name the same declaration. Inline ones do not. Their memory can
        // return with other text, so they never take part.
        let source: Vec<_> = winners.iter().map(|w| std::ptr::from_ref(*w)).collect();
        if let Some(recent) = &recent {
            let same = |entry: &&(Self, Vec<_>, Self)| entry.0.is(self) && entry.1 == source;
            if let Some((.., layer)) = recent.entries.iter().find(same) {
                return layer.clone();
            }
        }
        let mut work = Work {
            winners: &winners,
            places: winners
                .iter()
                .enumerate()
                .map(|(at, winner)| (&*winner.key, at))
                .collect(),
            state: vec![State::New; winners.len()],
            result: Environment(Some(Rc::new(Layer {
                values: Map::default(),
                parent: self.clone(),
            }))),
        };
        for at in 0..winners.len() {
            work.settle(at, 0);
        }
        if let Some(recent) = recent {
            let entry = (self.clone(), source, work.result.clone());
            if recent.entries.len() < RECENT {
                recent.entries.push(entry);
            } else {
                recent.entries[recent.next] = entry;
                recent.next = (recent.next + 1) % RECENT;
            }
        }
        work.result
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
                self.append(source, output, depth + 1, remaining)?;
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

#[derive(Clone, Copy, PartialEq)]
enum State {
    New,
    Open(usize),
    Done,
}

/// Substitute one element's own declarations, each after those it names.
struct Work<'a, 's> {
    winners: &'s [&'s Custom<'a>],
    places: Map<&'s str, usize>,
    state: Vec<State>,
    result: Environment<'a>,
}

impl<'a> Work<'a, '_> {
    /// Returns the outermost level of a cycle that this value belongs to.
    /// Every member of a cycle is invalid. A value that only refers to one
    /// from outside may still recover through its own fallback.
    fn settle(&mut self, at: usize, level: usize) -> usize {
        match self.state[at] {
            State::Done => return usize::MAX,
            State::Open(outer) => return outer,
            State::New => self.state[at] = State::Open(level),
        }
        let winner = self.winners[at];
        let mut cycle = usize::MAX;
        if let Choice::Value(template) = &winner.value {
            for key in &template.dependencies {
                if let Some(&next) = self.places.get(&**key) {
                    // Deep chains of references are bounded like nesting.
                    cycle = cycle.min(if level >= 256 {
                        level
                    } else {
                        self.settle(next, level + 1)
                    });
                }
            }
        }
        self.state[at] = State::Done;
        let value = match &winner.value {
            Choice::Value(template) if cycle > level => self.result.expand(template),
            _ => None,
        };
        let layer = self.result.0.as_mut().and_then(Rc::get_mut);
        let layer = layer.expect("nothing shares an unfinished layer");
        layer.values.insert(winner.key.clone(), value);
        if cycle < level { cycle } else { usize::MAX }
    }
}
