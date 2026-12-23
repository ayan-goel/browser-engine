mod parser;

use crate::css::token::Token;
use Kind::{Length, Numeric, Percent};
use Value::{Binary, Constant, Em, Rem, Sign};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Numeric,
    Percent,
    Length,
}

enum Value {
    Constant(f64),
    Em(f64),
    Rem(f64),
    Sign(Box<Self>),
    Binary(char, Box<(Self, Self)>),
}

impl Value {
    fn evaluate(&self, em: f64, rem: f64) -> f64 {
        let eval = |v: &Self| v.evaluate(em, rem);
        match self {
            Constant(n) => *n,
            Em(n) => n * em,
            Rem(n) => n * rem,
            Sign(v) => sign(eval(v)),
            Binary(op, pair) => arithmetic(eval(&pair.0), *op, eval(&pair.1)),
        }
    }
}

fn sign(n: f64) -> f64 {
    // Preserve both signs of a computed zero for subsequent division.
    if n == 0. { n } else { n.signum() }
}

fn arithmetic(a: f64, op: char, b: f64) -> f64 {
    // IEEE division, including by zero, stays inside the expression.
    // Clamping intermediate results would change later operations.
    match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a / b,
        _ => unreachable!("parser only combines arithmetic operators"),
    }
}

pub(in crate::css) struct Channel {
    kind: Kind,
    value: Value,
}

impl Channel {
    pub(super) fn number(n: f64) -> Self {
        Self {
            kind: Numeric,
            value: Constant(n),
        }
    }

    pub(super) fn parse(token: Token<'_>) -> Option<Self> {
        let channel = parser::component(token)?;
        (channel.kind != Length).then_some(channel)
    }

    pub(super) fn percentage(&self) -> bool {
        self.kind == Percent
    }

    pub(super) fn needs_font(&self) -> bool {
        !matches!(self.value, Constant(_))
    }

    pub(super) fn byte(&self, em: f64, rem: f64, alpha: bool) -> u8 {
        let n = self.value.evaluate(em, rem);
        // A NaN resolves to zero only at the component boundary. Scale
        // after clamping and multiply first to preserve half-byte ties.
        let byte = if n.is_nan() {
            0.
        } else if self.percentage() {
            n.clamp(0., 100.) * 255. / 100.
        } else if alpha {
            n.clamp(0., 1.) * 255.
        } else {
            n.clamp(0., 255.)
        };
        byte.round() as u8
    }

    fn combine(self, op: char, right: Self) -> Option<Self> {
        // No percentage basis converts a sum to a number in RGB. Reject
        // unsupported products and divisors even when an operand is zero.
        let kind = match (self.kind, op, right.kind) {
            (a, '+' | '-', b) if a == b => a,
            (a, '*' | '/', Numeric) => a,
            (Numeric, '*', b) => b,
            _ => return None,
        };
        let value = match (self.value, right.value) {
            (Constant(a), Constant(b)) => Constant(arithmetic(a, op, b)),
            pair => Binary(op, Box::new(pair)),
        };
        Some(Self { kind, value })
    }
}
