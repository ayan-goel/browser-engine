//! Cells taken by placed items. Storage follows occupied rows and their
//! farthest cell, so an empty stretch of the grid costs nothing.
use std::ops::Range;

const BITS: usize = u64::BITS as usize;

// Most grids have fewer than 64 columns and never touch the heap here.
#[derive(Clone, Default)]
struct Row {
    first: u64,
    rest: Vec<u64>,
}

#[derive(Default)]
pub(super) struct Occupied(Vec<Row>);

fn words(cells: Range<usize>) -> impl Iterator<Item = (usize, u64)> {
    (cells.start / BITS..cells.end.div_ceil(BITS)).map(move |word| {
        let start = cells.start.max(word * BITS) - word * BITS;
        let end = cells.end.min((word + 1) * BITS) - word * BITS;
        (word, (u64::MAX >> (BITS - (end - start))) << start)
    })
}

impl Row {
    fn word(&self, index: usize) -> u64 {
        match index.checked_sub(1) {
            None => self.first,
            Some(index) => self.rest.get(index).copied().unwrap_or(0),
        }
    }

    fn set(&mut self, index: usize, bits: u64) {
        let word = match index.checked_sub(1) {
            None => &mut self.first,
            Some(index) => {
                if self.rest.len() <= index {
                    self.rest.resize(index + 1, 0);
                }
                &mut self.rest[index]
            }
        };
        *word |= bits;
    }
}

impl Occupied {
    pub fn fill(&mut self, major: Range<usize>, minor: Range<usize>) {
        if self.0.len() < major.end {
            self.0.resize(major.end, Row::default());
        }
        for row in &mut self.0[major] {
            for (word, bits) in words(minor.clone()) {
                row.set(word, bits);
            }
        }
    }

    /// Return the positions just past the last taken cell on each axis, or
    /// nothing for a free area. A search can resume there without testing
    /// the positions between, since each of them still covers that cell.
    pub fn conflict(&self, major: Range<usize>, minor: Range<usize>) -> Option<[usize; 2]> {
        let mut found: Option<[usize; 2]> = None;
        for (index, row) in self.0.iter().enumerate().take(major.end).skip(major.start) {
            for (word, bits) in words(minor.clone()) {
                let taken = row.word(word) & bits;
                if taken != 0 {
                    let end = (word + 1) * BITS - taken.leading_zeros() as usize;
                    let earlier = found.map_or(0, |[_, end]| end);
                    found = Some([index + 1, end.max(earlier)]);
                }
            }
        }
        found
    }
}
