//! Position decoded pixels only after the formatter has settled the box.
use super::*;
use crate::css::Fit;

impl Shown {
    pub(in crate::styled) fn paint(self, style: &Computed, bounds: Rect) -> Paint {
        let picture = match self {
            Self::Blank(node) => return Paint::Blank { node },
            Self::Picture(picture) => picture,
        };
        let index = picture.index;
        let Some(object) = style.object() else {
            return Paint::Image { index };
        };
        let (width, height) = picture.fitted(object.fit, bounds);
        let [x, y] = object.position;
        // Cover leaves negative space. The same percentage rule moves
        // excess pixels out of view along the requested axis.
        let destination = Rect {
            x: x.resolve(bounds.width - width),
            y: y.resolve(bounds.height - height),
            width,
            height,
        };
        // The image store admits only 100,000 entries. An invalid
        // caller-supplied index must still fail lookup, never wrap to zero.
        Paint::FittedImage {
            index: u32::try_from(index).unwrap_or(u32::MAX),
            destination: destination.into(),
        }
    }
}

impl Picture {
    fn fitted(self, fit: Fit, bounds: Rect) -> (f64, f64) {
        let (w, h) = (f64::from(self.width), f64::from(self.height));
        let (sx, sy) = (bounds.width / w, bounds.height / h);
        let scale = match fit {
            Fit::Fill => return (bounds.width, bounds.height),
            Fit::None => return (w, h),
            Fit::Contain => sx.min(sy),
            Fit::Cover => sx.max(sy),
            Fit::ScaleDown => sx.min(sy).min(1.),
        };
        (w * scale, h * scale)
    }
}
