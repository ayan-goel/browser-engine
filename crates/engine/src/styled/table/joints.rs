//! Paint shared borders as merged lines and the joints between them.
use super::*;
use collapse::Stroke;
use lattice::{Lattice, lead, trail};
use place::Cursor;

// Merge touching pieces of one border so a ruled table needs few items.
#[derive(Clone, Copy, Default)]
struct Line {
    piece: Option<(Stroke, f64, f64)>,
}

impl Line {
    fn extend(
        &mut self,
        stroke: Option<Stroke>,
        start: f64,
        end: f64,
    ) -> Option<(Stroke, f64, f64)> {
        if end <= start {
            return None;
        }
        if let (Some(old), Some(new)) = (&mut self.piece, stroke)
            && old.0 == new
            && old.2 == start
        {
            old.2 = end;
            return None;
        }
        std::mem::replace(&mut self.piece, stroke.map(|s| (s, start, end)))
    }
}

impl Cursor<'_> {
    // CSS leaves joints open. Give each joint to its widest border, then to
    // horizontal ones, then to the upper or left one. Pieces never overlap,
    // so translucent colors blend once.
    pub(super) fn paint_shared(&self, scene: &mut Scene) {
        let Some(shared) = &self.grid.collapsed else {
            return;
        };
        let columns = self.tracks.widths.len();
        let grid = self.grid;
        let lattice = Lattice::new(
            grid.owner,
            &grid.groups,
            &grid.declared,
            &shared.slots,
            columns,
        );
        let last = columns - 1;
        let right = self.tracks.starts[last] + self.tracks.widths[last];
        let x = |c: usize| self.tracks.starts.get(c).copied().unwrap_or(right);
        let bottom = self.rows.last().map_or(self.top, |r| r.top + r.height);
        let y = |r: usize| self.rows.get(r).map_or(bottom, |r| r.top);
        let mut fill = |piece: Option<(Stroke, f64, f64)>, line: f64, across: bool| {
            let Some((stroke, start, end)) = piece else {
                return;
            };
            let (at, thickness) = (line - stroke.lead(), stroke.width);
            let rect = if across {
                Rect {
                    x: start,
                    y: at,
                    width: end - start,
                    height: thickness,
                }
            } else {
                Rect {
                    x: at,
                    y: start,
                    width: thickness,
                    height: end - start,
                }
            };
            boxes::fill(scene, rect, stroke.color, stroke.link);
        };
        let mut open = vec![Line::default(); columns + 1];
        let mut above = vec![None; columns + 1];
        // Bottom of the joints already painted on each vertical line.
        let mut from = vec![0.; columns + 1];
        for row in 0..=self.rows.len() {
            let below: Vec<_> = (0..=columns)
                .map(|c| {
                    (row < self.rows.len())
                        .then(|| lattice.vertical(row, c))
                        .flatten()
                })
                .collect();
            let mut across = Line::default();
            let mut left: Option<Stroke> = None;
            let mut start = x(0);
            for column in 0..=columns {
                let next = (column < columns)
                    .then(|| lattice.horizontal(row, column))
                    .flatten();
                let (level, upright) = ([left, next], [above[column], below[column]]);
                let (x0, x1) = (x(column) - lead(upright), x(column) + trail(upright));
                let (y0, y1) = (y(row) - lead(level), y(row) + trail(level));
                fill(across.extend(left, start, x0), y(row), true);
                fill(
                    open[column].extend(above[column], from[column], y0),
                    x(column),
                    false,
                );
                let wins =
                    widest(level).filter(|h| widest(upright).is_none_or(|v| h.width >= v.width));
                if wins.is_some() {
                    fill(across.extend(wins, x0, x1), y(row), true);
                    // Close the line above, since this joint interrupts it.
                    fill(open[column].piece.take(), x(column), false);
                } else {
                    fill(
                        open[column].extend(widest(upright), y0, y1),
                        x(column),
                        false,
                    );
                    fill(across.piece.take(), y(row), true);
                }
                (left, start, from[column]) = (next, x1, y1);
            }
            fill(across.piece, y(row), true);
            above = below;
        }
        for (column, line) in open.into_iter().enumerate() {
            fill(line.piece, x(column), false);
        }
    }
}

fn widest(pair: [Option<Stroke>; 2]) -> Option<Stroke> {
    match pair {
        [Some(a), Some(b)] if b.width > a.width => Some(b),
        [a, b] => a.or(b),
    }
}
