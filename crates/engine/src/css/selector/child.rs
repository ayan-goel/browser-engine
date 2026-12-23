use crate::{
    css::token::Token::{self, Function, Name},
    html::{Document, NodeId, NodeKind},
};

pub(super) enum Child {
    Last,
    Only,
    Nth { step: i32, offset: i32 },
}

impl Child {
    pub(super) fn parse(token: Token<'_>) -> Option<Self> {
        match token {
            Name(name) if name.eq_ignore_ascii_case("first-child") => {
                Some(Self::Nth { step: 0, offset: 1 })
            }
            Name(name) if name.eq_ignore_ascii_case("last-child") => Some(Self::Last),
            Name(name) if name.eq_ignore_ascii_case("only-child") => Some(Self::Only),
            Function(name, body) if name.eq_ignore_ascii_case("nth-child") => {
                let (step, offset) = formula(body)?;
                Some(Self::Nth { step, offset })
            }
            _ => None,
        }
    }

    pub(super) fn matches(&self, positions: &Positions, up: usize) -> bool {
        let Some(position) = positions.path.iter().rev().nth(up) else {
            return false;
        };
        match *self {
            Self::Last => position.index == position.total,
            Self::Only => position.total == 1,
            Self::Nth { step: 0, offset } => position.index == offset,
            Self::Nth { step, offset } => {
                // The DOM cap and coefficient bound keep this difference in i32.
                // Divisibility alone would also accept negative values of n.
                let delta = position.index - offset;
                delta % step == 0 && delta / step >= 0
            }
        }
    }
}

fn integer(text: &str) -> Option<i32> {
    let number = text.parse::<i32>().ok()?;
    (number.unsigned_abs() <= 1_000_000).then_some(number)
}

fn formula(body: &str) -> Option<(i32, i32)> {
    // Parse the bounded raw argument. Numeric tokens lose the difference
    // between integers, decimal fractions and exponent notation.
    if body.len() > 64 {
        return None;
    }
    let text = body.trim_ascii();
    if text.eq_ignore_ascii_case("odd") {
        return Some((2, 1));
    }
    if text.eq_ignore_ascii_case("even") {
        return Some((2, 0));
    }
    let Some((prefix, suffix)) = text.split_once(['n', 'N']) else {
        return Some((0, integer(text)?));
    };
    let step = match prefix {
        "" | "+" => 1,
        "-" => -1,
        value => integer(value)?,
    };
    let suffix = suffix.trim_ascii_start();
    if suffix.is_empty() {
        return Some((step, 0));
    }
    let digits = suffix.strip_prefix(['+', '-'])?.trim_ascii_start();
    if !digits.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let magnitude = integer(digits)?;
    let offset = if suffix.starts_with('-') {
        -magnitude
    } else {
        magnitude
    };
    Some((step, offset))
}

struct Position {
    index: i32,
    total: i32,
}

#[derive(Default)]
pub(in crate::css) struct Positions {
    path: Vec<Position>,
}

impl Positions {
    pub(in crate::css) fn advance(&mut self, doc: &Document, parent: NodeId, depth: usize) {
        // INVARIANT: Preorder visits every element, including hidden ones.
        // Descending starts a fresh sibling group. Returning to a depth
        // retains its count and discards all completed descendant groups.
        self.path.truncate(depth);
        if self.path.len() < depth {
            let total = doc
                .get(parent)
                .unwrap()
                .children
                .iter()
                .filter(|&&id| matches!(doc.get(id).unwrap().kind, NodeKind::Element { .. }))
                .count();
            self.path.push(Position {
                index: 1,
                total: total as i32,
            });
        } else {
            self.path.last_mut().unwrap().index += 1;
        }
    }
}
