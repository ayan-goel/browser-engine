//! CSS 2.2 §17.5.1 paint layers for a grid that settled at its end. Emit
//! column groups, columns, row groups, rows and cells, then move them all
//! below the contents with one rotation.
use super::*;
use place::Cursor;

impl<'a> Cursor<'a> {
    pub(super) fn paint_layers(&self, flow: &mut Flow<'_>) {
        let end = flow.scene.items.len();
        let separate = self.grid.gap != [0.; 2];
        if separate {
            self.separate_columns(&mut flow.scene);
        } else {
            self.grid
                .declared
                .paint(flow, &self.tracks.widths, self.top);
        }
        let inset = self.grid.gap[0];
        let (x, width) = (flow.block.x + inset, flow.block.width - 2. * inset);
        let scene = &mut flow.scene;
        let mut next = 0;
        let mut rest = &self.cells[..];
        for group in &self.grid.groups {
            let rows = &self.rows[next..next + group.rows.len()];
            next += rows.len();
            let cells;
            (cells, rest) = rest.split_at(group.rows.iter().map(|r| r.cells.len()).sum());
            let Some(owner) = group.owner else { continue };
            let y = match rows.first() {
                Some(row) => row.top,
                None => self.rows.get(next).map_or(flow.block.y, |r| r.top),
            };
            let height = rows.last().map_or(0., |r| r.top + r.height - y);
            owner.locate_at(scene, y);
            let rect = Rect {
                x,
                y,
                width,
                height,
            };
            if separate {
                self.behind(scene, owner, rect, cells);
            } else {
                boxes::background(scene, rect, owner.style, owner.link);
            }
        }
        self.paint_rows(scene, x, width);
        for cell in &self.cells {
            if let Some(owner) = cell.cell.owner {
                owner.locate_at(scene, self.rows[cell.row].top);
            }
            // Shared borders belong to grid lines, above every background.
            let border = match self.grid.collapsed {
                Some(_) => Edges::all(0.),
                None => cell.cell.border,
            };
            cell.cell.decorate(scene, self.rect(cell), border);
        }
        self.paint_shared(scene);
        scene.items[self.first..].rotate_left(end - self.first);
    }

    fn rect(&self, cell: &Placed<'_>) -> Rect {
        let (x, width) = self.tracks.band(cell.cell.span.range());
        Rect {
            x,
            y: self.rows[cell.row].top,
            width,
            height: cell.used_height(&self.rows, self.grid.gap[1]),
        }
    }

    // A row's background covers every cell that starts in it, including the
    // part in later rows. It never shows behind a cell from an earlier row.
    fn paint_rows(&self, scene: &mut Scene, x: f64, width: f64) {
        let mut carried: Vec<&Placed<'a>> = Vec::new();
        let mut cells = &self.cells[..];
        let owners = self.grid.groups.iter().flat_map(|g| &g.rows);
        for ((index, row), source) in self.rows.iter().enumerate().zip(owners) {
            let count = source.cells.len();
            let (own, rest) = cells.split_at(count);
            cells = rest;
            carried.retain(|c| c.end_row() > index);
            carried.extend(own.iter().filter(|c| c.cell.span.rows > 1));
            let Some(owner) = source.owner else { continue };
            owner.locate_at(scene, row.top);
            let rect = Rect {
                x,
                y: row.top,
                width,
                height: row.height,
            };
            if self.grid.gap != [0.; 2] {
                self.behind(scene, owner, rect, own);
                continue;
            }
            if carried.is_empty() {
                boxes::background(scene, rect, owner.style, owner.link);
                continue;
            }
            self.paint_between(scene, owner, rect, &carried);
            let tall = own.iter().filter(|c| c.cell.span.rows > 1);
            self.behind(scene, owner, rect, tall);
        }
    }

    // CSS 2.2 §17.6.1 shows only the table's own background in the spacing.
    // Paint each other layer behind the cells that start in it. A missing
    // cell has no box and leaves its slot to the table.
    fn behind<'c>(
        &self,
        scene: &mut Scene,
        owner: Owner<'_>,
        rect: Rect,
        cells: impl IntoIterator<Item = &'c Placed<'a>>,
    ) where
        'a: 'c,
    {
        for cell in cells {
            let clip = self.rect(cell);
            let height = rect.height.max(clip.y + clip.height - rect.y);
            clipped(scene, owner, Rect { height, ..rect }, clip);
        }
    }

    fn separate_columns(&self, scene: &mut Scene) {
        let y = self.rows.first().map_or(self.top, |r| r.top);
        let bottom = self.rows.last().map_or(y, |r| r.top + r.height);
        for layer in self.grid.declared.layers() {
            for band in layer {
                band.owner.locate_at(scene, y);
            }
            for cell in &self.cells {
                let Some(band) = columns::at(layer, cell.cell.span.column) else {
                    continue;
                };
                let (x, width) = self.tracks.band(band.range.clone());
                let clip = self.rect(cell);
                let rect = Rect {
                    x,
                    y,
                    width: width.max(clip.x + clip.width - x),
                    height: bottom - y,
                };
                clipped(scene, band.owner, rect, clip);
            }
        }
    }

    // Fill the row outside its spanning cells with maximal segments. The
    // work is bounded by the slots charged for those cells.
    fn paint_between(
        &self,
        scene: &mut Scene,
        owner: Owner<'_>,
        rect: Rect,
        carried: &[&Placed<'a>],
    ) {
        let mut holes: Vec<_> = carried
            .iter()
            .map(|c| self.tracks.band(c.cell.span.range()))
            .collect();
        holes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut x = rect.x;
        for (start, width) in holes.into_iter().chain([(rect.x + rect.width, 0.)]) {
            if start > x {
                let width = start - x;
                clipped(scene, owner, rect, Rect { x, width, ..rect });
            }
            x = x.max(start + width);
        }
    }
}

// Keep the full box as the paint bounds so a gradient continues across
// every visible piece.
fn clipped(scene: &mut Scene, owner: Owner<'_>, rect: Rect, clip: Rect) {
    let first = scene.items.len();
    boxes::background(scene, rect, owner.style, owner.link);
    for item in &mut scene.items[first..] {
        item.clip = Some(clip);
    }
}
