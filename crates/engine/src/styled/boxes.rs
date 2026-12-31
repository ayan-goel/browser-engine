use super::*;

pub(super) fn px(value: Length, basis: f64) -> Option<f64> {
    value.pixels(Some(basis))
}

mod block;
mod decoration;
mod leading;
mod share;
use block::Edge;
pub(super) use block::{Block, Margins};
pub(super) use decoration::{background, confine, decorate, fill, paint_edges};
pub(super) use leading::{Ahead, Leading};

pub(super) struct BoxStart {
    pub first: usize,
    pub top: f64,
    pub bottom: f64,
    pub left: f64,
    pub y: f64,
    pub width: f64,
    // The last margin inside meets this box's own bottom margin.
    joins_end: bool,
    pub grow_for_content: bool,
    // Where a legend interrupts the top border, from left to right.
    pub gap: Option<[f32; 2]>,
}

impl BoxStart {
    pub fn open(
        parent: &mut Block,
        style: &Computed,
        scene: &Scene,
        (declared_width, height): (Option<f64>, Option<f64>),
        ahead: Ahead,
    ) -> (Self, Block) {
        let width = parent.width;
        let (m, p) = style.block_edges(width);
        let b = style.border_width;
        // Leave the parent's cursor at the previous border edge until
        // close. An empty ordinary block can extend this same margin.
        parent.pending.include(m.top.unwrap_or_default());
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
        let open = match ahead {
            Ahead::Separate => None,
            Ahead::Joins(margins) => Some(margins),
        };
        let inside = open.filter(|_| top <= 0.);
        let y = parent.border_top(inside.unwrap_or_default());
        let floor = style.height_range(width, parent.height).min;
        let ends = open.is_some() && bottom <= 0.;
        let through = ends && floor <= 0. && height.is_none_or(|h| h <= 0.);
        let child = Block {
            x: x + left,
            y: y + top,
            width: inner,
            height,
            pending: Margins::default(),
            edge: match inside {
                Some(_) => Edge::Leading { through },
                None => Edge::Passed,
            },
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
                joins_end: ends && height.is_none(),
                grow_for_content: false,
                gap: None,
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
            if self.gap.is_some() {
                self.part(scene, rect, style.border_width.top);
            }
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
        if child.edge == (Edge::Leading { through: true }) && !marked {
            parent.pending.join(child.pending);
            parent.pending.include(margin);
            return None;
        }
        let mut next = Margins::default();
        // An auto height ends at the last child's border edge when nothing
        // separates its margin from this box's own. Otherwise the inner
        // margin counts, and only the own one belongs to the next sibling.
        // A limit that changes the height separates them too.
        if self.joins_end
            && !child.is_leading()
            && self.used_height(child.y - self.top, parent, style) == child.y - self.top
        {
            next = child.pending;
        } else {
            child.gap();
        }
        if marked {
            child.y = child.y.max(self.top + style.line_height);
        }
        let natural = child.y - self.top;
        let height = match child.height {
            Some(height) if self.grow_for_content => {
                self.used_height(height.max(natural), parent, style)
            }
            Some(height) => height,
            None => self.used_height(natural, parent, style),
        };
        let bottom = self.top + height.max(0.) + self.bottom;
        parent.y = bottom;
        next.include(margin);
        parent.pending = next;
        parent.edge = Edge::Passed;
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
