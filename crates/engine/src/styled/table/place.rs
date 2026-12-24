use super::*;
use crate::css::VerticalAlign;
use cells::{Baselines, Open};
use settle::RowBox;
use tracks::Tracks;

struct Band {
    first: usize,
    top: f64,
}

impl Band {
    fn start(flow: &mut Flow<'_>, owner: Option<Owner<'_>>) -> Self {
        if let Some(owner) = owner {
            owner.locate(flow);
        }
        Self {
            first: flow.scene.items.len(),
            top: flow.block.y,
        }
    }

    fn paint(&self, flow: &mut Flow<'_>, owner: Option<Owner<'_>>) {
        if let Some(owner) = owner {
            let rect = Rect {
                x: flow.block.x,
                y: self.top,
                width: flow.block.width,
                height: flow.block.y - self.top,
            };
            let end = flow.scene.items.len();
            boxes::background(&mut flow.scene, rect, owner.style, owner.link);
            flow.scene.items[self.first..].rotate_left(end - self.first);
        }
    }
}

impl Owner<'_> {
    pub(super) fn locate(self, flow: &mut Flow<'_>) {
        self.locate_at(&mut flow.scene, flow.block.y);
    }

    pub(super) fn locate_at(self, scene: &mut Scene, y: f64) {
        if let Some(key) = self.anchor {
            scene.anchors.insert(key.clone(), y);
        }
    }

    pub(super) fn minimum_height(self, border: Edges<f64>, basis: f64) -> f64 {
        let declared = self.style.height().pixels(None);
        self.style
            .content_size_within(border, Some(basis), (None, declared))
            .1
            .unwrap_or_default()
    }
}

impl Owner<'_> {
    // A table height is a floor. Its maximum can lower a declared floor
    // but never the rows, which CSS 2.2 leaves undefined.
    fn table_height(self, basis: f64) -> f64 {
        let declared = self.minimum_height(self.style.border_width, basis);
        self.style.height_range(basis, None).fit(declared)
    }
}

// One suspended cursor per open table. Resume after each cell's ordinary
// block and inline visits, without recursive layout or a dense row matrix.
pub(in crate::styled) struct Cursor<'a> {
    pub(super) grid: &'a Grid<'a>,
    pub(super) tracks: Tracks,
    group: usize,
    row: usize,
    next: usize,
    outer: Option<(Open<'a>, Block)>,
    pub(super) first: usize,
    pub(super) top: f64,
    group_band: Band,
    row_band: Band,
    bottom: f64,
    minimum: f64,
    pub(super) baselines: Baselines,
    // One row at a time, or every row of a grid that settles at its end.
    pub(super) cells: Vec<Placed<'a>>,
    pub(super) rows: Vec<RowBox>,
}

impl<'a> Grid<'a> {
    pub(super) fn rows(
        &'a self,
        flow: &mut Flow<'_>,
        pending: &mut Vec<Visit<'a>>,
        widths: Vec<f64>,
        basis: f64,
    ) {
        // The first line of the first row supplies an inline table's
        // baseline. Captions sit outside the grid and cannot supply it.
        if self.inline {
            flow.atomic.first_baseline = None;
        }
        let frame = self.frame();
        pending.push(Visit::Table(Box::new(Cursor {
            grid: self,
            tracks: Tracks::new(widths, flow.block.x, self.gap[0]),
            group: 0,
            row: 0,
            next: 0,
            outer: None,
            first: flow.scene.items.len(),
            top: flow.block.y,
            group_band: Band::start(flow, None),
            row_band: Band::start(flow, None),
            bottom: flow.block.y,
            minimum: flow.block.y + frame.table_height(basis),
            baselines: Baselines {
                first: flow.atomic.first_baseline,
                last: flow.atomic.baseline,
            },
            cells: Vec::new(),
            rows: Vec::new(),
        })));
    }
}

