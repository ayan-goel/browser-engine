//! Room beside open floats for a box that must not overlap them, CSS 2.2
//! section 9.5: tables, block pictures, controls and independent contexts.
use super::*;
use boxes::Margins;

/// Where one such box goes. Its own content never meets the outer floats,
/// so they wait here until it has closed.
#[derive(Default)]
pub(in crate::styled) struct Beside {
    pub outer: Option<Box<Exclusions>>,
    /// Widths that floats take from each side, inside the box's margins.
    pub left: f64,
    pub right: f64,
}

/// What the caller knows about the box before it opens.
pub(in crate::styled) struct Need<'a> {
    pub margins: Margins,
    pub height: Option<f64>,
    /// Whether the border box fits into this width.
    pub fits: &'a dyn Fn(f64) -> bool,
}

impl Flow<'_> {
    /// INVARIANT: Give `outer` back to the flow after the box closes.
    // Most pages have no float here. Keep this out of the walk's own frame.
    #[inline(never)]
    pub(in crate::styled) fn beside(&mut self, style: &Computed, need: Need<'_>) -> Beside {
        self.clear_floats(style.clears(), need.margins);
        let Some(floats) = &self.floats else {
            return Beside::default();
        };
        let (margin, _) = style.block_edges(self.block.width);
        let left = self.block.x + margin.left.unwrap_or_default();
        let right = self.block.x + self.block.width - margin.right.unwrap_or_default();
        let natural = self.block.border_top(need.margins);
        let mut y = natural;
        // Each step passes the end of a float, so the walk is finite. Below
        // the last one nothing is taken and any box stays.
        let taken = loop {
            // An unknown height could reach every float further down.
            let end = need.height.map_or(f64::INFINITY, |height| y + height);
            let taken = [
                (floats.left.widest(y, end, f64::max).unwrap_or(left) - left).max(0.),
                (right - floats.right.widest(y, end, f64::min).unwrap_or(right)).max(0.),
            ];
            let next = floats.left.next(y).min(floats.right.next(y));
            if taken == [0.; 2]
                || !next.is_finite()
                || next <= y
                || (need.fits)(right - left - taken[0] - taken[1])
            {
                break taken;
            }
            y = next;
        };
        if y > natural {
            self.block.gap();
            self.block.y = y - need.margins.sum();
        }
        Beside {
            outer: self.floats.take(),
            left: taken[0],
            right: taken[1],
        }
    }

    /// A picture or control, whose size does not depend on the room.
    pub(in crate::styled) fn beside_replaced(
        &mut self,
        style: &Computed,
        width: f64,
        height: f64,
    ) -> Beside {
        let frame = style.horizontal_inset(self.block.width) + width;
        let margins = boxes::Ahead::Separate.with(style, self.block.width);
        let need = Need {
            margins,
            height: height.is_finite().then_some(height),
            fits: &|space| frame <= space,
        };
        self.beside(style, need)
    }

    #[inline(never)]
    pub(in crate::styled) fn resume_floats(&mut self, outer: Option<Box<Exclusions>>) {
        self.contain_floats();
        self.floats = outer;
    }
}

impl Beside {
    pub fn narrows(&self) -> bool {
        self.left > 0. || self.right > 0.
    }

    /// Content width of a box without a declared one.
    pub fn fill(&self, style: &Computed, container: f64) -> f64 {
        let (margin, padding) = style.block_edges(container);
        let border = style.border_width;
        let outside = margin.left.unwrap_or_default() + margin.right.unwrap_or_default();
        let inset = padding.left + padding.right + border.left + border.right;
        let rest = container - outside - inset - self.left - self.right;
        style.width_range(Some(container)).fit(rest).max(0.)
    }
}

impl BoxStart {
    /// Move an opened box past the left floats. Automatic margins share only
    /// the width that floats leave.
    #[inline(never)]
    pub fn pass(&mut self, child: &mut Block, parent: &Block, style: &Computed, room: &Beside) {
        if !room.narrows() {
            return;
        }
        let (margin, _) = style.block_edges(parent.width);
        let spare =
            |margins: f64| (parent.width - room.left - room.right - margins - self.width).max(0.);
        let offset = match (margin.left, margin.right) {
            (None, None) => spare(0.) / 2.,
            (None, Some(right)) => spare(right),
            (Some(left), _) => left,
        };
        let x = parent.x + room.left + offset;
        child.x += x - self.left;
        self.left = x;
    }
}
