//! Item areas in whole tracks. Follow CSS Grid §8.3 for line numbers and
//! §8.5 for sparse automatic placement, with one bound on both.
use super::occupied::Occupied;
use crate::css::{Flow, Line, MAX_TRACKS};
use crate::map::HashMap;
use crate::styled::table::Slots;
use std::ops::Range;

/// The columns and rows that one item covers.
pub(super) type Area = [Range<usize>; 2];

pub(super) struct Placement {
    pub areas: Vec<Area>,
    pub counts: [usize; 2],
    /// Implicit tracks in front of the first explicit line.
    pub before: [usize; 2],
}

#[derive(Clone, Copy)]
struct Position {
    // Offset from the first explicit line, absent for automatic placement.
    start: Option<i32>,
    span: i32,
}

const LIMIT: i32 = MAX_TRACKS as i32;

impl Position {
    fn resolve(lines: [Line; 2], explicit: usize) -> Self {
        // Negative numbers count back from the last explicit line.
        let offset = |n: i32| {
            let n = n.clamp(-2 * LIMIT, 2 * LIMIT);
            if n > 0 {
                n - 1
            } else {
                explicit as i32 + 1 + n
            }
        };
        let definite = |start: i32, end: i32| {
            // Clamp to the bounded grid. An area wholly outside it keeps
            // one track at the nearest edge, as §6.6 describes.
            let start = start.clamp(-LIMIT, LIMIT - 1);
            Self {
                start: Some(start),
                span: end.clamp(start + 1, LIMIT) - start,
            }
        };
        let automatic = |span| Self { start: None, span };
        match lines {
            [Line::Number(a), Line::Number(b)] => {
                let (a, b) = (offset(a), offset(b));
                // Swapped lines name the same area. Equal ones drop the end.
                definite(a.min(b), if a == b { a + 1 } else { a.max(b) })
            }
            [Line::Number(a), Line::Span(n)] => definite(offset(a), offset(a) + i32::from(n)),
            [Line::Number(a), Line::Auto] => definite(offset(a), offset(a) + 1),
            [Line::Span(n), Line::Number(b)] => definite(offset(b) - i32::from(n), offset(b)),
            [Line::Auto, Line::Number(b)] => definite(offset(b) - 1, offset(b)),
            // A second span is ignored.
            [Line::Span(n), _] | [Line::Auto, Line::Span(n)] => automatic(i32::from(n)),
            [Line::Auto, Line::Auto] => automatic(1),
        }
    }

    // Tracks this position adds to the extent that earlier items reached.
    fn reach(self, extent: &Range<i32>) -> usize {
        self.start.map_or(0, |start| {
            let before = (extent.start - start).max(0);
            let after = (start + self.span - extent.end).max(0);
            (before + after) as usize
        })
    }

    fn extend(self, extent: &mut Range<i32>) {
        if let Some(start) = self.start {
            extent.start = extent.start.min(start);
            extent.end = extent.end.max(start + self.span);
        }
    }

    fn range(self, before: i32) -> Option<Range<usize>> {
        let start = (self.start? + before) as usize;
        Some(start..start + self.span as usize)
    }
}

