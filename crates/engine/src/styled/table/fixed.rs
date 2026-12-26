//! `table-layout: fixed` after CSS 2.2 section 17.5.2.1. Column elements
//! and the first row decide the widths, and no text can widen a column.
use super::*;

impl<'a> Grid<'a> {
    pub(super) fn measure_fixed(
        &mut self,
        input: &Input<'a>,
        tables: &Tables<'a>,
        sizes: &mut atomic::Sizes,
    ) {
        self.declared.constrain(&mut self.columns, self.fixed);
        let mut rows = self.groups.iter().flat_map(|group| &group.rows);
        let first = rows.next().map_or(&[][..], |row| &row.cells);
        for cell in first {
            let count = cell.span.columns as f64;
            let Some(wish) = cell.wish() else { continue };
            // A wide cell shares its width without the gaps it covers.
            let gaps = self.gap[0] * (count - 1.);
            for track in &mut self.columns[cell.span.range()] {
                // Explicit columns win. Two percentage declarations on
                // the same column use the larger share.
                let percent = wish.percent / count;
                if track.fixed || (track.percent > 0. && track.percent >= percent) {
                    continue;
                }
                track.fixed = wish.fixed;
                track.max = if wish.fixed {
                    ((wish.max - gaps) / count).max(0.)
                } else {
                    wish.max / count
                };
                track.percent = percent;
            }
        }
        for track in &mut self.columns {
            track.min = if track.fixed { track.max } else { 0. };
        }
        // Boxes inside the cells still need sizes of their own.
        if input.has_atoms {
            for cell in rows_of(&self.groups) {
                cell.atoms(input, tables, sizes);
            }
        }
    }
}

fn rows_of<'g, 'a>(groups: &'g [Group<'a>]) -> impl Iterator<Item = &'g Cell<'a>> {
    let rows = groups.iter().flat_map(|group| &group.rows);
    rows.flat_map(|row| &row.cells)
}

impl Cell<'_> {
    /// The declared width of a cell in the first row, with its edges.
    fn wish(&self) -> Option<Track> {
        let owner = self.owner?;
        let mut track = Track::default();
        match owner.style.width() {
            Length::Px(_) => {
                let size = (owner.style.width().pixels(Some(0.)), None);
                let content = owner.style.content_size_within(self.border, Some(0.), size);
                let edges = self.inset(owner, 0.);
                track.max = content.0.unwrap_or_default() + edges.left + edges.right;
                track.fixed = true;
            }
            Length::Percent(percent) => {
                track.percent = percent.clamp(0., 100.);
                // A single content-box cell adds its edges to the percentage.
                // Across a span Chrome divides the percentage alone.
                if self.span.columns == 1
                    && owner.style.box_sizing() == crate::css::BoxSizing::ContentBox
                {
                    let edges = self.inset(owner, 0.);
                    track.max = edges.left + edges.right;
                }
            }
            _ => return None,
        }
        Some(track)
    }
}

/// Lengths and percentages are kept, and the other columns share the rest
/// in equal parts. Without any of those the surplus goes to the lengths,
/// else to the percentages, in proportion.
pub(super) fn divide(tracks: &[Track], target: f64) -> Vec<f64> {
    // Normalize overcommitted percentages before adding content-box
    // padding. The result then competes for the space left by lengths.
    let percentage: f64 = tracks.iter().filter(|t| !t.fixed).map(|t| t.percent).sum();
    let share = |t: &Track| t.percent / percentage.max(100.) * target + t.max;
    let mut lengths = 0.;
    let mut parts = 0.;
    let mut free = 0;
    for t in tracks {
        if t.fixed {
            lengths += t.max;
        } else if t.percent > 0. {
            parts += share(t);
        } else {
            free += 1;
        }
    }
    let available = (target - lengths).max(0.);
    let rest = (available - parts).max(0.);
    let width = |t: &Track| {
        if free == 0 && lengths == 0. && parts == 0. {
            // Even explicit zero widths must divide the remaining space.
            return target / tracks.len() as f64;
        }
        if t.fixed {
            if free == 0 && lengths > 0. {
                return t.max + rest * (t.max / lengths);
            }
            return t.max;
        }
        if t.percent == 0. {
            return rest / f64::from(free);
        }
        if parts > available || (free == 0 && lengths == 0.) {
            return available * (share(t) / parts);
        }
        share(t)
    };
    tracks.iter().map(width).collect()
}
