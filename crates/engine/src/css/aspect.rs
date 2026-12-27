//! Preferred width divided by height, independent of any decoded bitmap.
use super::{
    declaration::Choice,
    token::{
        Token::{self, *},
        escaped,
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Aspect {
    /// No winning declaration. An HTML image may have an attribute hint.
    #[default]
    Hint,
    Auto,
    Ratio(f64),
    Fallback(f64),
}

fn keyword(token: Token<'_>, name: &str) -> bool {
    matches!(token, Name(word) | EscapedName(word) if escaped::matches(word, name))
}

impl Aspect {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        if let [word] = tokens {
            for (name, value) in [
                ("inherit", Choice::Inherit),
                ("unset", Choice::Initial),
                ("initial", Choice::Initial),
                ("revert", Choice::Value(Self::Hint)),
                ("revert-layer", Choice::Value(Self::Hint)),
                ("auto", Choice::Value(Self::Auto)),
            ] {
                if keyword(*word, name) {
                    return Some(value);
                }
            }
        }
        let (fallback, rest) = match tokens {
            [word, Space, rest @ ..] | [rest @ .., Space, word] if keyword(*word, "auto") => {
                (true, rest)
            }
            _ => (false, tokens),
        };
        let mut parts = rest.iter().copied().filter(|t| *t != Space);
        let Number(top, "") = parts.next()? else {
            return None;
        };
        let bottom = match parts.next() {
            None => 1.,
            Some(Delim('/')) => {
                let Number(n, "") = parts.next()? else {
                    return None;
                };
                n
            }
            _ => return None,
        };
        if parts.next().is_some() || top < 0. || bottom < 0. {
            return None;
        }
        // CSS sizing treats degenerate ratios as auto. Never propagate an
        // infinite or underflowed quotient into the layout arithmetic.
        let ratio = top / bottom;
        Some(Choice::Value(if !ratio.is_finite() || ratio <= 0. {
            Self::Auto
        } else if fallback {
            Self::Fallback(ratio)
        } else {
            Self::Ratio(ratio)
        }))
    }
}
