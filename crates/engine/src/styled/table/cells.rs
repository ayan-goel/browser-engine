//! Finished cell contents that can still move vertically. A row's height
//! is unknown until its last cell, or its last spanned row, has closed.
use super::*;
use crate::css::VerticalAlign;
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
    /// Bottom border edge required by a definite height alone.
    minimum: f64,
    /// Bottom border edge below the unshifted contents.
    content: f64,
    bottom_inset: f64,
    items: Range<usize>,
    runs: Range<usize>,
    origins: Range<usize>,
    anchors: BTreeMap<String, f64>,
    height: f64,
    first: Option<f64>,
    last: Option<f64>,
}

/// Common baseline of a row's participating cells, from the row top.
#[derive(Clone, Copy, Default)]
pub(super) struct RowBaseline {
    pub offset: f64,
    // Only an actual line box can align the table with outside text.
    exported: bool,
}

pub(super) fn row_baseline(cells: &[Placed<'_>]) -> RowBaseline {
    let mut row = RowBaseline::default();
    for cell in cells {
        if cell.align() == VerticalAlign::Baseline {
            row.offset = row.offset.max(cell.baseline());
            row.exported |= cell.first.is_some();
        }
    }
    row
}

/// The enclosing flow's first and last baselines. Cells publish theirs in
/// reading order only once their final position is known.
#[derive(Clone, Copy)]
pub(super) struct Baselines {
    pub first: Option<f64>,
    pub last: Option<f64>,
}

impl Baselines {
    /// Prefer the aligned baseline over the row's first cell in order.
    pub fn publish(&mut self, top: f64, row: RowBaseline) {
        if row.exported {
            self.first.get_or_insert(top + row.offset);
        }
    }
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
            let p = cell.inset(owner, basis);
            block.x += p.left;
            block.y += p.top;
            block.width = (block.width - p.left - p.right).max(0.);
            minimum = block.y + owner.minimum_height(cell.border, basis) + p.bottom;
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
            minimum: self.minimum,
            content: bottom,
            bottom_inset: self.bottom_inset,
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
    pub fn align(&self) -> VerticalAlign {
        use VerticalAlign::*;
        let owner = self.cell.owner;
        match owner.map_or(Baseline, |o| o.style.vertical_align()) {
            align @ (Top | Middle | Bottom) => align,
            // CSS 2.2 §17.5.3 gives a cell no other placement.
            _ => Baseline,
        }
    }

    // Without a line box CSS 2.2 uses the bottom content edge. Take it from
    // the contents, since the used cell height depends on this result.
    pub fn baseline(&self) -> f64 {
        self.first.unwrap_or(self.content - self.bottom_inset) - self.top
    }

    /// Lowest border edge once its baseline sits at `baseline`.
    pub fn bottom(&self, baseline: f64) -> f64 {
        let shift = match self.align() {
            VerticalAlign::Baseline => baseline - self.baseline(),
            _ => 0.,
        };
        self.minimum.max(self.content + shift)
    }

    /// Distance the contents move down inside a cell of the used height.
    pub fn offset(&self, baseline: f64, height: f64) -> f64 {
        let spare = (height - (self.content - self.top)).max(0.);
        match self.align() {
            VerticalAlign::Top => 0.,
            VerticalAlign::Middle => spare / 2.,
            VerticalAlign::Bottom => spare,
            _ => baseline - self.baseline(),
        }
    }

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
                point.translate(0., dy);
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
