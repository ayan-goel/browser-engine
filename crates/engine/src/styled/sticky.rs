//! Defer paint order, never layout. Ancestor decoration rotates the item
//! suffix on close, so lift the header out before those rotations happen.
use super::*;
use crate::layout::StickyRange;

#[derive(Default)]
pub(super) struct Collector {
    active: Option<(usize, NodeId)>,
    waiting: Vec<(usize, Layer)>,
    pub ready: Vec<Layer>,
}

pub(super) struct Layer {
    pub id: NodeId,
    items: Vec<Item>,
    y: f64,
    bottom: f64,
    travel: f64,
}

impl Collector {
    pub fn begin(&mut self, input: &Input<'_>, id: NodeId, depth: usize, owner: &Computed) {
        // A transformed subtree must stay together until its bounds,
        // clips and runs have been mapped at block close.
        if owner.block_transform().is_some() {
            return;
        }
        // Only ordinary block ancestors share this scene and page scroll.
        // An atomic scene, float or another sticky context needs its own
        // coordinate conversion. Bound this check by the DOM depth limit.
        let mut parent = input.doc.get(id).and_then(|node| node.parent);
        if depth == 0 || parent == Some(input.doc.root()) {
            return;
        }
        while let Some(ancestor) = parent.filter(|&p| p != input.doc.root()) {
            let Some(style) = input.styles.get(&ancestor) else {
                return;
            };
            if !matches!(style.display, Display::Block | Display::FlowRoot)
                || style.clips_block()
                || style.block_transform().is_some()
                || style.positioned()
                || style.sticky()
                || style.float() != Float::None
            {
                return;
            }
            parent = input.doc.get(ancestor).and_then(|node| node.parent);
        }
        self.active = Some((depth, id));
    }

    pub fn close(&mut self, depth: usize, start: &BoxStart, style: &Computed, flow: &mut Flow<'_>) {
        let bottom = flow.block.y;
        // A definite height can be smaller than overflowing descendants.
        // Only the content edge of this parent ends its children's travel.
        while self
            .waiting
            .last()
            .is_some_and(|(owner, _)| *owner == depth)
        {
            let (_, mut layer) = self.waiting.pop().unwrap();
            layer.travel = (bottom - start.bottom - layer.bottom).max(0.);
            self.ready.push(layer);
        }
        if let Some((at, id)) = self.active
            && at == depth
        {
            self.active = None;
            if start.first < flow.scene.items.len() {
                let margin = boxes::px(style.bottom_margin(), flow.block.width).unwrap_or_default();
                let layer = Layer {
                    id,
                    items: flow.scene.items.split_off(start.first),
                    y: start.y,
                    bottom: bottom + margin.max(0.),
                    travel: 0.,
                };
                self.waiting.push((depth - 1, layer));
            }
        }
    }
}

impl Layer {
    /// The block's own scope closes empty once its items are lifted out.
    pub fn fade(&mut self, opacity: f64) {
        group::wrap(&mut self.items, 0, opacity);
    }

    pub fn place(&mut self, scene: &mut Scene, top: Option<f64>, ranges: &mut Vec<StickyRange>) {
        let first = scene.items.len();
        scene.items.append(&mut self.items);
        let Some(top) = top else { return };
        // Bake the zero-scroll displacement into the actual document items.
        // The v4 hit encoder and band painter both consume these coordinates.
        let initial = (top - self.y).max(0.).min(self.travel);
        if initial > 0. {
            for item in &mut scene.items[first..] {
                item.bounds.y += initial;
                if let Some(clip) = &mut item.clip {
                    clip.y += initial;
                }
                if let Paint::Text { run, .. } | Paint::StretchedText { run, .. } = item.paint {
                    scene.runs[run].y += initial;
                }
            }
        }
        if self.travel > initial {
            ranges.push(StickyRange {
                items: first..scene.items.len(),
                start: (self.y - top).max(0.),
                travel: self.travel - initial,
            });
        }
    }
}
