//! Custom properties. Each element that declares some adds one layer over
//! its parent's, so a theme on the root is stored once for the whole page.
mod syntax;

use super::{declaration::Choice, selector::tree::Map, token::Token};
use std::cell::OnceCell;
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
type Value<'a> = Option<Vec<Component<'a>>>;

/// What one list of rules declares, whichever element it applies to.
struct Declared<'a> {
    winners: Vec<Rc<Custom<'a>>>,
    places: Map<Rc<str>, usize>,
}

struct Layer<'a> {
    declared: Rc<Declared<'a>>,
    /// Substituted on first use, in the order of the winners. A theme sets
    /// hundreds of names on every element, and most are never read there.
    values: OnceCell<Box<[OnceCell<Value<'a>>]>>,
    parent: Environment<'a>,
}

/// The declarations of a layer by address, in the order they apply.
type Source<'a> = Vec<*const Custom<'a>>;

/// Recent layers with the parent and the declarations each came from.
/// Siblings usually match the same rules and then share one result, and
/// other elements at least share what those rules declare.
#[derive(Default)]
pub(super) struct Recent<'a> {
    layers: Ring<(Environment<'a>, Source<'a>, Environment<'a>)>,
    declared: Ring<(Source<'a>, Rc<Declared<'a>>)>,
}

const RECENT: usize = 8;

struct Ring<T>(Vec<T>, usize);

impl<T> Default for Ring<T> {
    fn default() -> Self {
        Self(Vec::new(), 0)
    }
}

impl<T> Ring<T> {
    fn push(&mut self, entry: T) {
        if self.0.len() < RECENT {
            self.0.push(entry);
        } else {
            self.0[self.1] = entry;
            self.1 = (self.1 + 1) % RECENT;
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Environment<'a>(Option<Rc<Layer<'a>>>);

impl<'a> Declared<'a> {
    fn new<'s>(declarations: impl Iterator<Item = &'s Rc<Custom<'a>>>) -> Self
    where
        'a: 's,
    {
        let mut winners: Vec<&Rc<Custom<'a>>> = Vec::new();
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
        let named = winners.iter().enumerate();
        Self {
            places: named.map(|(at, w)| (w.key.clone(), at)).collect(),
            winners: winners.into_iter().cloned().collect(),
        }
    }
}

impl<'a> Environment<'a> {
    fn is(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }

    fn get(&self, key: &str) -> Option<&[Component<'a>]> {
        let mut environment = self;
        while let Some(layer) = &environment.0 {
            if let Some(&at) = layer.declared.places.get(key) {
                return environment.value(layer, at).as_deref();
            }
            environment = &layer.parent;
        }
        None
    }

    fn value<'l>(&self, layer: &'l Layer<'a>, at: usize) -> &'l Value<'a> {
        let cells = layer.cells();
        if cells[at].get().is_none() {
            let mut work = Work {
                layer,
                environment: self,
                open: Map::default(),
            };
            work.settle(at, 0);
        }
        cells[at].get().expect("the work settled this value")
    }

    /// Pass `recent` only if every declaration belongs to a sheet's rule.
    pub(super) fn cascade<'s>(
        &self,
        declarations: impl Iterator<Item = &'s Rc<Custom<'a>>> + Clone,
        recent: Option<&mut Recent<'a>>,
    ) -> Self
    where
        'a: 's,
    {
        let layer = |declared: Rc<Declared<'a>>| {
            if declared.winners.is_empty() {
                return self.clone();
            }
            Environment(Some(Rc::new(Layer {
                declared,
                values: OnceCell::new(),
                parent: self.clone(),
            })))
        };
        let Some(recent) = recent else {
            return layer(Rc::new(Declared::new(declarations)));
        };
        // INVARIANT: Rules outlive the whole style pass, so equal addresses
        // name the same declaration. Inline ones do not. Their memory can
        // return with other text, so they never take part.
        let source: Source<'a> = declarations.clone().map(Rc::as_ptr).collect();
        let same = |entry: &&(Self, Source<'a>, Self)| entry.0.is(self) && entry.1 == source;
        if let Some((.., found)) = recent.layers.0.iter().find(same) {
            return found.clone();
        }
        let known = recent.declared.0.iter().find(|entry| entry.0 == source);
        let declared = if let Some((_, declared)) = known {
            declared.clone()
        } else {
            let declared = Rc::new(Declared::new(declarations));
            recent.declared.push((source.clone(), declared.clone()));
            declared
        };
        let result = layer(declared);
        recent.layers.push((self.clone(), source, result.clone()));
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

impl<'a> Layer<'a> {
    fn cells(&self) -> &[OnceCell<Value<'a>>] {
        let cells = || self.declared.winners.iter().map(|_| OnceCell::new());
        self.values.get_or_init(|| cells().collect())
    }
}

/// Substitute one value of a layer after the layer's own ones that it names.
struct Work<'a, 'l> {
    layer: &'l Layer<'a>,
    /// The environment whose top is this layer.
    environment: &'l Environment<'a>,
    /// Values whose dependencies are being settled, with their level.
    open: Map<u32, usize>,
}

impl<'a> Work<'a, '_> {
    /// Returns the outermost level of a cycle that this value belongs to.
    /// Every member of a cycle is invalid. A value that only refers to one
    /// from outside may still recover through its own fallback.
    ///
    /// INVARIANT: A value is expanded only after every dependency in this
    /// layer has settled, so expansion never starts another settlement here.
    fn settle(&mut self, at: usize, level: usize) -> usize {
        let cell = &self.layer.cells()[at];
        if cell.get().is_some() {
            return usize::MAX;
        }
        if let Some(&outer) = self.open.get(&(at as u32)) {
            return outer;
        }
        self.open.insert(at as u32, level);
        let declared = &self.layer.declared;
        let winner = &declared.winners[at];
        let mut cycle = usize::MAX;
        if let Choice::Value(template) = &winner.value {
            for key in &template.dependencies {
                if let Some(&next) = declared.places.get(key) {
                    // Deep chains of references are bounded like nesting.
                    cycle = cycle.min(if level >= 256 {
                        level
                    } else {
                        self.settle(next, level + 1)
                    });
                }
            }
        }
        let value = match &winner.value {
            Choice::Value(template) if cycle > level => self.environment.expand(template),
            _ => None,
        };
        let _ = cell.set(value);
        if cycle < level { cycle } else { usize::MAX }
    }
}
