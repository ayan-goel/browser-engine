//! HTML cell spans mapped to sparse grid positions. Occupancy is a sorted
//! list of open row spans, so no dense matrix follows an author's number.
use super::*;

const MAX_COLUMNS: usize = 1000;
const MAX_ROWS: usize = 65_534;

/// Position and extent within the final grid. Zero rows means the rest of
/// the row group until `Slots::assign` replaces it with an actual count.
#[derive(Clone, Copy)]
pub(super) struct Span {
    pub column: usize,
    pub columns: usize,
    pub rows: usize,
    /// The author gave it several columns, even if none but the first holds
    /// another cell and the rest were dropped from the grid.
    pub wide: bool,
}

impl Span {
    pub const ONE: Self = Self {
        column: 0,
        columns: 1,
        rows: 1,
        wide: false,
    };

    pub fn read(entry: Entry<'_>, input: &Input<'_>) -> Self {
        let NodeKind::Element { name, attributes } = &input.doc.get(entry.id).unwrap().kind else {
            return Self::ONE;
        };
        // Only HTML cells carry these attributes, whatever their display.
        if !matches!(name.as_str(), "td" | "th") {
            return Self::ONE;
        }
        let value = |name| attributes.get(name).and_then(|text| count(text));
        Self {
            column: 0,
            columns: value("colspan")
                .filter(|&n| n > 0)
                .unwrap_or(1)
                .min(MAX_COLUMNS),
            rows: value("rowspan").unwrap_or(1).min(MAX_ROWS),
            wide: false,
        }
    }

    pub fn end(self) -> usize {
        self.column + self.columns
    }

    pub fn range(self) -> std::ops::Range<usize> {
        self.column..self.end()
    }

    fn single(self) -> bool {
        self.columns == 1 && self.rows == 1
    }
}

// HTML's rules for parsing non-negative integers. Skip leading ASCII
// whitespace, allow one sign and ignore everything after the digits.
fn count(text: &str) -> Option<usize> {
    let text = text.trim_start_matches([' ', '\t', '\n', '\x0c', '\r']);
    let negative = text.starts_with('-');
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    let mut value = None;
    for digit in digits.bytes().take_while(u8::is_ascii_digit) {
        let digit = usize::from(digit - b'0');
        value = Some(
            value
                .unwrap_or(0_usize)
                .saturating_mul(10)
                .saturating_add(digit),
        );
    }
    value.filter(|&n| !negative || n == 0)
}

/// Grid slots beyond the first one of each cell, shared by all tables in
/// a document. Cells themselves are already bounded by the parsed DOM.
pub(in crate::styled) struct Slots(usize);

impl Default for Slots {
    fn default() -> Self {
        Self(1 << 16)
    }
}

struct Open {
    columns: std::ops::Range<usize>,
    until: usize,
}

impl Slots {
    // INVARIANT: Charge every extra slot before any storage or per-row work
    // depends on it. A refused cell becomes 1 × 1 and leaves the remainder
    // for later cells, so one hostile span cannot reject the document.
    fn charge(&mut self, span: Span) -> Span {
        if self.take(span.columns * span.rows - 1) {
            span
        } else {
            Span::ONE
        }
    }

    pub fn take(&mut self, count: usize) -> bool {
        let rest = self.0.checked_sub(count);
        self.0 = rest.unwrap_or(self.0);
        rest.is_some()
    }