impl<'a> Cursor<'a> {
    pub fn advance(
        mut self: Box<Self>,
        flow: &mut Flow<'_>,
        pending: &mut Vec<Visit<'a>>,
    ) -> &'a Computed {
        let settles = self.grid.settles;
        while let Some(group) = self.grid.groups.get(self.group) {
            if self.row == 0 && self.next == 0 {
                self.group_band = Band::start(flow, group.owner.filter(|_| !settles));
            }
            let Some(row) = group.rows.get(self.row) else {
                if !settles {
                    self.group_band.paint(flow, group.owner);
                }
                self.row = 0;
                self.group += 1;
                continue;
            };
            if let Some((open, table)) = self.outer.take() {
                self.cells.push(open.finish(flow, table));
            } else {
                self.row_band = Band::start(flow, row.owner.filter(|_| !settles));
                self.bottom = flow.block.y + row.height().unwrap_or_default();
            }
            if let Some(cell) = row.cells.get(self.next) {
                if let Some(owner) = cell.owner.filter(|_| !settles) {
                    owner.locate(flow);
                }
                let (x, width) = self.tracks.band(cell.span.range());
                // Only a cell that may move keeps its anchors apart.
                let movable = settles
                    || cell
                        .owner
                        .is_some_and(|o| o.style.vertical_align() != VerticalAlign::Top);
                self.outer = Some(Open::begin(
                    cell,
                    flow,
                    (self.rows.len(), x, width),
                    movable,
                ));
                self.next += 1;
                pending.push(Visit::Table(self));
                cell.schedule(pending);
                return cell.parent;
            }
            self.close_row(row, flow);
            self.row += 1;
            self.next = 0;
        }
        if settles {
            self.settle(flow);
        }
        // A definite table height is a floor. Preserve surplus below
        // the last row in this subset, without compressing tall content.
        flow.block.y = flow.block.y.max(self.minimum);
        if settles {
            self.paint_layers(flow);
        } else {
            let end = flow.scene.items.len();
            self.grid
                .declared
                .paint(flow, &self.tracks.widths, self.top);
            if flow.scene.items.len() > end {
                flow.scene.items[self.first..].rotate_left(end - self.first);
            }
        }
        flow.atomic.first_baseline = self.baselines.first;
        flow.atomic.baseline = self.baselines.last;
        self.grid.frame().style
    }

    fn close_row(&mut self, row: &Row<'_>, flow: &mut Flow<'_>) {
        let top = self.row_band.top;
        let first = self.cells.len() - row.cells.len();
        let baseline = cells::row_baseline(&self.cells[first..]);
        for cell in &self.cells[first..] {
            if cell.cell.span.rows == 1 {
                self.bottom = self.bottom.max(cell.bottom(baseline.offset));
            }
        }
        flow.block.y = self.bottom;
        if self.grid.settles {
            self.rows
                .push(RowBox::new((top, self.bottom), row.height(), baseline));
            return;
        }
        self.baselines.publish(top, baseline);
        for mut cell in self.cells.drain(..) {
            let dy = cell.offset(baseline.offset, self.bottom - top);
            cell.shift(&mut flow.scene, dy, &mut self.baselines);
        }
        self.paint_row(row, flow);
        if self.grid.inline {
            self.baselines.first.get_or_insert(self.bottom);
        }
    }

    fn paint_row(&self, row: &Row<'_>, flow: &mut Flow<'_>) {
        // The final cell may determine every earlier border and hit area.
        // Rotate the whole layer once to avoid moving a wide row per cell.
        let scene = &mut flow.scene;
        let end = scene.items.len();
        for cell in &row.cells {
            let (x, width) = self.tracks.band(cell.span.range());
            let rect = Rect {
                x,
                y: self.row_band.top,
                width,
                height: self.bottom - self.row_band.top,
            };
            cell.decorate(scene, rect, cell.border);
        }
        scene.items[self.row_band.first..].rotate_left(end - self.row_band.first);
        self.row_band.paint(flow, row.owner);
    }
}
