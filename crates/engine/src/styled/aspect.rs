//! Transfer sizes across a preferred ratio in the author's sizing box.
use super::*;
use crate::css::{Aspect, Bounds, BoxSizing, Overflow};

// The same used-size ceiling as intrinsic graphics. Extreme ratios
// must never send an infinite dimension into placement.
const MAX: f64 = 16_777_216.;

#[derive(Clone, Copy)]
pub(super) struct Ratio {
    value: f64,
    across: f64,
    down: f64,
}

impl Ratio {
    pub fn for_box(style: &Computed, basis: f64, intrinsic: bool) -> Option<Self> {
        let value = match style.aspect() {
            Aspect::Ratio(n) => n,
            Aspect::Fallback(n) if !intrinsic => n,
            _ => return None,
        };
        let (mut across, mut down) = (0., 0.);
        // A fallback stands in for a natural ratio, so it uses the
        // content box even when the declared width includes borders.
        if matches!(style.aspect(), Aspect::Ratio(_)) && style.box_sizing() == BoxSizing::BorderBox
        {
            let (_, p) = style.block_edges(basis);
            let b = style.border_width;
            across = p.left + p.right + b.left + b.right;
            down = p.top + p.bottom + b.top + b.bottom;
        }
        Some(Self {
            value,
            across,
            down,
        })
    }

    pub fn height(self, width: f64) -> f64 {
        ((width + self.across) / self.value - self.down).clamp(0., MAX)
    }

    pub fn width(self, height: f64) -> f64 {
        ((height + self.down) * self.value - self.across).clamp(0., MAX)
    }

    pub fn size(
        self,
        sides: (Option<f64>, Option<f64>),
        wide: Bounds,
        tall: Bounds,
        natural: impl FnOnce() -> f64,
    ) -> (f64, f64) {
        match sides {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, tall.fit(self.height(w))),
            (None, Some(h)) => (wide.fit(self.width(h)), h),
            (None, None) => {
                // With neither axis fixed a height limit can transfer back
                // to the width. A conflicting width constraint still wins.
                let w = wide.fit(natural().max(0.));
                let h = self.height(w);
                let used = tall.fit(h);
                if used == h {
                    (w, h)
                } else {
                    (wide.fit(self.width(used)), used)
                }
            }
        }
    }
}

impl Block {
    pub fn preferred(
        &self,
        style: &Computed,
        sides: (Option<f64>, Option<f64>),
    ) -> (Option<f64>, Option<f64>) {
        let Some(ratio) = Ratio::for_box(style, self.width, false) else {
            return sides;
        };
        let wide = style.width_range(Some(self.width));
        let tall = style.height_range(self.width, self.height);
        let (w, h) = ratio.size(sides, wide, tall, || {
            let (m, _) = style.block_edges(self.width);
            self.width
                - style.horizontal_inset(self.width)
                - m.left.unwrap_or_default()
                - m.right.unwrap_or_default()
        });
        (Some(w), Some(h))
    }
}

/// An automatic minimum keeps ordinary visible content from being
/// truncated. Scroll containers and an explicit minimum opt out.
pub(super) fn content_floor(style: &Computed) -> bool {
    style.auto_min_height() && matches!(style.overflow(), Overflow::Visible | Overflow::Clip)
}
