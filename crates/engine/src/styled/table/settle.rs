//! Final row geometry for grids whose earlier rows depend on later ones.
use super::*;
use cells::RowBaseline;
use place::Cursor;

pub(super) struct RowBox {
    /// Provisional while formatting, final after settling.
    pub top: f64,
    pub height: f64,
    definite: bool,
    baseline: RowBaseline,
}

impl RowBox {
    pub fn new((top, bottom): (f64, f64), declared: Option<f64>, baseline: RowBaseline) -> Self {
        Self {
            top,
            height: bottom - top,
            definite: declared.is_some(),
            baseline,
        }
    }
}

impl Placed<'_> {
    pub(super) fn used_height(&self, rows: &[RowBox], gap: f64) -> f64 {
        let rows = &rows[self.row..self.end_row()];
        rows.iter().map(|r| r.height).sum::<f64>() + gap * (rows.len() - 1) as f64
    }
}

impl Cursor<'_> {
    pub(super) fn settle(&mut self, flow: &mut Flow<'_>) {
        self.grow_rows();
        let gap = self.grid.gap[1];
        let mut y = self.top;
        for row in &mut self.rows {
            y += gap;
            row.top = y;
            y += row.height;
        }
        // An inline table falls back to its first row's bottom edge before
        // any line in a later row can supply the baseline.
        let fallback = self.rows.first().filter(|_| self.grid.inline);
        let fallback = fallback.map(|row| row.top + row.height);
        let mut previous = None;
        for cell in &mut self.cells {
            let row = &self.rows[cell.row];
            if previous != Some(cell.row) {
                if cell.row > 0 {
                    self.baselines.first = self.baselines.first.or(fallback);
                }
                self.baselines.publish(row.top, row.baseline);
                previous = Some(cell.row);
            }
            let height = cell.used_height(&self.rows, gap);
            let dy = row.top - cell.top + cell.offset(row.baseline.offset, height);
            cell.shift(&mut flow.scene, dy, &mut self.baselines);
        }
        self.baselines.first = self.baselines.first.or(fallback);
        // Spacing also closes the grid, unless there was no row to frame.
        flow.block.y = y + if self.rows.is_empty() { 0. } else { gap };
    }

    // CSS 2.2 §17.5.3 requires only that the rows together contain the cell.
    // Share the deficit equally and leave definite rows alone when another
    // row can grow. Fewer rows settle first, matching the column order.
    fn grow_rows(&mut self) {
        let mut tall: Vec<&Placed<'_>> =
            self.cells.iter().filter(|c| c.cell.span.rows > 1).collect();
        tall.sort_by_key(|c| c.cell.span.rows);
        let gap = self.grid.gap[1];
        for cell in tall {
            let bottom = cell.bottom(self.rows[cell.row].baseline.offset);
            let deficit = bottom - cell.top - cell.used_height(&self.rows, gap);
            if deficit <= 0. {
                continue;
            }
            let rows = &mut self.rows[cell.row..cell.end_row()];
            let auto = rows.iter().filter(|r| !r.definite).count();
            let share = deficit / if auto == 0 { rows.len() } else { auto } as f64;
            for row in rows {
                if auto == 0 || !row.definite {
                    row.height += share;
                }
            }
        }
    }
}
