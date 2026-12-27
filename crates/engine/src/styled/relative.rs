//! Move only the completed subtree. The parent cursor, surrounding
//! margins and later siblings must see its original position.
use super::*;
use crate::layout::Placement;
use std::collections::BTreeMap;

pub(super) struct Scope {
    id: NodeId,
    first: usize,
    first_origin: usize,
    outer: BTreeMap<String, f64>,
    offset: [f64; 2],
    lift: bool,
}

fn offset(near: Length, far: Length, basis: Option<f64>) -> f64 {
    // Left and top win in horizontal LTR flow. Bound the displacement
    // before adding it through potentially hundreds of ancestors.
    const LIMIT: f64 = 16_777_216.;
    near.pixels(basis)
        .or_else(|| far.pixels(basis).map(|p| -p))
        .unwrap_or_default()
        .clamp(-LIMIT, LIMIT)
}

impl Scope {
    pub fn open(input: &Input<'_>, id: NodeId, flow: &mut Flow<'_>) -> Self {
        let scene = &mut flow.scene;
        let edges = input.styles[&id].insets();
        let x = offset(edges.left, edges.right, Some(flow.block.width));
        let y = offset(edges.top, edges.bottom, flow.block.height);
        let first_origin = match &scene.placement {
            Placement::Pending(points) => points.len(),
            _ => 0,
        };
        Self {
            id,
            first: scene.items.len(),
            first_origin,
            outer: std::mem::take(&mut scene.anchors),
            offset: [x, y],
            lift: sticky::can_lift(input, id),
        }
    }

    pub fn finish(self, flow: &mut Flow<'_>, layers: &mut sticky::Collector) {
        let [x, y] = self.offset;
        let scene = &mut flow.scene;
        for (key, top) in std::mem::replace(&mut scene.anchors, self.outer) {
            scene.anchors.entry(key).or_insert(top + y);
        }
        if let Placement::Pending(points) = &mut scene.placement {
            // Auto-inset descendants are laid out later. Move only static
            // origins captured while this particular box was open.
            for origin in &mut points[self.first_origin..] {
                origin.x += x;
                origin.y += y;
            }
        }
        scene.height = scene.height.max(flow.block.y + y);
        for item in &mut scene.items[self.first..] {
            item.bounds.x += x;
            item.bounds.y += y;
            if let Some(clip) = &mut item.clip {
                clip.x += x;
                clip.y += y;
            }
            if let Paint::Text { run, .. } | Paint::StretchedText { run, .. } = item.paint {
                scene.runs[run].x += x;
                scene.runs[run].y += y;
            }
            let visible = item.visible();
            if visible.width > 0. && visible.height > 0. {
                scene.height = scene.height.max(visible.y + visible.height);
            }
        }
        if self.lift && self.first < scene.items.len() {
            layers.relative(self.id, scene.items.split_off(self.first));
        }
    }
}
