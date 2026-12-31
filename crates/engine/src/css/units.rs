use super::token::Token::{self, Number};
use std::cell::Cell;

type Window = Option<(f64, Option<f64>)>;

thread_local! {
    /// The window of the style pass that is running, if it has one. Lengths
    /// about it become pixels while they are read, so nothing keeps this.
    static WINDOW: Cell<Window> = const { Cell::new(None) };
}

/// Run one style pass with this window and restore the previous one.
pub(super) fn within<T>(window: Window, pass: impl FnOnce() -> T) -> T {
    let previous = WINDOW.replace(window);
    let result = pass();
    WINDOW.set(previous);
    if previous.is_none() {
        super::dimensions::compare::release();
    }
    result
}

/// The same length in a unit that every property reads. Units of the window
/// become pixels. Units of the font use the usual proportions of its size.
pub(super) fn replace(n: f64, unit: &str) -> Option<(f64, &'static str)> {
    let unit = unit.to_ascii_lowercase();
    let relative = match unit.as_str() {
        "ch" | "ex" => 0.5,
        "cap" => 0.7,
        "ic" => 1.,
        "lh" => 1.2,
        _ => 0.,
    };
    if relative != 0. {
        return Some((n * relative, "em"));
    }
    // The small, large and dynamic windows are one here.
    let axis = match unit.len() {
        3 | 5 if matches!(unit.as_bytes()[0], b's' | b'l' | b'd') => &unit[1..],
        _ => &unit[..],
    };
    let (width, height) = WINDOW.get()?;
    let size = match axis {
        "vw" | "vi" => width,
        "vh" | "vb" => height?,
        "vmin" => width.min(height?),
        "vmax" => width.max(height?),
        _ => return None,
    };
    Some((n * size / 100., "px"))
}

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
