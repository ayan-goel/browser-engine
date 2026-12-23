use super::{
    Channel,
    Kind::{Length, Numeric, Percent},
    Value::{Constant, Em, Rem, Sign},
    sign,
};
use crate::css::{
    calc::MAX_TERMS,
    token::{
        Token::{self, *},
        escaped, tokenize, trim,
    },
};

pub(super) fn component(token: Token<'_>) -> Option<Channel> {
    match token {
        Expanded("", _) => None,
        Number(_, "" | "%") | Function(..) | Expanded(..) => Parser {
            remaining: MAX_TERMS,
        }
        .atom(token, 0),
        _ => None,
    }
}

struct Parser {
    remaining: usize,
}

impl Parser {
    fn sum(&mut self, token: Token<'_>, depth: usize) -> Option<Channel> {
        // Bound repeated tokenization and parser stack use independently
        // of the leaf count. Only the outer function is at depth zero.
        if depth > 32 {
            return None;
        }
        let tokens = match token {
            Function(_, args) | Group(args) => tokenize(args),
            Expanded(_, args) => crate::css::variables::tokens(args)?,
            _ => return None,
        };
        let mut rest = trim(&tokens);
        let mut left = self.product(&mut rest, depth)?;
        while !rest.is_empty() {
            // Comments alone cannot supply whitespace around a binary sign.
            let [Space, ..] = rest else { return None };
            let [Delim(op @ ('+' | '-')), Space, tail @ ..] = trim(rest) else {
                return None;
            };
            rest = trim(tail);
            left = left.combine(*op, self.product(&mut rest, depth)?)?;
        }
        Some(left)
    }

    fn product(&mut self, rest: &mut &[Token<'_>], depth: usize) -> Option<Channel> {
        let (first, tail) = rest.split_first()?;
        let mut left = self.atom(*first, depth + 1)?;
        *rest = tail;
        while let [Delim(op @ ('*' | '/')), next @ ..] = trim(rest) {
            let (right, tail) = trim(next).split_first()?;
            left = left.combine(*op, self.atom(*right, depth + 1)?)?;
            *rest = tail;
        }
        Some(left)
    }

    fn atom(&mut self, token: Token<'_>, depth: usize) -> Option<Channel> {
        match token {
            Group(_) | Expanded("", _) => return self.sum(token, depth),
            Function(name, _) | Expanded(name, _) if escaped::matches(name, "calc") => {
                return self.sum(token, depth);
            }
            Function(name, _) | Expanded(name, _) if escaped::matches(name, "sign") => {
                let value = match self.sum(token, depth)?.value {
                    Constant(n) => Constant(sign(n)),
                    v => Sign(Box::new(v)),
                };
                return Some(Channel {
                    kind: Numeric,
                    value,
                });
            }
            _ => {}
        }
        // All branches of a component draw on one budget, including constants.
        self.remaining = self.remaining.checked_sub(1)?;
        let (kind, value) = match token {
            Number(n, unit) => {
                // CSS Values 4 §10.9.1 gives a written -0 the same sign as +0.
                let n = if n == 0. { 0. } else { n };
                match unit {
                    "" => (Numeric, Constant(n)),
                    "%" => (Percent, Constant(n)),
                    u if u.eq_ignore_ascii_case("px") => (Length, Constant(n)),
                    u if u.eq_ignore_ascii_case("em") => (Length, Em(n)),
                    u if u.eq_ignore_ascii_case("rem") => (Length, Rem(n)),
                    _ => return None,
                }
            }
            Name(s) | EscapedName(s) => (Numeric, Constant(keyword(s)?)),
            _ => return None,
        };
        Some(Channel { kind, value })
    }
}

fn keyword(name: &str) -> Option<f64> {
    use std::f64::consts::{E, PI};
    [
        ("e", E),
        ("pi", PI),
        ("infinity", f64::INFINITY),
        ("-infinity", f64::NEG_INFINITY),
        ("nan", f64::NAN),
    ]
    .into_iter()
    .find_map(|(key, value)| escaped::matches(name, key).then_some(value))
}
