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
const MAX_BYTES: usize = 1024;
const MAX_TERMS: usize = 32;

#[derive(Clone, Copy, Default)]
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
        let tokens = tokenize(args);
        let mut rest = trim(&tokens);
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

    fn add(&mut self, token: Token<'_>, sign: f64) -> Option<()> {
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

    pub fn resolve(self, em: f64, rem: f64, nonnegative: bool) -> Length {
        // Saturate finite font products and sums before inheritance, like
        // ordinary relative lengths. Only layout has the percentage basis.
        let px = (self.px + scale(self.em, em)).clamp(f64::MIN, f64::MAX);
        let px = (px + scale(self.rem, rem)).clamp(f64::MIN, f64::MAX);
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
