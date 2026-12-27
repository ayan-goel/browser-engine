//! Owned CSS values keep their percentage basis unresolved across reflow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Auto,
    Px(f64),
    /// Percentages are in CSS units. A value of 100 fills the containing block.
    Percent(f64),
    Min {
        px: f64,
        percent: f64,
        limit: f64,
    },
    Max {
        px: f64,
        percent: f64,
        limit: f64,
    },
    Clamp {
        min: f64,
        percent: f64,
        max: f64,
    },
    /// Mixed lengths retain the range restriction until their basis is known.
    Calc {
        px: f64,
        percent: f64,
        nonnegative: bool,
    },
}

impl Length {
    pub(crate) fn needs_basis(self) -> bool {
        !matches!(self, Self::Px(_) | Self::Auto)
    }

    pub(crate) fn pixels(self, basis: Option<f64>) -> Option<f64> {
        match self {
            Self::Px(n) => Some(n),
            Self::Percent(n) => Some(basis? * (n / 100.)),
            Self::Calc {
                px,
                percent,
                nonnegative,
            } => {
                // A negative offset may become positive on resize. Clamp only
                // the used padding or size, preserving signed margins at every width.
                let value = (px + basis? * (percent / 100.)).clamp(f64::MIN, f64::MAX);
                Some(if nonnegative { value.max(0.) } else { value })
            }
            Self::Min { px, percent, limit } => Some(
                (px + super::calc::percentage(percent, basis?))
                    .min(limit)
                    .max(0.),
            ),
            Self::Max { px, percent, limit } => Some(
                (px + super::calc::percentage(percent, basis?))
                    .max(limit)
                    .clamp(0., f64::MAX),
            ),
            Self::Clamp { min, percent, max } => {
                // CSS lets the lower bound win when the inputs cross.
                Some(
                    super::calc::percentage(percent, basis?)
                        .min(max)
                        .max(min)
                        .max(0.),
                )
            }
            Self::Auto => None,
        }
    }
}
