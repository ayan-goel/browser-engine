//! Margins that meet the top margin of a box about to open. Its first line
//! or edge can lie many boxes further down, but floats, markers, anchors and
//! backgrounds need the final top at once. Read the styles ahead one time.
use super::*;
use crate::{
    css::{ListStyleType, Sides},
    html::Node,
};

/// How the inside of a box relates to its own margins.
pub(in crate::styled) enum Ahead {
    /// The box starts an independent context.
    Separate,
    Joins(Margins),
}

impl Ahead {
    /// All top margins of a box, starting with its own.
    pub fn with(&self, style: &Computed, width: f64) -> Margins {
        let mut margins = Margins::default();
        let (own, padding) = style.block_edges(width);
        margins.include(own.top.unwrap_or_default());
        if let Self::Joins(inside) = self
            && padding.top + style.border_width.top <= 0.
        {
            margins.join(*inside);
        }
        margins
    }
}

pub(in crate::styled) struct Leading<'a> {
    pub input: &'a Input<'a>,
    /// Floats are open, so a box that clears them moves first.
    pub floats: Sides,
}

struct Frame<'a> {
    children: std::slice::Iter<'a, NodeId>,
    style: &'a Computed,
    width: f64,
    // None for a box that only groups inline content.
    end: Option<End>,
}

struct End {
    margin: f64,
    through: bool,
}

/// Whether a visible marker begins the item's first line.
fn marks(style: &Computed) -> bool {
    style.display.is_list_item() && style.list_style_type != ListStyleType::None
}

impl<'a> Leading<'a> {
    /// Every node is read for at most one box: descendants on this path
    /// open while the block is still leading and take its position.
    pub fn margins(mut self, id: NodeId, style: &'a Computed, width: f64) -> Margins {
        let mut found = Margins::default();
        if marks(style) && style.list_inside() {
            return found;
        }
        let Some(node) = self.input.doc.get(id) else {
            return found;
        };
        // Tree depth is limited. An explicit stack also spares the guest's.
        let mut stack = vec![Frame {
            children: node.children.iter(),
            style,
            width,
            end: None,
        }];
        while let Some(frame) = stack.last_mut() {
            let Some(&child) = frame.children.next() else {
                match stack.pop().and_then(|frame| frame.end) {
                    Some(End { through: false, .. }) => break,
                    Some(End { margin, .. }) => found.include(margin),
                    None => {}
                }
                continue;
            };
            let (style, width) = (frame.style, frame.width);
            let Some(node) = self.input.doc.get(child) else {
                continue;
            };
            match self.step((child, node), (style, width), &mut found) {
                Step::Skip => {}
                Step::Enter(frame) => stack.push(frame),
                Step::Stop => break,
            }
        }
        found
    }

    fn step(
        &mut self,
        (id, node): (NodeId, &'a Node),
        (parent, width): (&Computed, f64),
        found: &mut Margins,
    ) -> Step<'a> {
        let name = match &node.kind {
            NodeKind::Text(text) => {
                let mode = parent.white_space();
                let blank = text.bytes().all(|b| b.is_ascii_whitespace())
                    && mode.collapses()
                    && !(mode.preserves_breaks() && text.contains('\n'));
                return if blank { Step::Skip } else { Step::Stop };
            }
            NodeKind::Element { name, .. } => name,
            _ => return Step::Skip,
        };
        let Some(style) = self.input.styles.get(&id) else {
            return Step::Skip;
        };
        let display = style.display;
        if display == Display::None || style.positioned() {
            return Step::Skip;
        }
        let group = Frame {
            children: node.children.iter(),
            style,
            width,
            end: None,
        };
        if display == Display::Contents {
            return Step::Enter(group);
        }
        if style.float() != Float::None {
            self.floats.include(if style.float() == Float::Left {
                Sides::LEFT
            } else {
                Sides::RIGHT
            });
            return Step::Skip;
        }
        let whole = picture::replaced(name) || form::Face::read(self.input.doc, node).is_some();
        if display == Display::Inline {
            // An edge makes a line even around nothing.
            let (margin, padding) = style.block_edges(width);
            let border = style.border_width;
            let sides = [margin.left, margin.right].map(Option::unwrap_or_default);
            let edges = [padding.left, padding.right, border.left, border.right];
            let plain =
                !whole && name != "br" && sides == [0.; 2] && edges.iter().all(|v| *v == 0.);
            return if plain {
                Step::Enter(group)
            } else {
                Step::Stop
            };
        }
        if !display.is_block() {
            return Step::Stop;
        }
        let closed = whole || display.is_table() || display.independent() || style.clips_block();
        if self.floats.meets(style.clears()) {
            return Step::Stop;
        }
        let (margin, padding) = style.block_edges(width);
        let border = style.border_width;
        found.include(margin.top.unwrap_or_default());
        if closed || padding.top + border.top > 0. || marks(style) && style.list_inside() {
            return Step::Stop;
        }
        let block = Block::viewport(width);
        // A ratio can separate margins even when the block has no text.
        let sides = block.dimensions(style, Phase::Place);
        let (declared, height) = block.preferred(style, sides);
        let through = padding.bottom + border.bottom <= 0.
            && height.is_none_or(|h| h <= 0.)
            && style.height_range(width, None).min <= 0.
            && !marks(style);
        let sides = [margin.left, margin.right].map(Option::unwrap_or_default);
        let edges = padding.left + padding.right + border.left + border.right;
        let inner = declared.unwrap_or_else(|| (width - sides[0] - sides[1] - edges).max(0.));
        Step::Enter(Frame {
            width: inner,
            end: Some(End {
                margin: px(style.bottom_margin(), width).unwrap_or_default(),
                through,
            }),
            ..group
        })
    }
}

enum Step<'a> {
    Skip,
    Enter(Frame<'a>),
    /// A line, an edge or an independent box ends the shared margin.
    Stop,
}
