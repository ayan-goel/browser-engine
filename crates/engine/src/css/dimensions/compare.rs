//! Reduce fixed alternatives once at cascade. Keep one responsive term
//! for layout, so resizing never walks an argument list.
use super::*;
use crate::css::{
    calc::MAX_TERMS,
    token::{Token::*, tokenize, trim},
    variables,
};
use std::cell::RefCell;

thread_local! {
    /// Comparisons that box edges read during the current style pass. Every
    /// slot of the cascade then holds a number instead of a whole list.
    static KEPT: RefCell<Vec<Comparison>> = const { RefCell::new(Vec::new()) };
}

const MAX_KEPT: usize = 1 << 16;

#[derive(Clone, Copy)]
pub(in crate::css) struct Kept(u32);

impl Kept {
    pub fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        let (name, args) = match tokens {
            [Function(name, args)] if args.len() <= crate::css::calc::MAX_BYTES => {
                (name, tokenize(args))
            }
            [Expanded(name, args)] => (name, variables::tokens(args)?),
            _ => return None,
        };
        let value = Comparison::parse(name, &args)?;
        KEPT.with_borrow_mut(|kept| {
            (kept.len() < MAX_KEPT).then(|| {
                kept.push(value);
                Self(kept.len() as u32 - 1)
            })
        })
    }

    pub fn resolve(self, em: f64, rem: f64) -> Length {
        KEPT.with_borrow(|kept| {
            kept.get(self.0 as usize)
                .map_or(Length::Px(0.), |value| value.resolve(em, rem))
        })
    }
}

/// Drop what a finished pass kept.
pub(in crate::css) fn release() {
    KEPT.take();
}

pub(in crate::css) enum Comparison {
    Extreme {
        minimum: bool,
        fixed: Vec<Sum>,
        relative: Option<Sum>,
    },
    Clamp {
        low: Sum,
        preferred: Sum,
        high: Sum,
        relative: bool,
    },
}

struct Argument {
    sum: Sum,
    relative: bool,
    percentage: bool,
}

impl Argument {
    fn parse(tokens: &[Token<'_>], remaining: &mut usize) -> Option<Self> {
        // A calc wrapper can group a whole argument. Unwrap at most
        // once and charge every literal to the same comparison limit.
        let raw;
        let terms = match trim(tokens) {
            [Function(name, args)] if name.eq_ignore_ascii_case("calc") => {
                raw = tokenize(args);
                trim(&raw)
            }
            [Expanded(name, args)] if name.eq_ignore_ascii_case("calc") => {
                raw = variables::tokens(args)?;
                trim(&raw)
            }
            values => values,
        };
        let count = terms.iter().filter(|t| matches!(t, Number(..))).count();
        *remaining = remaining.checked_sub(count)?;
        Some(Self {
            sum: Sum::from_tokens(terms)?,
            relative: terms.iter().any(|t| matches!(t, Number(_, "%"))),
            percentage: matches!(terms, [Number(_, "%")]),
        })
    }
}

impl Comparison {
    pub(super) fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let mut remaining = MAX_TERMS;
        let mut args = tokens
            .split(|t| *t == Delim(','))
            .map(|part| Argument::parse(part, &mut remaining));
        if name.eq_ignore_ascii_case("clamp") {
            let low = args.next()??;
            let mid = args.next()??;
            let high = args.next()??;
            if low.relative
                || high.relative
                || mid.relative && !mid.percentage
                || args.next().is_some()
            {
                return None;
            }
            return Some(Self::Clamp {
                low: low.sum,
                preferred: mid.sum,
                high: high.sum,
                relative: mid.relative,
            });
        }
        let minimum = name.eq_ignore_ascii_case("min");
        if !minimum && !name.eq_ignore_ascii_case("max") {
            return None;
        }
        let mut fixed = Vec::new();
        let mut relative = None;
        for arg in args {
            let arg = arg?;
            if arg.relative {
                // Two slopes can cross during reflow. Reject the entire
                // declaration if a single moving term cannot represent it.
                if relative.replace(arg.sum).is_some() {
                    return None;
                }
            } else {
                fixed.push(arg.sum);
            }
        }
        Some(Self::Extreme {
            minimum,
            fixed,
            relative,
        })
    }

    pub(super) fn resolve(&self, em: f64, rem: f64) -> Length {
        // Negative terms can win a comparison. Only the final used
        // dimension is restricted to nonnegative values.
        let pixels = |s: &Sum| s.coefficients(em, rem).0;
        match self {
            Self::Clamp {
                low,
                preferred,
                high,
                relative,
            } => {
                let min = pixels(low);
                let max = pixels(high);
                if *relative {
                    let percent = preferred.coefficients(em, rem).1;
                    Length::Clamp { min, percent, max }
                } else {
                    Length::Px(pixels(preferred).min(max).max(min).max(0.))
                }
            }
            Self::Extreme {
                minimum,
                fixed,
                relative,
            } => {
                let bound =
                    fixed
                        .iter()
                        .map(pixels)
                        .reduce(if *minimum { f64::min } else { f64::max });
                let Some(term) = relative else {
                    return Length::Px(bound.expect("nonempty comparison").max(0.));
                };
                let (px, percent) = term.coefficients(em, rem);
                match bound {
                    None => Length::Calc {
                        px,
                        percent,
                        nonnegative: true,
                    },
                    Some(limit) if *minimum => Length::Min { px, percent, limit },
                    Some(limit) => Length::Max { px, percent, limit },
                }
            }
        }
    }
}
