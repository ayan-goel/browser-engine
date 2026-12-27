use super::{
    Length,
    token::{
        Token::{self, Delim, Number, Space},
        tokenize, trim,
    },
    units::scale,
};

// Bound the secondary token buffer before scanning the body. The term limit
// separately caps arithmetic, including expressions with very short tokens.
pub(super) const MAX_BYTES: usize = 1024;
pub(super) const MAX_TERMS: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Sum {
    px: f64,
    em: f64,
    rem: f64,
    percent: f64,
}

impl Sum {
    pub fn parse(args: &str) -> Option<Self> {
        if args.len() > MAX_BYTES {
            return None;
        }
        Self::from_tokens(&tokenize(args))
    }

    // Expanded values have already paid the template byte and component
    // limits. Preserve token boundaries and apply the same arithmetic cap.
    pub(super) fn from_tokens(tokens: &[Token<'_>]) -> Option<Self> {
        let mut rest = trim(tokens);
        let mut sum = Self::default();
        let mut sign = 1.;
        for _ in 0..MAX_TERMS {
            let [term, tail @ ..] = rest else { return None };
            sum.add(*term, sign)?;
            if tail.is_empty() {
                return Some(sum);
            }
            // Comments can separate adjacent space tokens. Require real space
            // on each side so a signed number cannot become a binary operator.
            let [Space, ..] = tail else { return None };
            let [Delim(op), Space, after @ ..] = trim(tail) else {
                return None;
            };
            sign = match op {
                '+' => 1.,
                '-' => -1.,
                _ => return None,
            };
            rest = trim(after);
        }
        None
    }

    pub(super) fn add(&mut self, token: Token<'_>, sign: f64) -> Option<()> {
        let Number(n, unit) = token else { return None };
        // Unitless zero is still a number inside a calculation. Styles have
        // no x-height metric, so use the CSS Values fallback of half an em.
        let (coefficient, value) = match unit.to_ascii_lowercase().as_str() {
            "px" => (&mut self.px, n),
            "em" => (&mut self.em, n),
            "ex" => (&mut self.em, n * 0.5),
            "rem" => (&mut self.rem, n),
            "%" => (&mut self.percent, n),
            _ => return None,
        };
        *coefficient += sign * value;
        coefficient.is_finite().then_some(())
    }

    fn length_px(self, em: f64, rem: f64) -> f64 {
        // Preserve the sign through font conversion. Saturate overflow so
        // opposite contributions cannot produce NaN before inheritance.
        let px = (self.px + scale(self.em, em)).clamp(f64::MIN, f64::MAX);
        (px + scale(self.rem, rem)).clamp(f64::MIN, f64::MAX)
    }

    pub(super) fn combine(self, other: Self, factor: f64) -> Option<Self> {
        let sum = Self {
            px: self.px + factor * other.px,
            em: self.em + factor * other.em,
            rem: self.rem + factor * other.rem,
            percent: self.percent + factor * other.percent,
        };
        [sum.px, sum.em, sum.rem, sum.percent]
            .iter()
            .all(|n| n.is_finite())
            .then_some(sum)
    }

    pub(super) fn signed_pixels(self, em: f64, rem: f64) -> f64 {
        // A negative intermediate value can change the result of sign().
        (self.length_px(em, rem) + percentage(self.percent, em)).clamp(f64::MIN, f64::MAX)
    }

    pub(super) fn coefficients(self, em: f64, rem: f64) -> (f64, f64) {
        (self.length_px(em, rem), self.percent)
    }

    pub fn resolve(self, em: f64, rem: f64, nonnegative: bool) -> Length {
        let px = self.length_px(em, rem);
        if self.percent == 0. {
            Length::Px(if nonnegative { px.max(0.) } else { px })
        } else {
            Length::Calc {
                px,
                percent: self.percent,
                nonnegative,
            }
        }
    }
}

pub(super) fn percentage(value: f64, basis: f64) -> f64 {
    // Multiply first to keep exact integer thresholds exact inside sign().
    // Divide first only when the intermediate product would overflow.
    let product = value * basis;
    if product.is_finite() {
        product / 100.
    } else {
        scale(value / 100., basis)
    }
}
