//! The fourth two-bit axis tag retains a pixel addend. Only a style
//! using a mixed dimension needs storage for the other coefficients.
use super::*;

impl Unit {
    pub(super) fn axes(width: Self, height: Self) -> u8 {
        width as u8 | ((height as u8) << 4)
    }

    pub(super) fn pack(value: Length) -> (Self, f64, f64) {
        match value {
            Length::Auto => (Self::Auto, 0., 0.),
            Length::Px(px) => (Self::Px, px, 0.),
            Length::Percent(n) => (Self::Percent, n, 0.),
            // NonnegativeCalc needs three bits. Both dimensions always
            // clamp, so the shorter Calc tag carries that restriction here.
            Length::Calc {
                px,
                percent,
                nonnegative: true,
            } => (Self::Calc, px, percent),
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
            _ => Length::Calc {
                px: value,
                percent: self
                    .effects()
                    .and_then(|e| e.axes.as_ref())
                    .expect("a mixed axis owns its percentage pair")[index],
                nonnegative: true,
            },
        }
    }

    pub fn width(&self) -> Length {
        self.axis(0, self.geometry().lengths.width)
    }

    pub fn height(&self) -> Length {
        self.axis(1, self.geometry().lengths.height)
    }
}
