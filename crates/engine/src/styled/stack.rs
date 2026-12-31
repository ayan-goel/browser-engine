//! Order between boxes that stay in the flow and boxes placed afterwards.
//!
//! A relative box paints with its surroundings, long before the absolute
//! ones around it are laid out. It leaves a mark in front of its first item.
//! A box that belongs beneath it can then slip in there, which is how a page
//! keeps a headline above the photo it was written over.
use super::*;
use crate::layout::StickyRange;
use std::ops::Range;

/// Leave a mark before everything the box painted.
pub(super) fn mark(scene: &mut Scene, first: usize, bounds: Rect, node: NodeId) {
    if first < scene.items.len() {
        let item = Item {
            bounds,
            clip: None,
            link: None,
            paint: Paint::Stratum { node },
        };
        scene.items.insert(first, item);
    }
}

/// Item ranges that have to follow when items move.
pub(super) type Ranges<'r> = (&'r mut Vec<Range<usize>>, &'r mut Vec<StickyRange>);

fn all<'r>((fixed, sticky): &'r mut Ranges<'_>) -> impl Iterator<Item = &'r mut Range<usize>> {
    let sticky = sticky.iter_mut().map(|range| &mut range.items);
    fixed.iter_mut().chain(sticky)
}

pub(super) struct Strata<'a> {
    input: &'a Input<'a>,
    order: &'a HashMap<NodeId, usize>,
    /// Every mark in the scene by its index.
    marks: Vec<(usize, NodeId)>,
}

impl<'a> Strata<'a> {
    pub fn new(input: &'a Input<'a>, order: &'a HashMap<NodeId, usize>, scene: &Scene) -> Self {
        let mut strata = Self {
            input,
            order,
            marks: Vec::new(),
        };
        strata.collect(scene, 0);
        strata
    }

    pub fn collect(&mut self, scene: &Scene, first: usize) {
        for (at, item) in scene.items.iter().enumerate().skip(first) {
            if let Paint::Stratum { node } = item.paint {
                self.marks.push((at, node));
            }
        }
    }

    fn around(&self, id: NodeId) -> impl Iterator<Item = NodeId> {
        let parent = |id: &NodeId| self.input.doc.get(*id)?.parent;
        std::iter::successors(parent(&id), parent)
    }

    fn level(&self, id: NodeId) -> i32 {
        let style = self.input.styles.get(&id);
        style.map_or(0, |style| {
            let placed = style.positioned() || style.relative() || style.sticky();
            if placed { style.stack_level() } else { 0 }
        })
    }

    /// Level and source position of a box as seen from outside `other`. A
    /// raised box around it decides for everything it holds.
    fn rank(&self, id: NodeId, other: NodeId) -> (i32, usize) {
        let outer: Vec<_> = self.around(other).collect();
        let owner = std::iter::once(id)
            .chain(self.around(id))
            .take_while(|id| !outer.contains(id))
            .filter(|id| self.level(*id) > 0)
            .last()
            .unwrap_or(id);
        let order = self.order.get(&owner).copied().unwrap_or(0);
        (self.level(owner), order)
    }

    /// Move the layer that starts at `first` beneath every marked box that
    /// covers it and ranks higher.
    pub fn settle(&mut self, scene: &mut Scene, first: usize, id: NodeId, ranges: Ranges<'_>) {
        let area = scene.items[first..]
            .iter()
            .filter(|item| !item.paint.inert())
            .map(Item::visible)
            .filter(|r| r.width > 0. && r.height > 0.)
            .reduce(Rect::union);
        let Some(area) = area else { return };
        let above = |&(at, node): &(usize, NodeId)| {
            let shared = scene.items[at].bounds.intersect(area);
            shared.width > 0.
                && shared.height > 0.
                && !self.around(id).any(|outer| outer == node)
                && self.rank(node, id) > self.rank(id, node)
        };
        let Some(at) = self.marks.iter().filter(|m| above(m)).map(|m| m.0).min() else {
            return self.collect(scene, first);
        };
        self.insert(
            scene,
            first,
            outside(&scene.items[..at]).unwrap_or(at),
            ranges,
        );
    }

    /// Move the layer that starts at `first` to `at` and keep every index.
    pub fn insert(&mut self, scene: &mut Scene, first: usize, at: usize, mut ranges: Ranges<'_>) {
        let count = scene.items.len() - first;
        scene.items[at..].rotate_right(count);
        for range in all(&mut ranges).filter(|range| range.start >= at) {
            range.start += count;
            range.end += count;
        }
        self.marks.clear();
        self.collect(scene, 0);
    }
}

/// The start of the outermost group still open after these items. A layer
/// must not fade with a group that it does not belong to.
fn outside(items: &[Item]) -> Option<usize> {
    let mut open = Vec::new();
    for (at, item) in items.iter().enumerate() {
        match item.paint {
            Paint::Group { .. } => open.push(at),
            Paint::GroupEnd => {
                open.pop();
            }
            _ => {}
        }
    }
    open.first().copied()
}

/// Remove the marks from a finished scene.
pub(super) fn clear(scene: &mut Scene) {
    let marks: Vec<_> = scene
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| matches!(item.paint, Paint::Stratum { .. }))
        .map(|(at, _)| at)
        .collect();
    if marks.is_empty() {
        return;
    }
    scene
        .items
        .retain(|item| !matches!(item.paint, Paint::Stratum { .. }));
    let moved = |range: &mut Range<usize>| {
        for end in [&mut range.start, &mut range.end] {
            *end -= marks.partition_point(|mark| mark < end);
        }
    };
    match &mut scene.placement {
        crate::layout::Placement::Fixed(fixed) => fixed.iter_mut().for_each(moved),
        crate::layout::Placement::Layers(layers) => {
            layers.fixed.iter_mut().for_each(moved);
            layers.sticky.iter_mut().for_each(|r| moved(&mut r.items));
        }
        _ => {}
    }
}
