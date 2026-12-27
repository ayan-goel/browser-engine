//! The presence of a percentage matters for indefinite heights even if
//! its terms add up to zero. Preserve it separately from the flat sum.
use super::compare::Comparison;
use super::*;
use crate::css::{calc::MAX_BYTES, token::tokenize, variables};
use std::rc::Rc;

// A full sum in each axis would exceed the per-element cascade budget.
// Share immutable sums across matching elements until their fonts resolve.
#[derive(Clone)]
pub(in crate::css) enum Axis {
    Auto,
    Length(Measure),
    FixedSum(Rc<Sum>),
    RelativeSum(Rc<Sum>),
    Compared(Rc<Comparison>),
}

impl Axis {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        match tokens {
            [Name(s)] if s.eq_ignore_ascii_case("auto") => Some(Self::Auto),
            _ => Self::numeric(tokens),
        }
    }

    // Limits handle their distinct auto and none keywords before sharing
    // the same numeric grammar as declared dimensions.
    pub(in crate::css) fn numeric(tokens: &[Token<'_>]) -> Option<Self> {
        match tokens {
            [Function(name, args)] if Self::supports(name) => {
                // Bound the secondary buffer before tokenizing, as for edges.
                if args.len() > MAX_BYTES {
                    return None;
                }
                Self::function(name, &tokenize(args))
            }
            [Token::Expanded(name, args)] if Self::supports(name) => {
                Self::function(name, &variables::tokens(args)?)
            }
            _ => Measure::nonnegative(tokens).map(Self::Length),
        }
    }

    fn supports(name: &str) -> bool {
        ["calc", "min", "max", "clamp"]
            .iter()
            .any(|n| name.eq_ignore_ascii_case(n))
    }

    fn function(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        if !name.eq_ignore_ascii_case("calc") {
            return Some(Self::Compared(Rc::new(Comparison::parse(name, tokens)?)));
        }
        let sum = Rc::new(Sum::from_tokens(tokens)?);
        Some(
            if tokens.iter().any(|t| matches!(t, Token::Number(_, "%"))) {
                Self::RelativeSum(sum)
            } else {
                Self::FixedSum(sum)
            },
        )
    }

    pub(in crate::css) fn resolve(self, em: f64, rem: f64) -> Length {
        match self {
            Self::Auto => Length::Auto,
            Self::Length(m) => length(m, em, rem),
            Self::Compared(value) => value.resolve(em, rem),
            Self::FixedSum(sum) => sum.resolve(em, rem, true),
            Self::RelativeSum(sum) => {
                // A zero sum still needs a basis. Preserve the signed pixel
                // term until the final containing size is available.
                let (px, percent) = sum.coefficients(em, rem);
                Length::Calc {
                    px,
                    percent,
                    nonnegative: true,
                }
            }
        }
    }
}
