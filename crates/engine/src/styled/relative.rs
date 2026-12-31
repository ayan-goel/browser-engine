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
    raised: bool,
    padding: Rect,
    border_bottom: f64,
    clipped: bool,
    floats: Option<floats::Waiting>,
}

fn offset(near: Length, far: Length, basis: Option<f64>) -> f64 {
    position::distance(near, basis)
        .or_else(|| position::distance(far, basis).map(|n| -n))
        .unwrap_or_default()
}

pub(super) fn offsets(style: &Computed, width: f64, height: Option<f64>) -> [f64; 2] {
    let edges = style.insets();
    [
        offset(edges.left, edges.right, Some(width)),
        offset(edges.top, edges.bottom, height),
    ]
}

impl Scope {
    /// An independent box contains its own floats, so none are left waiting.
    pub fn open(
        input: &Input<'_>,
        id: NodeId,
        flow: &mut Flow<'_>,
        rect: Rect,
        independent: bool,
    ) -> Self {
        let floats = (!independent).then(|| flow.hold_floats());
        let scene = &mut flow.scene;
        let style = &input.styles[&id];
        let border = style.border_width;
        let [x, y] = offsets(style, flow.block.width, flow.block.height);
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
            raised: style.stack_level() > 0,
            padding: Rect {
                x: rect.x + border.left + x,
                y: rect.y + border.top + y,
                width: (rect.width - border.left - border.right).max(0.),
                height: 0.,
            },
            border_bottom: border.bottom,
            clipped: style.clips_block(),
            floats,
        }
    }

    pub fn finish(self, flow: &mut Flow<'_>, layers: &mut sticky::Collector) {
        // Its floats move and paint with it, wherever that layer goes. Left
        // behind they would end up beneath its backgrounds.
        if let Some(outer) = self.floats {
            flow.release_floats(outer);
        }
        let [x, y] = self.offset;
        let scene = &mut flow.scene;
        for (key, top) in std::mem::replace(&mut scene.anchors, self.outer) {
            scene.anchors.entry(key).or_insert(top + y);
        }
        if let Placement::Pending(points) = &mut scene.placement {
            let padding = Rect {
                height: (flow.block.y + y - self.padding.y - self.border_bottom).max(0.),
                ..self.padding
            };
            // Positioned descendants are laid out later. Move only static
            // origins captured while this particular box was open.
            for origin in &mut points[self.first_origin..] {
                origin.translate(x, y);
                origin.enclose(padding, self.clipped);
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
            // Raised owners form one layer with their positioned children.
            // Release those jobs only after painting this background.
            let descendants = if self.raised {
                scene.placement.origins_mut().split_off(self.first_origin)
            } else {
                Vec::new()
            };
            layers.relative(self.id, scene.items.split_off(self.first), descendants);
        } else {
            let height = (flow.block.y + y - self.padding.y).max(0.);
            let bounds = Rect {
                height,
                ..self.padding
            };
            stack::mark(scene, self.first, bounds, self.id);
        }
    }
}
