//! Finished cell contents that can still move vertically. A row's height
//! is unknown until its last cell, or its last spanned row, has closed.
use super::*;
use std::collections::BTreeMap;
use std::mem;
use std::ops::Range;

// Everything one cell appends to the scene is contiguous until the table
// paints. Counters locate it without giving each cell a separate scene.
struct Marks {
    items: usize,
    runs: usize,
    origins: usize,
    scene_height: f64,
    anchors: Option<BTreeMap<String, f64>>,
}

pub(super) struct Open<'a> {
    cell: &'a Cell<'a>,
    marks: Marks,
    row: usize,
    top: f64,
    minimum: f64,
    bottom_inset: f64,
}

pub(super) struct Placed<'a> {
    pub cell: &'a Cell<'a>,
    pub row: usize,
    /// Provisional row top used while formatting the contents.
    pub top: f64,
    /// Bottom border edge required by the contents or a definite height.
    pub bottom: f64,
    items: Range<usize>,
    runs: Range<usize>,
    origins: Range<usize>,
    anchors: BTreeMap<String, f64>,
    height: f64,
    first: Option<f64>,
    last: Option<f64>,
}

/// The enclosing flow's first and last baselines. Cells publish theirs in
/// reading order only once their final position is known.
#[derive(Clone, Copy)]
pub(super) struct Baselines {
    pub first: Option<f64>,
    pub last: Option<f64>,
}

fn origins(scene: &mut Scene) -> &mut [crate::layout::Origin] {
    match &mut scene.placement {
        crate::layout::Placement::Pending(points) => points,
        _ => &mut [],
    }
}

impl<'a> Open<'a> {
    /// Install the cell's content block. `movable` cells keep their anchors
    /// apart, since the map holds coordinates without an owner.
    pub fn begin(
        cell: &'a Cell<'a>,
        flow: &mut Flow<'_>,
        (row, x, width): (usize, f64, f64),
        movable: bool,
    ) -> (Self, Block) {
        let basis = flow.block.width;
        let top = flow.block.y;
        let mut block = Block::viewport(width);
        block.line_height = cell.parent.line_height;
        block.x = x;
        block.y = top;
        let mut minimum = top;
        let mut bottom_inset = 0.;
        if let Some(owner) = cell.owner {
            let p = owner.inset(basis);
            block.x += p.left;
            block.y += p.top;
            block.width = (block.width - p.left - p.right).max(0.);
            minimum = block.y + owner.minimum_height(basis) + p.bottom;
            bottom_inset = p.bottom;
        }
        flow.atomic.first_baseline = None;
        flow.atomic.baseline = None;
        let scene = &mut flow.scene;
        let marks = Marks {
            items: scene.items.len(),
            runs: scene.runs.len(),
            origins: origins(scene).len(),
            scene_height: mem::replace(&mut scene.height, f64::NEG_INFINITY),
            anchors: movable.then(|| mem::take(&mut scene.anchors)),
        };
        let open = Self {
            cell,
            marks,
            row,
            top,
            minimum,
            bottom_inset,
        };
        (open, mem::replace(&mut flow.block, block))
    }

    pub fn finish(self, flow: &mut Flow<'_>, table: Block) -> Placed<'a> {
        flow.block.gap();
        let bottom = flow.block.y + self.bottom_inset;
        flow.block = table;
        let scene = &mut flow.scene;
        let anchors = match self.marks.anchors {
            Some(outer) => mem::replace(&mut scene.anchors, outer),
            None => BTreeMap::new(),
        };
        Placed {
            cell: self.cell,
            row: self.row,
            top: self.top,
            bottom: self.minimum.max(bottom),
            items: self.marks.items..scene.items.len(),
            runs: self.marks.runs..scene.runs.len(),
            origins: self.marks.origins..origins(scene).len(),
            anchors,
            height: mem::replace(&mut scene.height, self.marks.scene_height),
            first: flow.atomic.first_baseline.take(),
            last: flow.atomic.baseline.take(),
        }
    }
}

impl Placed<'_> {
    pub fn end_row(&self) -> usize {
        self.row + self.cell.span.rows
    }

    // INVARIANT: Shift each cell exactly once, before the table rotates its
    // decorations below the contents and invalidates the item ranges.
    pub fn shift(&mut self, scene: &mut Scene, dy: f64, baselines: &mut Baselines) {
        if dy != 0. {
            for item in &mut scene.items[self.items.clone()] {
                item.bounds.y += dy;
                if let Some(clip) = &mut item.clip {
                    clip.y += dy;
                }
            }
            for run in &mut scene.runs[self.runs.clone()] {
                run.y += dy;
            }
            for point in &mut origins(scene)[self.origins.clone()] {
                point.y += dy;
            }
        }
        for (id, top) in mem::take(&mut self.anchors) {
            scene.anchors.insert(id, top + dy);
        }
        scene.height = scene.height.max(self.height + dy);
        if let Some(y) = self.first {
            baselines.first.get_or_insert(y + dy);
        }
        if let Some(y) = self.last {
            baselines.last = Some(y + dy);
        }
    }
}
