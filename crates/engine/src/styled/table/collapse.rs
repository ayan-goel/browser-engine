//! CSS 2.2 §17.6.2 conflict resolution for solid and absent borders.
use super::*;
use lattice::Lattice;

/// One winning border on a unit edge of the grid. Its line runs between
/// boxes, with the smaller half of an odd width above or to the left.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Stroke {
    pub width: f64,
    pub color: u32,
    pub link: Option<usize>,
}

impl Stroke {
    pub fn lead(self) -> f64 {
        (self.width / 2.).floor()
    }

    pub fn trail(self) -> f64 {
        self.width - self.lead()
    }
}

#[derive(Clone, Copy)]
pub(super) enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Side {
    fn of<T>(self, edges: Edges<T>) -> T {
        match self {
            Self::Top => edges.top,
            Self::Right => edges.right,
            Self::Bottom => edges.bottom,
            Self::Left => edges.left,
        }
    }
}

// Offer candidates from cells outward to the table, and the upper or left
// box first within each kind. A later one must be strictly wider to win.
#[derive(Default)]
pub(super) struct Contest(Option<Stroke>);

impl Contest {
    pub fn offer(&mut self, owner: Option<Owner<'_>>, side: Side) {
        let Some(owner) = owner else { return };
        let width = side.of(owner.style.border_width);
        if width > self.0.map_or(0., |s| s.width) {
            // A hidden winner still reserves its width on the shared line.
            let shown = !owner.style.hidden();
            self.0 = Some(Stroke {
                width,
                color: if shown {
                    side.of(owner.style.border_colors())
                } else {
                    0
                },
                link: owner.link.filter(|_| shown),
            });
        }
    }

    pub fn winner(self) -> Option<Stroke> {
        self.0
    }
}

pub(super) struct Collapsed {
    /// The table's style with only the outer halves as its border.
    pub frame: Computed,
    /// Cell number plus one in row-major order. Zero marks a missing cell.
    pub slots: Vec<u32>,
}

impl Collapsed {
    /// Replace every cell's border with its share of the winning ones.
    /// Return nothing for an empty grid or one the slot budget refuses.
    pub fn build(
        owner: Owner<'_>,
        groups: &mut [Group<'_>],
        declared: &columns::Columns<'_>,
        columns: usize,
        budget: &mut span::Slots,
    ) -> Option<Box<Self>> {
        let rows: usize = groups.iter().map(|g| g.rows.len()).sum();
        // INVARIANT: Charge the dense lattice before allocating it. Missing
        // cells take slots here, so the DOM alone does not bound it.
        let count = rows.checked_mul(columns).filter(|&n| n > 0)?;
        if !budget.take(count) {
            return None;
        }
        let mut slots = vec![0; count];
        let cells = groups.iter().flat_map(|g| &g.rows).enumerate();
        let cells = cells.flat_map(|(row, r)| r.cells.iter().map(move |c| (row, c.span)));
        for (number, (row, span)) in (1..).zip(cells) {
            // The later cell owns an overlapped slot.
            for line in slots.chunks_exact_mut(columns).skip(row).take(span.rows) {
                line[span.range()].fill(number);
            }
        }
        let lattice = Lattice::new(owner, groups, declared, &slots, columns);
        let frame = owner.style.collapsed_frame(lattice.outer());
        let halves = lattice.halves();
        let cells = groups
            .iter_mut()
            .flat_map(|g| &mut g.rows)
            .flat_map(|r| &mut r.cells);
        for (cell, border) in cells.zip(halves) {
            cell.border = border;
        }
        Some(Box::new(Self { frame, slots }))
    }
}
