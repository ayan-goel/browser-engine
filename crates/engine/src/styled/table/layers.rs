//! CSS 2.2 §17.5.1 paint layers for a grid that settled at its end. Emit
//! column groups, columns, row groups, rows and cells, then move them all
//! below the contents with one rotation.
use super::*;
use place::Cursor;

impl<'a> Cursor<'a> {
    pub(super) fn paint_layers(&self, flow: &mut Flow<'_>) {
        let end = flow.scene.items.len();
        self.grid
            .declared
            .paint(flow, &self.tracks.widths, self.top);
        let (x, width) = (flow.block.x, flow.block.width);
        let scene = &mut flow.scene;
        let mut next = 0;
        for group in &self.grid.groups {
            let rows = &self.rows[next..next + group.rows.len()];
            next += rows.len();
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
            boxes::background(scene, rect, owner.style, owner.link);
        }
        self.paint_rows(scene, x, width);
        for cell in &self.cells {
            if let Some(owner) = cell.cell.owner {
                owner.locate_at(scene, self.rows[cell.row].top);
            }
            cell.cell.decorate(scene, self.rect(cell));
        }
        scene.items[self.first..].rotate_left(end - self.first);
    }

    fn rect(&self, cell: &Placed<'_>) -> Rect {
        let (x, width) = self.tracks.span(cell.cell.span);
        Rect {
            x,
            y: self.rows[cell.row].top,
            width,
            height: cell.used_height(&self.rows),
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
            if carried.is_empty() {
                boxes::background(scene, rect, owner.style, owner.link);
                continue;
            }
            self.paint_between(scene, owner, rect, &carried);
            for cell in own.iter().filter(|c| c.cell.span.rows > 1) {
                let area = self.rect(cell);
                let height = area.height;
                clipped(scene, owner, Rect { height, ..rect }, area);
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
            .map(|c| self.tracks.span(c.cell.span))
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
