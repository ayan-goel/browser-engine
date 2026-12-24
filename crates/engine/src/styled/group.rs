//! Opacity groups. Two inert items bracket everything one element paints,
//! so later reordering moves the group as a unit.
use super::*;

fn mark(items: &mut Vec<Item>, at: usize, paint: Paint) {
    let item = Item {
        bounds: Rect::default(),
        clip: None,
        link: None,
        paint,
    };
    items.insert(at, item);
}

/// Fade every item from `first` as one group.
pub(super) fn wrap(items: &mut Vec<Item>, first: usize, opacity: f64) {
    if opacity < 1. && first < items.len() {
        let alpha = (opacity * 255.).round() as u8;
        mark(items, first, Paint::Group { alpha });
        mark(items, items.len(), Paint::GroupEnd);
    }
}

/// Close an element whose contents and decoration are all in place.
pub(super) fn close(scene: &mut Scene, first: usize, style: &Computed) {
    wrap(&mut scene.items, first, style.opacity());
}

/// An open element that shares its scene with ordinary flow. The traversal
/// stack finishes it after the block has closed.
pub(super) struct Scope {
    first: usize,
    opacity: f64,
}

impl Scope {
    /// Call before the element opens. Earlier floats still wait for their
    /// layer. Emit them now, since a group paints above them.
    pub fn begin(flow: &mut Flow<'_>, style: &Computed) -> Option<Self> {
        let opacity = style.opacity();
        if opacity >= 1. {
            return None;
        }
        flow.flush_floats();
        Some(Self {
            first: flow.scene.items.len(),
            opacity,
        })
    }

    pub fn finish(self, flow: &mut Flow<'_>) {
        // Floats inside the element belong to its group, even where a later
        // ancestor contains them.
        flow.flush_floats();
        wrap(&mut flow.scene.items, self.first, self.opacity);
    }
}

/// Combined opacity of the elements around a box that paints in a later
/// layer. It fades as a group of its own instead of joining theirs.
pub(super) fn around(input: &Input<'_>, id: NodeId) -> f64 {
    let mut opacity = 1.;
    let mut parent = input.doc.get(id).and_then(|node| node.parent);
    while let Some(id) = parent {
        if let Some(style) = input.styles.get(&id)
            && style.display != Display::Contents
        {
            opacity *= style.opacity();
        }
        parent = input.doc.get(id).and_then(|node| node.parent);
    }
    opacity
}
