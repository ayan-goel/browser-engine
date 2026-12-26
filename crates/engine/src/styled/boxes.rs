use super::*;

pub(super) fn px(value: Length, basis: f64) -> Option<f64> {
    value.pixels(Some(basis))
}

mod decoration;
mod share;
pub(super) use decoration::{background, decorate, fill, paint_edges};

// A sum loses information when another signed margin joins an empty
// sibling chain. Keep both extremes until a box or line separates them.
#[derive(Default, Clone, Copy)]
struct Margins {
    positive: f64,
    negative: f64,
}

impl Margins {
    fn include(&mut self, value: f64) {
        self.positive = self.positive.max(value);
        self.negative = self.negative.min(value);
    }
}

pub(super) struct Block {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: Option<f64>,
    // None allows this box's own margins to adjoin until its first
    // line or block. An independent context always separates them.
    pending: Option<Margins>,
    pub line_height: f64,
}

impl Block {
    pub fn viewport(width: f64) -> Self {
        Self {
            x: 0.,
            y: 0.,
            width,
            height: None,
            pending: Some(Margins::default()),
            line_height: 0.,
        }
    }

    pub(super) fn dimensions(&self, style: &Computed, phase: Phase) -> (Option<f64>, Option<f64>) {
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
        let gap = self.pending.unwrap_or_default();
        self.y + (gap.positive + gap.negative)
    }

    pub fn gap(&mut self) {
        self.y = self.next_y();
        self.pending = Some(Margins::default());
    }
}

pub(super) struct BoxStart {
    pub first: usize,
    pub top: f64,
    pub bottom: f64,
    pub left: f64,
    pub y: f64,
    pub width: f64,
}

impl BoxStart {
    pub fn open(
        parent: &mut Block,
        style: &Computed,
        scene: &Scene,
        (declared_width, height): (Option<f64>, Option<f64>),
        independent: bool,
    ) -> (Self, Block) {
        let width = parent.width;
        let (m, p) = style.block_edges(width);
        let b = style.border_width;
        // Leave the parent's cursor at the previous border edge until
        // close. An empty ordinary block can extend this same margin.
        parent
            .pending
            .get_or_insert_default()
            .include(m.top.unwrap_or_default());
        let left = p.left + b.left;
        let right = p.right + b.right;
        let top = p.top + b.top;
        let bottom = p.bottom + b.bottom;
        let available =
            width - m.left.unwrap_or_default() - m.right.unwrap_or_default() - left - right;
        // INVARIANT: A supplied width has already met its limits. Tables
        // can exceed them and intrinsic passes omit cyclic percentages.
        let inner = declared_width
            .unwrap_or_else(|| style.width_range(Some(width)).fit(available))
            .max(0.);
        let spare = (available - inner).max(0.);
        let offset = match (m.left, m.right) {
            (None, _) if style.display.is_atomic() || style.positioned() => 0.,
            (None, None) => spare / 2.,
            (None, _) => spare,
            (Some(left), _) => left,
        };
        let x = parent.x + offset;
        let y = parent.next_y();
        let floor = style.height_range(width, parent.height).min;
        let separated =
            independent || top > 0. || bottom > 0. || height.is_some_and(|h| h > 0.) || floor > 0.;
        let child = Block {
            x: x + left,
            y: y + top,
            width: inner,
            height,
            pending: separated.then(Margins::default),
            line_height: style.line_height,
        };
        (
            Self {
                first: scene.items.len(),
                top: child.y,
                bottom,
                left: x,
                y,
                width: inner + left + right,
            },
            child,
        )
    }

    pub fn border_start(&self) -> Rect {
        Rect {
            x: self.left,
            y: self.y,
            width: self.width,
            height: 0.,
        }
    }

    pub fn after_captions(&mut self, child: &mut Block, y: f64, first: usize) {
        // The table background and edges start below every top caption.
        // Keep the original inset and exclude caption paint from rotation.
        let delta = y - self.y;
        self.y = y;
        self.first = first;
        self.top += delta;
        child.y += delta;
    }

    pub fn close(
        &self,
        child: Block,
        parent: &mut Block,
        style: &Computed,
        scene: &mut Scene,
        link: Option<usize>,
    ) {
        let first = self.first;
        if let Some(rect) = self.finish(child, parent, style, scene) {
            decorate(scene, first, rect, style, style.border_width, link);
        }
    }

    // Grid rows need the natural border box before they can distribute
    // spare height and paint. All other blocks can decorate immediately.
    pub fn finish(
        &self,
        mut child: Block,
        parent: &mut Block,
        style: &Computed,
        scene: &mut Scene,
    ) -> Option<Rect> {
        let margin = px(style.bottom_margin(), parent.width).unwrap_or(0.);
        let marked = style.display.is_list_item()
            && style.list_style_type != crate::css::ListStyleType::None;
        if child.pending.is_none() && !marked {
            parent.pending.get_or_insert_default().include(margin);
            return None;
        }
        // Finish the inner margin before measuring auto height. Only
        // the box's own bottom margin belongs to the following sibling.
        child.gap();
        if marked {
            child.y = child.y.max(self.top + style.line_height);
        }
        let height = child
            .height
            .unwrap_or_else(|| self.used_height(child.y - self.top, parent, style));
        let bottom = self.top + height.max(0.) + self.bottom;
        parent.y = bottom;
        let mut next = Margins::default();
        next.include(margin);
        parent.pending = Some(next);
        // Fixed-height descendants may overflow. Keep that ink scrollable
        // without moving the following sibling away from its normal position.
        scene.height = scene.height.max(bottom).max(child.y);
        Some(Rect {
            x: self.left,
            y: self.y,
            width: self.width,
            height: bottom - self.y,
        })
    }
}