/// Place items in source order. `explicit` counts the declared tracks.
pub(super) fn place(
    lines: impl Iterator<Item = [[Line; 2]; 2]>,
    explicit: [usize; 2],
    flow: Flow,
    budget: &mut Slots,
) -> Placement {
    let mut extents = explicit.map(|n| 0..n as i32);
    let positions: Vec<_> = lines
        .map(|lines| {
            let mut item = [0, 1].map(|axis| Position::resolve(lines[axis], explicit[axis]));
            // INVARIANT: Charge covered cells and skipped tracks before any
            // storage depends on them. A refused item takes one automatic
            // cell, so a hostile span cannot hide the rest of the page.
            let cells = item[0].span as usize * item[1].span as usize - 1;
            let reach = item[0].reach(&extents[0]) + item[1].reach(&extents[1]);
            if !budget.take(cells + reach) {
                item = [Position {
                    start: None,
                    span: 1,
                }; 2];
            }
            for (position, extent) in item.iter().zip(&mut extents) {
                position.extend(extent);
            }
            item
        })
        .collect();
    let before = [0, 1].map(|axis: usize| -extents[axis].start);
    // Solve once in terms of the axis that fills first and the other one.
    let (minor, major) = match flow {
        Flow::Row => (0, 1),
        Flow::Column => (1, 0),
    };
    let mut grid = Search {
        occupied: Occupied::default(),
        counts: [0, 1].map(|axis: usize| extents[axis].len()),
        minor,
        major,
        areas: vec![[0..0, 0..0]; positions.len()],
    };
    let ranges: Vec<_> = positions
        .iter()
        .map(|item| [0, 1].map(|axis| item[axis].range(before[axis])))
        .collect();
    grid.run(&positions, &ranges);
    Placement {
        areas: grid.areas,
        counts: grid.counts,
        before: before.map(|n| n as usize),
    }
}

struct Search {
    occupied: Occupied,
    counts: [usize; 2],
    minor: usize,
    major: usize,
    areas: Vec<Area>,
}

impl Search {
    fn set(&mut self, item: usize, major: Range<usize>, minor: Range<usize>) {
        self.occupied.fill(major.clone(), minor.clone());
        self.counts[self.major] = self.counts[self.major].max(major.end);
        self.counts[self.minor] = self.counts[self.minor].max(minor.end);
        self.areas[item][self.major] = major;
        self.areas[item][self.minor] = minor;
    }

    fn run(&mut self, positions: &[[Position; 2]], ranges: &[[Option<Range<usize>>; 2]]) {
        let (a, b) = (self.major, self.minor);
        // First the items with both positions, which may overlap freely.
        for (item, range) in ranges.iter().enumerate() {
            if let (Some(major), Some(minor)) = (&range[a], &range[b]) {
                self.set(item, major.clone(), minor.clone());
            }
        }
        // Then those locked to a row, each after the previous one there.
        let mut cursors: HashMap<usize, usize> = HashMap::default();
        for (item, range) in ranges.iter().enumerate() {
            if let (Some(major), None) = (&range[a], &range[b]) {
                let span = positions[item][b].span as usize;
                let cursor = cursors.entry(major.start).or_default();
                while let Some([_, next]) = self
                    .occupied
                    .conflict(major.clone(), *cursor..*cursor + span)
                {
                    *cursor = next;
                }
                let start = *cursor;
                *cursor += span;
                self.set(item, major.clone(), start..start + span);
            }
        }
        // The widest remaining item decides whether the row grows.
        let spans = positions
            .iter()
            .filter(|p| p[a].start.is_none() && p[b].start.is_none());
        let widest = spans.map(|p| p[b].span as usize).max().unwrap_or(0);
        self.counts[b] = self.counts[b].max(widest);
        // The cursor never moves back, so later items leave earlier holes.
        let [mut row, mut column] = [0, 0];
        for (item, range) in ranges.iter().enumerate() {
            if range[a].is_some() {
                continue;
            }
            let rows = positions[item][a].span as usize;
            if let Some(minor) = &range[b] {
                row += usize::from(minor.start < column);
                column = minor.start;
                while let Some([next, _]) = self.occupied.conflict(row..row + rows, minor.clone()) {
                    row = next;
                }
                self.set(item, row..row + rows, minor.clone());
                continue;
            }
            let span = positions[item][b].span as usize;
            loop {
                if column + span > self.counts[b] {
                    (row, column) = (row + 1, 0);
                }
                match self
                    .occupied
                    .conflict(row..row + rows, column..column + span)
                {
                    Some([_, next]) => column = next,
                    None => break,
                }
            }
            self.set(item, row..row + rows, column..column + span);
        }
    }
}
