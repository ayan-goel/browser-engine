use super::token::Token::{self, Number};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Measure {
    Px(f64),
    Em(f64),
    Rem(f64),
    Percent(f64),
    /// A named font size at the 16 px default. Only `font-size` makes one.
    Keyword(f64),
}

impl Measure {
    pub fn parse(token: Token<'_>) -> Option<Self> {
        let Number(n, unit) = token else { return None };
        match unit.to_ascii_lowercase().as_str() {
            "" if n == 0. => Some(Self::Px(0.)),
            "px" => Some(Self::Px(n)),
            // Print units have a fixed size on screens, 96 px to the inch.
            "pt" => Some(Self::Px(n * 96. / 72.)),
            "pc" => Some(Self::Px(n * 16.)),
            "in" => Some(Self::Px(n * 96.)),
            "cm" => Some(Self::Px(n * 96. / 2.54)),
            "mm" => Some(Self::Px(n * 96. / 25.4)),
            "q" => Some(Self::Px(n * 96. / 101.6)),
            "em" => Some(Self::Em(n)),
            "rem" => Some(Self::Rem(n)),
            "%" => Some(Self::Percent(n)),
            _ => None,
        }
    }

    pub fn nonnegative(tokens: &[Token<'_>]) -> Option<Self> {
        match tokens {
            [token @ Number(n, _)] if *n >= 0. => Self::parse(*token),
            _ => None,
        }
    }

    pub fn pixels(self, em: f64, rem: f64) -> f64 {
        match self {
            Self::Px(n) | Self::Keyword(n) => n,
            Self::Em(n) => scale(n, em),
            Self::Rem(n) => scale(n, rem),
            Self::Percent(n) => scale(n / 100., em),
        }
    }
}

pub(super) fn scale(value: f64, base: f64) -> f64 {
    // Both inputs are finite. Nested relative sizes can still overflow the
    // product, so saturate at the representable extremes before inheritance.
    (value * base).clamp(f64::MIN, f64::MAX)
}
