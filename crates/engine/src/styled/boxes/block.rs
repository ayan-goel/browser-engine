//! The open block and the margins that have not met an edge in it yet.
use super::*;

// A sum loses information when another signed margin joins an empty
// sibling chain. Keep both extremes until a box or line separates them.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(in crate::styled) struct Margins {
    positive: f64,
    negative: f64,
}

impl Margins {
    pub fn include(&mut self, value: f64) {
        self.positive = self.positive.max(value);
        self.negative = self.negative.min(value);
    }

    pub fn join(&mut self, other: Self) {
        self.include(other.positive);
        self.include(other.negative);
    }

    pub fn sum(self) -> f64 {
        self.positive + self.negative
    }
}

pub(in crate::styled) struct Block {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: Option<f64>,
    // Margins since the last edge, line or box in this block.
    pub(super) pending: Margins,
    pub(super) edge: Edge,
    pub line_height: f64,
}

/// Whether margins inside a block still meet its own top margin.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::styled) enum Edge {
    /// `y` already includes every margin ahead, so none of them moves it.
    /// A box that ends here with `through` joins its bottom margin as well.
    Leading { through: bool },
    /// A line, box, border or independent context came first.
    Passed,
}

impl Block {
    pub fn viewport(width: f64) -> Self {
        Self {
            x: 0.,
            y: 0.,
            width,
            height: None,
            pending: Margins::default(),
            edge: Edge::Passed,
            line_height: 0.,
        }
    }

    pub(in crate::styled) fn dimensions(
        &self,
        style: &Computed,
        phase: Phase,
    ) -> (Option<f64>, Option<f64>) {
        // With two auto axes there is no declaration to convert, even
        // under border-box. Placement still applies padding and borders.
        if style.auto_dimensions() {
            return (None, None);
        }
        let basis = Some(self.width);
        let declared = (
            style.width().pixels(basis),
            style.height().pixels(self.height),
        );
        let (width, height) = style.content_size(basis, declared);
        (
            width.map(|w| phase.width_range(style, self.width).fit(w)),
            height.map(|h| style.height_range(self.width, self.height).fit(h)),
        )
    }

    pub fn next_y(&self) -> f64 {
        self.border_top(Margins::default())
    }

    /// Whether a box opened now starts at this block's own top.
    pub fn is_leading(&self) -> bool {
        self.edge != Edge::Passed
    }

    /// Border edge of a box whose own margins meet these.
    pub fn border_top(&self, mut margins: Margins) -> f64 {
        margins.join(self.pending);
        match self.edge {
            Edge::Leading { .. } => self.y,
            Edge::Passed => self.y + margins.sum(),
        }
    }

    pub fn gap(&mut self) {
        self.y = self.next_y();
        self.pending = Margins::default();
        self.edge = Edge::Passed;
    }
}
