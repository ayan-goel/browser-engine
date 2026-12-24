//! Unit edges of a collapsed grid. Each lookup compares at most ten boxes.
use super::*;
use collapse::{Contest, Side, Stroke};

struct RowOwners<'g> {
    row: Option<Owner<'g>>,
    group: Option<Owner<'g>>,
    first: bool,
    last: bool,
}

pub(super) struct Lattice<'g> {
    table: Owner<'g>,
    cells: Vec<(usize, &'g Cell<'g>)>,
    rows: Vec<RowOwners<'g>>,
    declared: &'g columns::Columns<'g>,
    slots: &'g [u32],
    columns: usize,
}

impl<'g> Lattice<'g> {
    pub fn new(
        table: Owner<'g>,
        groups: &'g [Group<'g>],
        declared: &'g columns::Columns<'g>,
        slots: &'g [u32],
        columns: usize,
    ) -> Self {
        let mut cells = Vec::new();
        let mut rows = Vec::new();
        for group in groups {
            for (index, row) in group.rows.iter().enumerate() {
                cells.extend(row.cells.iter().map(|c| (rows.len(), c)));
                rows.push(RowOwners {
                    row: row.owner,
                    group: group.owner,
                    first: index == 0,
                    last: index + 1 == group.rows.len(),
                });
            }
        }
        Self {
            table,
            cells,
            rows,
            declared,
            slots,
            columns,
        }
    }

    fn slot(&self, row: Option<usize>, column: Option<usize>) -> u32 {
        match (row, column) {
            (Some(r), Some(c)) if r < self.rows.len() && c < self.columns => {
                self.slots[r * self.columns + c]
            }
            _ => 0,
        }
    }

    fn cell(&self, number: u32) -> Option<Owner<'g>> {
        let index = usize::try_from(number).unwrap().checked_sub(1)?;
        self.cells[index].1.owner
    }

    /// The edge above `row`, or below the grid at the row count.
    pub fn horizontal(&self, row: usize, column: usize) -> Option<Stroke> {
        let above = row.checked_sub(1);
        let (a, b) = (
            self.slot(above, Some(column)),
            self.slot(Some(row), Some(column)),
        );
        if a != 0 && a == b {
            return None;
        }
        let mut contest = Contest::default();
        contest.offer(self.cell(a), Side::Bottom);
        contest.offer(self.cell(b), Side::Top);
        let above = above.map(|r| &self.rows[r]);
        let below = self.rows.get(row);
        contest.offer(above.and_then(|r| r.row), Side::Bottom);
        contest.offer(below.and_then(|r| r.row), Side::Top);
        contest.offer(above.filter(|r| r.last).and_then(|r| r.group), Side::Bottom);
        contest.offer(below.filter(|r| r.first).and_then(|r| r.group), Side::Top);
        let side = match row {
            0 => Side::Top,
            _ if row == self.rows.len() => Side::Bottom,
            _ => return contest.winner(),
        };
        let [groups, tracks] = self.declared.layers();
        for layer in [tracks, groups] {
            contest.offer(columns::at(layer, column).map(|b| b.owner), side);
        }
        contest.offer(Some(self.table), side);
        contest.winner()
    }

    /// The edge left of `column`, or right of the grid at the column count.
    pub fn vertical(&self, row: usize, column: usize) -> Option<Stroke> {
        let before = column.checked_sub(1);
        let (a, b) = (
            self.slot(Some(row), before),
            self.slot(Some(row), Some(column)),
        );
        if a != 0 && a == b {
            return None;
        }
        let mut contest = Contest::default();
        contest.offer(self.cell(a), Side::Right);
        contest.offer(self.cell(b), Side::Left);
        let outer = match column {
            0 => Some(Side::Left),
            _ if column == self.columns => Some(Side::Right),
            _ => None,
        };
        if let Some(side) = outer {
            contest.offer(self.rows[row].row, side);
            contest.offer(self.rows[row].group, side);
        }
        let [groups, tracks] = self.declared.layers();
        for layer in [tracks, groups] {
            let left = before.and_then(|c| columns::at(layer, c));
            let left = left.filter(|b| b.range.end == column);
            let right = columns::at(layer, column).filter(|b| b.range.start == column);
            contest.offer(left.map(|b| b.owner), Side::Right);
            contest.offer(right.map(|b| b.owner), Side::Left);
        }
        if let Some(side) = outer {
            contest.offer(Some(self.table), side);
        }
        contest.winner()
    }

    /// Each cell's largest share of the borders along its sides.
    pub fn halves(&self) -> Vec<Edges<f64>> {
        let cells = self.cells.iter().map(|&(row, cell)| {
            let (span, end) = (cell.span, row + cell.span.rows);
            Edges {
                top: trail(span.range().map(|c| self.horizontal(row, c))),
                right: lead((row..end).map(|r| self.vertical(r, span.end()))),
                bottom: lead(span.range().map(|c| self.horizontal(end, c))),
                left: trail((row..end).map(|r| self.vertical(r, span.column))),
            }
        });
        cells.collect()
    }

    /// The halves outside the first and last grid lines.
    pub fn outer(&self) -> Edges<f64> {
        let (rows, columns) = (self.rows.len(), self.columns);
        Edges {
            top: lead((0..columns).map(|c| self.horizontal(0, c))),
            right: trail((0..rows).map(|r| self.vertical(r, columns))),
            bottom: trail((0..columns).map(|c| self.horizontal(rows, c))),
            left: lead((0..rows).map(|r| self.vertical(r, 0))),
        }
    }
}

pub(super) fn lead(edges: impl IntoIterator<Item = Option<Stroke>>) -> f64 {
    let widths = edges.into_iter().flatten().map(Stroke::lead);
    widths.fold(0., f64::max)
}

pub(super) fn trail(edges: impl IntoIterator<Item = Option<Stroke>>) -> f64 {
    let widths = edges.into_iter().flatten().map(Stroke::trail);
    widths.fold(0., f64::max)
}
