//! The fourth two-bit axis tag uses the existing scalar and a separate
//! payload for each axis. Plain styles still carry no extra storage.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::css) enum Tail {
    Sum(f64),
    Min(f64, f64),
    Max(f64, f64),
    Clamp(f64, f64),
}

impl Tail {
    fn expand(self, value: f64) -> Length {
        match self {
            Self::Sum(percent) => Length::Calc {
                px: value,
                percent,
                nonnegative: true,
            },
            Self::Min(px, limit) => Length::Min {
                px,
                percent: value,
                limit,
            },
            Self::Max(px, limit) => Length::Max {
                px,
                percent: value,
                limit,
            },
            Self::Clamp(min, max) => Length::Clamp {
                min,
                percent: value,
                max,
            },
        }
    }
}

impl Unit {
    pub(super) fn axes(width: Self, height: Self) -> u8 {
        width as u8 | ((height as u8) << 4)
    }

    pub(super) fn pack(value: Length) -> (Self, f64, Tail) {
        match value {
            Length::Auto => (Self::Auto, 0., Tail::Sum(0.)),
            Length::Px(px) => (Self::Px, px, Tail::Sum(0.)),
            Length::Percent(n) => (Self::Percent, n, Tail::Sum(0.)),
            Length::Min { px, percent, limit } => (Self::Calc, percent, Tail::Min(px, limit)),
            Length::Max { px, percent, limit } => (Self::Calc, percent, Tail::Max(px, limit)),
            Length::Clamp { min, percent, max } => (Self::Calc, percent, Tail::Clamp(min, max)),
            // NonnegativeCalc needs three bits. Both dimensions always
            // clamp, so the shorter Calc tag carries that restriction here.
            Length::Calc {
                px,
                percent,
                nonnegative: true,
            } => (Self::Calc, px, Tail::Sum(percent)),
            Length::Calc { .. } => unreachable!("dimensions have a zero floor"),
        }
    }
}

impl Computed {
    fn axis(&self, index: usize, value: f64) -> Length {
        let tag = self.geometry().units.axes >> (4 * index);
        match tag & 3 {
            0 => Length::Auto,
            1 => Length::Px(value),
            2 => Length::Percent(value),
            _ => self
                .effects()
                .and_then(|e| e.axes.as_ref())
                .expect("a mixed axis owns its coefficients")[index]
                .expand(value),
        }
    }

    pub fn width(&self) -> Length {
        self.axis(0, self.geometry().lengths.width)
    }

    pub fn height(&self) -> Length {
        self.axis(1, self.geometry().lengths.height)
    }
}
