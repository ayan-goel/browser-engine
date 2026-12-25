//! One outer shadow, stored relative to the border box that casts it.
use super::{Curve, Rect};

// Sixteenths of a CSS pixel keep a shadow inside the size of a text item.
// The range is far past any page, and a larger value saturates.
const UNIT: f64 = 16.;

/// Offsets, spread and blur after font sizes resolve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    offset: [i16; 2],
    spread: i16,
    blur: u16,
    pub color: u32,
}

/// Shadow geometry in the coordinates of the supplied border box.
pub(crate) struct Silhouette {
    pub rect: Rect,
    pub axes: [f64; 2],
    /// Width of each of the three box filters, zero for a hard edge.
    pub blur: f64,
}

impl Silhouette {
    /// The filters together reach this far past the hard edge.
    pub fn reach(&self) -> f64 {
        1.5 * self.blur
    }
}

impl Shadow {
    /// Blur past this many pixels is indistinguishable at any card size and
    /// only adds work, so clamp it before layout stores the value.
    pub const MAX_BLUR: f64 = 128.;

    pub(crate) fn new([x, y, blur, spread]: [f64; 4], color: u32) -> Self {
        let fixed = |v: f64| (v * UNIT).round() as i16;
        Self {
            offset: [fixed(x), fixed(y)],
            spread: fixed(spread),
            blur: (blur.clamp(0., Self::MAX_BLUR) * UNIT).round() as u16,
            color,
        }
    }

    /// Follow a transform of the casting box. Blur and spread have one value
    /// for both axes, so an uneven scale uses the vertical factor, as the
    /// font size of transformed text does.
    pub(crate) fn scaled(self, sx: f64, sy: f64) -> Self {
        let px = |v: f64| v / UNIT;
        Self::new(
            [
                px(self.offset[0].into()) * sx,
                px(self.offset[1].into()) * sy,
                px(self.blur.into()) * sy,
                px(self.spread.into()) * sy,
            ],
            self.color,
        )
    }

    /// Place the shadow of a border box already projected at this scale.
    pub(crate) fn cast(self, curve: Curve, bounds: Rect, scale: f64) -> Silhouette {
        let px = |v: f64| v / UNIT * scale;
        let spread = px(self.spread.into());
        let rect = Rect {
            x: bounds.x + px(self.offset[0].into()) - spread,
            y: bounds.y + px(self.offset[1].into()) - spread,
            width: (bounds.width + 2. * spread).max(0.),
            height: (bounds.height + 2. * spread).max(0.),
        };
        // CSS Backgrounds keeps sharp corners sharp and grows a small
        // radius by less than the spread, so the outline stays continuous.
        let grown = |radius: f64| {
            if radius <= 0. {
                return 0.;
            }
            let ratio = if spread > 0. { radius / spread } else { 1. };
            let share = if ratio < 1. {
                1. + (ratio - 1.).powi(3)
            } else {
                1.
            };
            (radius + spread * share).max(0.)
        };
        let [rx, ry] = curve.axes(bounds).map(grown);
        Silhouette {
            axes: [rx.min(rect.width / 2.), ry.min(rect.height / 2.)],
            rect,
            blur: px(self.blur.into()),
        }
    }
}
