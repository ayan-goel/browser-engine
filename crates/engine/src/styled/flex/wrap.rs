//! Break a row into lines. Widths are final here, before any formatting,
//! so wrapping needs no second pass over the contents.
use super::*;

/// Return the end index of every line. Compare hypothetical sizes, since
/// growing or shrinking happens only once a line is complete.
pub(super) fn breaks(items: &[ItemBox<'_>], width: f64, gap: f64) -> Vec<usize> {
    // Fractions that add up to the container must not break on rounding.
    let limit = width + width.abs() * 1e-12;
    let mut ends = Vec::new();
    let mut used = 0.;
    for (index, item) in items.iter().enumerate() {
        let outer = item.extra() + item.main.hypothetical();
        let first = ends.last().map_or(0, |end| *end) == index;
        // One item always fits, however wide. Zero-width items stay on the
        // current line even when it already overflows.
        if !first && used + gap + outer > limit && gap + outer > 0. {
            ends.push(index);
            used = outer;
        } else {
            used += outer + if first { 0. } else { gap };
        }
    }
    ends.push(items.len());
    ends
}
