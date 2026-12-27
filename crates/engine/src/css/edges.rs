use super::{
    declaration::Choice::{self, *},
    token::Token::{self, Space},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edges<T> {
    pub top: T,
    pub right: T,
    pub bottom: T,
    pub left: T,
}

impl<T: Copy> Edges<T> {
    pub fn all(value: T) -> Self {
        [value; 4].into()
    }

    pub(super) fn map<U>(self, convert: impl Fn(T) -> U) -> Edges<U> {
        Edges {
            top: convert(self.top),
            right: convert(self.right),
            bottom: convert(self.bottom),
            left: convert(self.left),
        }
    }

    pub(super) fn resolve<U: Copy, V: Copy>(
        self,
        parent: Edges<U>,
        compute: impl Fn(T, U) -> V,
    ) -> Edges<V> {
        Edges {
            top: compute(self.top, parent.top),
            right: compute(self.right, parent.right),
            bottom: compute(self.bottom, parent.bottom),
            left: compute(self.left, parent.left),
        }
    }
}

impl<T> From<[T; 4]> for Edges<T> {
    fn from([top, right, bottom, left]: [T; 4]) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

pub(super) fn side(name: &str) -> Option<usize> {
    ["top", "right", "bottom", "left"]
        .iter()
        .position(|&s| name == s)
}

// Only horizontal LTR is supported. Map before cascading so physical
// longhands can independently override the start or end of a pair.
pub(super) enum Target {
    All,
    One(usize),
    Pair([usize; 2]),
}

impl Target {
    pub fn logical(suffix: &str) -> Option<Self> {
        Some(match suffix {
            "inline" => Self::Pair([3, 1]),
            "block" => Self::Pair([0, 2]),
            "inline-start" => Self::One(3),
            "inline-end" => Self::One(1),
            "block-start" => Self::One(0),
            "block-end" => Self::One(2),
            _ => return None,
        })
    }

    pub fn parse<T: Copy>(
        self,
        values: &[Token<'_>],
        parse: impl Fn(&[Token<'_>]) -> Option<T>,
    ) -> Option<Sides<T>> {
        match self {
            Self::All => Sides::parse(None, values, parse),
            Self::One(i) => Sides::parse(Some(i), values, parse),
            Self::Pair(indices) => Sides::pair(indices, values, parse),
        }
    }
}

// Preserve which sides were omitted. Otherwise a single longhand could
// accidentally replace higher-priority declarations on three other sides.
pub(super) enum Sides<T> {
    All([Choice<T>; 4]),
    One(usize, Choice<T>),
    Pair([usize; 2], [Choice<T>; 2]),
}

impl<T: Copy> Sides<T> {
    pub fn parse(
        side: Option<usize>,
        tokens: &[Token<'_>],
        parse: impl Fn(&[Token<'_>]) -> Option<T>,
    ) -> Option<Self> {
        if let Some(i) = side {
            return Some(Self::One(i, Choice::parse(tokens, false, parse)?));
        }
        let values = Choice::parse(tokens, false, |v| {
            let items = v
                .split(|t| *t == Space)
                .filter(|part| !part.is_empty())
                .take(5)
                .map(parse)
                .collect::<Option<Vec<_>>>()?;
            Some(match items.as_slice() {
                [a] => [*a; 4],
                [a, b] => [*a, *b, *a, *b],
                [a, b, c] => [*a, *b, *c, *b],
                [a, b, c, d] => [*a, *b, *c, *d],
                _ => return None,
            })
        })?;
        Some(Self::All(match values {
            Initial => [Initial; 4],
            Inherit => [Inherit; 4],
            Value(items) => items.map(Value),
        }))
    }

    fn pair(
        indices: [usize; 2],
        tokens: &[Token<'_>],
        parse: impl Fn(&[Token<'_>]) -> Option<T>,
    ) -> Option<Self> {
        // A CSS-wide keyword must own the entire pair. Validate the second
        // component before publishing either side to the cascade.
        let values = Choice::parse(tokens, false, |v| {
            let mut parts = v.split(|t| *t == Space).filter(|part| !part.is_empty());
            let start = parse(parts.next()?)?;
            let end = match parts.next() {
                Some(part) => parse(part)?,
                None => start,
            };
            parts.next().is_none().then_some([start, end])
        })?;
        Some(Self::Pair(
            indices,
            match values {
                Initial => [Initial; 2],
                Inherit => [Inherit; 2],
                Value(items) => items.map(Value),
            },
        ))
    }

    pub fn apply(&self, target: &mut [Choice<T>; 4]) {
        match *self {
            Self::All(values) => *target = values,
            Self::One(index, value) => target[index] = value,
            Self::Pair([start, end], [a, b]) => {
                target[start] = a;
                target[end] = b;
            }
        }
    }
}
