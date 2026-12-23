//! A clipping block closes after its descendants, before its own decoration.
use super::*;
use crate::css::Overflow;
use std::collections::BTreeMap;

impl Computed {
    pub(in crate::styled) fn clips_block(&self) -> bool {
        self.overflow() != Overflow::Visible
            && matches!(self.display, Display::Block | Display::FlowRoot)
            && !self.positioned()
            && self.float() == Float::None
    }
}

pub(super) struct Port {
    depth: usize,
    scene_key: (usize, usize),
    prior_height: f64,
    prior_anchors: Option<BTreeMap<String, f64>>,
    right: f64,
    offset: ScrollOffset,
}

impl Port {
    pub fn open(
        contexts: &Contexts<'_>,
        flow: &mut Flow<'_>,
        id: NodeId,
        style: &Computed,
    ) -> Self {
        let scene = &mut flow.scene;
        let offset = if style.overflow() == Overflow::Clip {
            ScrollOffset::default()
        } else {
            contexts
                .offsets
                .and_then(|map| map.get(&id))
                .copied()
                .unwrap_or_default()
        };
        // Only descendants move. Separate their anchors after binding the
        // owner, and isolate height so a tall earlier sibling cannot scroll.
        let prior_anchors =
            (offset.y.is_finite() && offset.y > 0.).then(|| std::mem::take(&mut scene.anchors));
        Self {
            depth: contexts.suspended.len(),
            scene_key: (contexts.atoms.len(), contexts.grids.len()),
            prior_height: std::mem::replace(&mut scene.height, flow.block.y),
            prior_anchors,
            right: f64::NEG_INFINITY,
            offset,
        }
    }

    pub fn include(&mut self, atoms: usize, grids: usize, right: f64) {
        // Transparent blocks may emit nothing. Only count edges in this
        // coordinate system. Atomic and grid scenes move on placement.
        if self.scene_key == (atoms, grids) {
            self.right = self.right.max(right);
        }
    }

    pub fn closing(&self, remaining: usize) -> bool {
        self.depth == remaining + 1
    }

    pub fn close(
        self,
        start: &BoxStart,
        child: Block,
        flow: &mut Flow<'_>,
        style: &Computed,
        link: Option<usize>,
    ) {
        let scene = &mut flow.scene;
        let first = start.first;
        let content_right = child.x + child.width;
        let bottom = scene.height.max(child.next_y());
        let natural = child.next_y().max(start.top);
        let content_bottom = match child.height {
            Some(height) => start.top + height,
            // A limited auto height is the scrollport's actual extent.
            None => {
                let limits = style.height_range(flow.block.width, flow.block.height);
                natural
                    .min(start.top + limits.max)
                    .max(start.top + limits.min)
            }
        };
        let rect = start
            .finish(child, &mut flow.block, style, scene)
            .expect("clipping blocks separate margins");
        // Restore the document extent even for a zero-area clip. A
        // descendant's overflow belongs to this scrollport alone.
        scene.height = self.prior_height.max(flow.block.y);
        let border = style.border_width;
        let clip = Rect {
            x: rect.x + border.left,
            y: rect.y + border.top,
            width: (rect.width - border.left - border.right).max(0.),
            height: (rect.height - border.top - border.bottom).max(0.),
        };
        let items = &mut scene.items[first..];
        let mut right = self.right;
        if self.offset.x > 0. {
            for item in items.iter() {
                let visible = item.visible();
                if visible.width > 0. && visible.height > 0. {
                    right = right.max(visible.x + visible.width);
                }
            }
        }
        // Preserve the trailing padding at maximum scroll. The requested
        // range starts at zero even for children with negative margins.
        let x = clamp(self.offset.x, right - content_right);
        let y = clamp(self.offset.y, bottom - content_bottom);
        for item in items {
            item.bounds.x -= x;
            item.bounds.y -= y;
            if let Paint::Text { run, .. } | Paint::StretchedText { run, .. } = item.paint {
                scene.runs[run].x -= x;
                scene.runs[run].y -= y;
            }
            // An existing clip belongs to the moving child. Intersect
            // only after translating it into the stationary port.
            item.clip = Some(match item.clip {
                Some(inner) => clip.intersect(Rect {
                    x: inner.x - x,
                    y: inner.y - y,
                    ..inner
                }),
                None => clip,
            });
        }
        if let Some(prior) = self.prior_anchors {
            for (name, top) in std::mem::replace(&mut scene.anchors, prior) {
                scene.anchors.entry(name).or_insert(top - y);
            }
        }
        boxes::paint_edges(scene, first, rect, style, border, link);
    }
}

fn clamp(request: f64, limit: f64) -> f64 {
    if request.is_finite() {
        request.max(0.).min(limit.max(0.))
    } else {
        0.
    }
}
