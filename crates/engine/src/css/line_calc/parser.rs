use super::{Calculation, Expression, Sum};
use crate::css::{
    calc::{MAX_BYTES, MAX_TERMS},
    token::{
        Token::{self, Delim, Function, Group, Number, Space},
        tokenize, trim,
    },
};

// Groups and functions share one depth limit. Together with the leaf
// budget this bounds parser recursion and subsequent expression visits.
const MAX_DEPTH: usize = 32;

pub(super) fn parse(args: &str) -> Option<Calculation> {
    if args.len() > MAX_BYTES {
        return None;
    }
    let mut parser = Parser {
        remaining: MAX_TERMS,
        needs_width: false,
    };
    let expression = parser.sum(args, 0)?;
    Some(Calculation {
        expression: expression.into(),
        needs_width: parser.needs_width,
    })
}

struct Parser {
    remaining: usize,
    needs_width: bool,
}

impl Parser {
    fn sum(&mut self, args: &str, depth: usize) -> Option<Expression> {
        if depth > MAX_DEPTH {
            return None;
        }
        let tokens = tokenize(args);
        let mut rest = trim(&tokens);
        let mut left = self.product(&mut rest, depth)?;
        while !rest.is_empty() {
            // A comment alone does not count as whitespace on either side.
            let [Space, ..] = rest else { return None };
            let [Delim(op @ ('+' | '-')), Space, tail @ ..] = trim(rest) else {
                return None;
            };
            rest = trim(tail);
            left = left.combine(*op, self.product(&mut rest, depth)?)?;
        }
        Some(left)
    }

    fn product(&mut self, rest: &mut &[Token<'_>], depth: usize) -> Option<Expression> {
        let mut left = self.atom(rest, depth)?;
        while let [Delim('*'), tail @ ..] = trim(rest) {
            *rest = trim(tail);
            left = left.combine('*', self.atom(rest, depth)?)?;
        }
        Some(left)
    }

    fn atom(&mut self, rest: &mut &[Token<'_>], depth: usize) -> Option<Expression> {
        let (token, tail) = rest.split_first()?;
        *rest = tail;
        match *token {
            Group(args) => self.sum(args, depth + 1),
            Function(name, args) if name.eq_ignore_ascii_case("sign") => {
                Some(Expression::Sign(Box::new(self.sum(args, depth + 1)?)))
            }
            Number(n, unit) => {
                self.remaining = self.remaining.checked_sub(1)?;
                if unit.is_empty() {
                    return Some(Expression::Number(n));
                }
                let mut sum = Sum::default();
                if unit.eq_ignore_ascii_case("cqw") {
                    self.needs_width = true;
                    return Some(Expression::Length(sum, n));
                }
                sum.add(*token, 1.)?;
                Some(Expression::Length(sum, 0.))
            }
            _ => None,
        }
    }
}