    /// Place every cell and return the number of columns.
    pub(super) fn assign(
        &mut self,
        groups: &mut [Group<'_>],
        declared: usize,
        fixed: bool,
    ) -> usize {
        let mut columns = declared;
        let mut spanning = false;
        for group in &mut *groups {
            let mut open: Vec<Open> = Vec::new();
            let count = group.rows.len();
            for (index, row) in group.rows.iter_mut().enumerate() {
                open.retain(|o| o.until > index);
                let earlier = open.len();
                let mut next = 0;
                let mut x = 0;
                for cell in &mut row.cells {
                    // Open spans are sorted by start. Skip only the slots at
                    // the insertion point. As in HTML, a wide cell may still
                    // overlap a later span from an earlier row.
                    while next < earlier && open[next].columns.start <= x {
                        x = x.max(open[next].columns.end);
                        next += 1;
                    }
                    let mut span = cell.span;
                    if !span.single() {
                        // A span never leaves its row group.
                        let rest = count - index;
                        span.rows = if span.rows == 0 {
                            rest
                        } else {
                            span.rows.min(rest)
                        };
                        span = self.charge(span);
                        spanning |= !span.single();
                    }
                    span.column = x;
                    x = span.end();
                    if span.rows > 1 {
                        open.push(Open {
                            columns: span.range(),
                            until: index + span.rows,
                        });
                    }
                    cell.span = span;
                }
                if open.len() > earlier {
                    open.sort_by_key(|o| o.columns.start);
                }
                columns = columns.max(x);
            }
        }
        // Fixed layout shares space even with slots under a span that have
        // no cell of their own. Their allocation was charged above.
        if spanning && !fixed {
            columns = compact(groups, declared);
        }
        columns
    }
}

// A column exists only where a cell originates or a column box defines it.
// Dropping the others keeps `colspan=1000` above two cells at two tracks,
// with no storage, spacing or share of the width for the remainder.
fn compact(groups: &mut [Group<'_>], declared: usize) -> usize {
    let cells = groups.iter().flat_map(|g| &g.rows).flat_map(|r| &r.cells);
    let mut starts: Vec<usize> = (0..declared).chain(cells.map(|c| c.span.column)).collect();
    starts.sort_unstable();
    starts.dedup();
    for cell in groups
        .iter_mut()
        .flat_map(|g| &mut g.rows)
        .flat_map(|r| &mut r.cells)
    {
        let first = starts.partition_point(|&s| s < cell.span.column);
        let end = starts.partition_point(|&s| s < cell.span.end());
        cell.span.column = first;
        cell.span.wide = cell.span.columns > 1;
        cell.span.columns = end - first;
    }
    starts.len()
}

/// Settle narrower spans first, so a wide heading only adds what its
/// columns still lack. A deficit is divided as a table's own width is.
pub(super) fn widen(tracks: &mut [Track], mut cells: Vec<(Span, Track)>, gap: f64) {
    cells.sort_by_key(|(span, _)| span.columns);
    for (span, bounds) in cells {
        let tracks = &mut tracks[span.range()];
        let inner = gap * (span.columns - 1) as f64;
        share_percent(tracks, bounds.percent);
        let min: f64 = tracks.iter().map(|t| t.min).sum();
        if bounds.min - inner > min {
            for (track, width) in
                std::iter::zip(track::divide(tracks, bounds.min - inner), &mut *tracks)
            {
                width.min = width.min.max(track);
                width.max = width.max.max(width.min);
            }
        }
        let max: f64 = tracks.iter().map(|t| t.max).sum();
        if bounds.max - inner > max {
            for (track, width) in
                std::iter::zip(track::divide(tracks, bounds.max - inner), &mut *tracks)
            {
                width.max = width.max.max(track);
            }
        }
    }
}

/// What a wide cell asks beyond its columns' own percentages goes to those
/// without one, by their content.
fn share_percent(tracks: &mut [Track], wanted: f64) {
    let known: f64 = tracks.iter().map(|t| t.percent).sum();
    let open = tracks.iter().filter(|t| t.percent == 0.);
    let (count, content) = open.fold((0., 0.), |(n, sum), t| (n + 1., sum + t.max));
    if wanted <= known || count == 0. {
        return;
    }
    for track in tracks.iter_mut().filter(|t| t.percent == 0.) {
        let part = if content > 0. {
            track.max / content
        } else {
            1. / count
        };
        track.percent = (wanted - known) * part;
    }
}
