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
        self.gather(scene, first..scene.items.len());
    }

    fn gather(&mut self, scene: &Scene, range: Range<usize>) {
        for at in range {
            if let Paint::Stratum { node } = scene.items[at].paint {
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

    /// Level and source position of the box that decides for `id`: the
    /// outermost raised one around it, or `id` itself.
    fn rank(&self, id: NodeId, raised: Option<NodeId>) -> (i32, usize) {
        let owner = raised.unwrap_or(id);
        let order = self.order.get(&owner).copied().unwrap_or(0);
        (self.level(owner), order)
    }

    /// A box and everything around it. Each comes with the outermost raised
    /// box below it, which decides for all that it holds.
    fn chain(&self, id: NodeId) -> HashMap<NodeId, Option<NodeId>> {
        let mut raised = None;
        let ids = std::iter::once(id).chain(self.around(id));
        ids.map(|id| {
            let below = raised;
            if self.level(id) > 0 {
                raised = Some(id);
            }
            (id, below)
        })
        .collect()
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
        // A page has hundreds of layers and marks, so walk around this box
        // once and around a mark only as far as the two have in common.
        let own = self.chain(id);
        let (mut above, mut floor) = (None::<usize>, 0);
        for &(at, node) in &self.marks {
            let shared = scene.items[at].bounds.intersect(area);
            if own.contains_key(&node) {
                floor = floor.max(at);
            } else if shared.width > 0. && shared.height > 0. {
                let (mut raised, mut common) = (None, None);
                for outer in std::iter::once(node).chain(self.around(node)) {
                    if let Some(below) = own.get(&outer) {
                        common = *below;
                        break;
                    }
                    if self.level(outer) > 0 {
                        raised = Some(outer);
                    }
                }
                if self.rank(node, raised) > self.rank(id, common) {
                    above = Some(above.map_or(at, |old| old.min(at)));
                } else {
                    floor = floor.max(at);
                }
            }
        }
        // A menu in the page header can rank above this layer and yet come
        // before the photo beneath it. One list cannot satisfy both without
        // moving the menu, and losing the text over the photo is worse.
        let Some(at) = above.filter(|at| *at > floor) else {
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
        // The moved layer's own marks are not known yet.
        for (index, _) in &mut self.marks {
            if *index >= at {
                *index += count;
            }
        }
        self.gather(scene, at..at + count);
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
