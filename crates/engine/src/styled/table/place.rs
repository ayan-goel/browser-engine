use super::*;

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
        if let Some(key) = self.anchor {
            flow.scene.anchors.insert(key.clone(), flow.block.y);
        }
    }

    fn minimum_height(self, basis: f64) -> f64 {
        let declared = self.style.height().pixels(None);
        self.style
            .content_size(Some(basis), (None, declared))
            .1
            .unwrap_or_default()
    }
}

impl Owner<'_> {
    // A table height is a floor. Its maximum can lower a declared floor
    // but never the rows, which CSS 2.2 leaves undefined.
    fn table_height(self, basis: f64) -> f64 {
        let declared = self.minimum_height(basis);
        self.style.height_range(basis, None).fit(declared)
    }
}

// One suspended cursor per open table. Resume after each cell's ordinary
// block and inline visits, without recursive layout or a dense row matrix.
pub(in crate::styled) struct Cursor<'a> {
    grid: &'a Grid<'a>,
    widths: Vec<f64>,
    group: usize,
    row: usize,
    next: usize,
    outer: Option<Block>,
    grid_band: Band,
    group_band: Band,
    row_band: Band,
    x: f64,
    bottom: f64,
    minimum: f64,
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
        pending.push(Visit::Table(Box::new(Cursor {
            grid: self,
            grid_band: Band::start(flow, None),
            widths,
            group: 0,
            row: 0,
            next: 0,
            outer: None,
            group_band: Band::start(flow, None),
            row_band: Band::start(flow, None),
            x: 0.,
            bottom: flow.block.y,
            minimum: flow.block.y + self.owner.table_height(basis),
        })));
    }
}

impl<'a> Cursor<'a> {
    pub fn advance(
        mut self: Box<Self>,
        flow: &mut Flow<'_>,
        pending: &mut Vec<Visit<'a>>,
    ) -> &'a Computed {
        while let Some(group) = self.grid.groups.get(self.group) {
            if self.row == 0 && self.next == 0 {
                self.group_band = Band::start(flow, group.owner);
            }
            let Some(row) = group.rows.get(self.row) else {
                self.group_band.paint(flow, group.owner);
                self.row = 0;
                self.group += 1;
                continue;
            };
            if let Some(table) = self.outer.take() {
                flow.block.gap();
                let owner = row.cells[self.next - 1].owner;
                let inset = owner.map_or(0., |o| o.inset(table.width).bottom);
                self.bottom = self.bottom.max(flow.block.y + inset);
                flow.block = table;
            } else {
                self.row_band = Band::start(flow, row.owner);
                self.bottom = flow.block.y
                    + row
                        .owner
                        .and_then(|o| o.style.height().pixels(None))
                        .unwrap_or_default();
                self.x = flow.block.x;
            }
            if let Some(cell) = row.cells.get(self.next) {
                let mut block = Block::viewport(self.widths[self.next]);
                block.line_height = cell.parent.line_height;
                block.x = self.x;
                block.y = flow.block.y;
                self.x += block.width;
                if let Some(owner) = cell.owner {
                    owner.locate(flow);
                    let p = owner.inset(flow.block.width);
                    block.x += p.left;
                    block.y += p.top;
                    block.width = (block.width - p.left - p.right).max(0.);
                    self.bottom = self
                        .bottom
                        .max(block.y + owner.minimum_height(flow.block.width) + p.bottom);
                }
                self.next += 1;
                self.outer = Some(std::mem::replace(&mut flow.block, block));
                pending.push(Visit::Table(self));
                cell.schedule(pending);
                return cell.parent;
            }
            flow.block.y = self.bottom;
            self.paint_row(row, flow);
            if self.grid.inline {
                flow.atomic.first_baseline.get_or_insert(self.bottom);
            }
            self.row += 1;
            self.next = 0;
        }
        // A definite table height is a floor. Preserve surplus below
        // the last row in this subset, without compressing tall content.
        flow.block.y = flow.block.y.max(self.minimum);
        self.grid
            .declared
            .paint(flow, &self.widths, self.grid_band.first, self.grid_band.top);
        self.grid.owner.style
    }

    fn paint_row(&self, row: &Row<'_>, flow: &mut Flow<'_>) {
        // The final cell may determine every earlier border and hit area.
        // Rotate the whole layer once to avoid moving a wide row per cell.
        let scene = &mut flow.scene;
        let end = scene.items.len();
        let mut x = flow.block.x;
        for (cell, &width) in row.cells.iter().zip(&self.widths) {
            if let Some(o) = cell.owner {
                let rect = Rect {
                    x,
                    y: self.row_band.top,
                    width,
                    height: self.bottom - self.row_band.top,
                };
                boxes::decorate(
                    scene,
                    scene.items.len(),
                    rect,
                    o.style,
                    o.style.border_width,
                    o.link,
                );
            }
            x += width;
        }
        scene.items[self.row_band.first..].rotate_left(end - self.row_band.first);
        self.row_band.paint(flow, row.owner);
    }
}
