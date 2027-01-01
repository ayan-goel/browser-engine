//! Physical margin edges in one horizontal block formatting context.
use super::*;
use crate::css::Sides;
mod beside;
mod side;
pub(super) use beside::{Beside, Need};
use side::Side;

/// One layout unit of other engines.
const SLACK: f64 = 1. / 64.;

pub(super) struct Exclusions {
    left: Side,
    right: Side,
    last_top: Option<f64>,
    bottom: f64,
    // Per side, for boxes that clear only one.
    bottoms: [f64; 2],
    paint: Vec<Item>,
}

impl Default for Exclusions {
    fn default() -> Self {
        Self {
            left: Side::default(),
            right: Side::default(),
            last_top: None,
            bottom: f64::NEG_INFINITY,
            bottoms: [f64::NEG_INFINITY; 2],
            paint: Vec::new(),
        }
    }
}

/// Painted floats of the surroundings, set aside while a box is open that
/// takes its own floats along.
pub(super) struct Waiting(Vec<Item>);

struct Band {
    left: f64,
    right: f64,
    next: f64,
}

impl Exclusions {
    /// The lowest end of the floats on these sides.
    fn end(&self, sides: Sides) -> Option<f64> {
        [Sides::LEFT, Sides::RIGHT]
            .into_iter()
            .zip(self.bottoms)
            .filter_map(|(side, end)| sides.meets(side).then_some(end))
            .reduce(f64::max)
    }

    fn band(&self, block: &Block, y: f64) -> Band {
        let right = block.x + block.width;
        Band {
            left: self.left.edge(y).unwrap_or(block.x).max(block.x),
            right: self.right.edge(y).unwrap_or(right).min(right),
            next: self.left.next(y).min(self.right.next(y)),
        }
    }

    fn fit(&self, block: &Block, mut y: f64, width: f64) -> (f64, Band) {
        loop {
            let band = self.band(block, y);
            // An oversized item overflows only after the last obstruction.
            // Jump to an actual change even for zero line height.
            // Edges far from the origin round, so a box as wide as its floats
            // would otherwise push the last one down.
            if width <= band.right - band.left + SLACK
                || !band.next.is_finite()
                || band.next <= y
                || band.left == block.x && band.right == block.x + block.width
            {
                return (y, band);
            }
            y = band.next;
        }
    }
}

impl Flow<'_> {
    pub(super) fn place_float(
        &mut self,
        (side, clear): (Float, Sides),
        width: f64,
        height: f64,
        scene: Scene,
    ) {
        let floats = self.floats.get_or_insert_with(Default::default);
        let mut y = self.block.next_y();
        if let Some(top) = floats.last_top {
            y = y.max(top);
        }
        if let Some(end) = floats.end(clear) {
            y = y.max(end);
        }
        let (top, band) = floats.fit(&self.block, y, width);
        let bottom = top + height;
        let x = if side == Float::Left {
            band.left
        } else {
            band.right - width
        };
        floats.last_top = Some(top);
        floats.bottom = floats.bottom.max(bottom);
        let own = &mut floats.bottoms[usize::from(side == Float::Right)];
        *own = own.max(bottom);
        if bottom > top && width > 0. {
            if side == Float::Left {
                floats.left.cover(top, bottom, x + width);
            } else {
                floats.right.cover(top, bottom, x);
            }
        }
        // A later ordinary block can paint its background through this
        // margin box. Defer the float layer until those blocks close, but
        // rebase text indices now so runs remain in source order.
        let first = self.scene.items.len();
        atomic::append(&mut self.scene, scene, x, top);
        if first == 0 && floats.paint.is_empty() {
            // Pass through an isolated nested float without copying its
            // whole item vector at each enclosing level.
            floats.paint = std::mem::take(&mut self.scene.items);
        } else {
            floats.paint.extend(self.scene.items.drain(first..));
        }
        self.scene.height = self.scene.height.max(bottom);
    }

    /// Emit finished floats now, while they keep excluding later lines.
    pub(super) fn flush_floats(&mut self) {
        if let Some(floats) = &mut self.floats {
            self.scene.items.append(&mut floats.paint);
        }
    }

    /// Set aside the floats that came before a box.
    pub(super) fn hold_floats(&mut self) -> Waiting {
        let paint = self.floats.as_mut().map(|f| std::mem::take(&mut f.paint));
        Waiting(paint.unwrap_or_default())
    }

    /// Emit the floats placed since, then let the earlier ones wait again.
    pub(super) fn release_floats(&mut self, Waiting(paint): Waiting) {
        self.flush_floats();
        if let Some(floats) = &mut self.floats {
            floats.paint = paint;
        }
    }

    /// Move the next box, whose top margins these are, below the floats on
    /// some sides. It starts there or at its own margin, never at the sum.
    #[inline(never)]
    pub(super) fn clear_floats(&mut self, sides: Sides, margins: boxes::Margins) {
        let end = self.floats.as_ref().and_then(|floats| floats.end(sides));
        let natural = self.block.border_top(margins);
        if let Some(end) = end.filter(|end| *end > natural) {
            self.block.gap();
            self.block.y = end - margins.sum();
        }
    }

    /// The sides that have any float.
    pub(super) fn floating(&self) -> Sides {
        let mut sides = Sides::NONE;
        if let Some(floats) = &self.floats {
            for (side, end) in [Sides::LEFT, Sides::RIGHT].into_iter().zip(floats.bottoms) {
                if end > f64::NEG_INFINITY {
                    sides.include(side);
                }
            }
        }
        sides
    }

    pub(super) fn contain_floats(&mut self) {
        // Ordinary descendants share the same absolute edges. Only the
        // independent owner consumes the remaining margin-box height.
        if let Some(floats) = self.floats.take() {
            if self.scene.items.is_empty() {
                self.scene.items = floats.paint;
            } else {
                self.scene.items.extend(floats.paint);
            }
            self.block.gap();
            self.block.y = self.block.y.max(floats.bottom);
        }
    }

    pub(super) fn line_width(&self) -> f64 {
        let Some(floats) = &self.floats else {
            return self.block.width;
        };
        let band = floats.band(&self.block, self.block.next_y());
        (band.right - band.left).max(0.)
    }

    pub(super) fn fit_first(&mut self, width: f64) {
        if let Some(floats) = &self.floats {
            let y = self.block.next_y();
            let (top, _) = floats.fit(&self.block, y, width);
            if top > y {
                self.block.gap();
                self.block.y = top;
            }
        }
    }

    // A float pushed down by an earlier one may begin inside this
    // line. Intersect every band touched by the final line box. On a
    // conflict keep the group intact and resume at the later boundary.
    pub(super) fn line_interval(&mut self, width: f64, height: f64) -> (f64, f64) {
        let Some(floats) = &self.floats else {
            return (self.block.x, self.block.width);
        };
        let mut band = floats.band(&self.block, self.block.y);
        while band.next < self.block.y + height && band.next > self.block.y {
            let next = floats.band(&self.block, band.next);
            let left = band.left.max(next.left);
            let right = band.right.min(next.right);
            if (left > band.left || right < band.right) && right - left < width {
                (self.block.y, band) = floats.fit(&self.block, band.next, width);
            } else {
                band = Band {
                    left,
                    right,
                    next: next.next,
                };
            }
        }
        (band.left, (band.right - band.left).max(0.))
    }

    pub(super) fn line_offset(&self) -> f64 {
        self.floats.as_ref().map_or(0., |floats| {
            floats.band(&self.block, self.block.next_y()).left - self.block.x
        })
    }
}
