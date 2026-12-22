use super::{
    calc::{Sum, percentage},
    units::scale,
};
use std::rc::Rc;

mod parser;

#[derive(Clone)]
pub(super) struct Calculation {
    // A rule can match many elements. Share the immutable expression only
    // during the cascade, keeping the computed map free of expression trees.
    expression: Rc<Expression>,
    needs_width: bool,
}

impl Calculation {
    pub fn parse(args: &str) -> Option<Self> {
        parser::parse(args)
    }

    pub fn supported(&self, width: Option<f64>) -> bool {
        !self.needs_width || width.is_some()
    }

    pub fn resolve(&self, em: f64, rem: f64, width: Option<f64>) -> (f64, Option<f64>) {
        let value = self.expression.evaluate(em, rem, width).max(0.);
        if self.expression.number() {
            (scale(value, em), Some(value))
        } else {
            (value, None)
        }
    }
}

enum Expression {
    Number(f64),
    Length(Sum, f64),
    Sign(Box<Self>),
    Binary {
        number: bool,
        operator: char,
        operands: Box<(Self, Self)>,
    },
}

impl Expression {
    fn number(&self) -> bool {
        match self {
            Self::Number(_) | Self::Sign(_) => true,
            Self::Length(..) => false,
            Self::Binary { number, .. } => *number,
        }
    }

    fn combine(self, operator: char, right: Self) -> Option<Self> {
        use Expression::*;
        // Addition requires like types. Only a number can scale a length,
        // even when the other factor would make the numeric result zero.
        let number = match (self.number(), right.number(), operator) {
            (true, true, _) => true,
            (false, false, '+' | '-') | (true, false, '*') | (false, true, '*') => false,
            _ => return None,
        };
        // Fold linear terms while their coefficients can still be checked
        // for overflow. Delay sign() until all its bases are available.
        match (self, right) {
            (Number(a), Number(b)) => {
                let n = arithmetic(a, operator, b);
                n.is_finite().then_some(Number(n))
            }
            (Length(a, x), Length(b, y)) => {
                let factor = if operator == '+' { 1. } else { -1. };
                let cqw = x + factor * y;
                let sum = a.combine(b, factor)?;
                cqw.is_finite().then_some(Length(sum, cqw))
            }
            (Number(n), Length(sum, cqw)) | (Length(sum, cqw), Number(n)) => {
                let sum = Sum::default().combine(sum, n)?;
                let cqw = cqw * n;
                cqw.is_finite().then_some(Length(sum, cqw))
            }
            (left, right) => Some(Binary {
                number,
                operator,
                operands: Box::new((left, right)),
            }),
        }
    }

    fn evaluate(&self, em: f64, rem: f64, width: Option<f64>) -> f64 {
        let resolve = |expr: &Self| expr.evaluate(em, rem, width);
        let value = match self {
            Self::Number(n) => *n,
            Self::Length(sum, cqw) => {
                let px = sum.signed_pixels(em, rem);
                if *cqw == 0. {
                    return px;
                }
                px + percentage(*cqw, width.expect("cascade checked the query container"))
            }
            Self::Sign(expr) => {
                let n = resolve(expr);
                // f64::signum maps both signed zeros to nonzero numbers.
                if n == 0. { n } else { n.signum() }
            }
            Self::Binary {
                operator, operands, ..
            } => arithmetic(resolve(&operands.0), *operator, resolve(&operands.1)),
        };
        // Saturate each conversion and operation before its value is reused.
        // Otherwise an overflowing product followed by * 0 could leak NaN.
        value.clamp(f64::MIN, f64::MAX)
    }
}

fn arithmetic(left: f64, operator: char, right: f64) -> f64 {
    match operator {
        '+' => left + right,
        '-' => left - right,
        '*' => left * right,
        _ => unreachable!("parser supplies only supported operators"),
    }
}
