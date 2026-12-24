//! CSS Grid §12.3. Size the tracks of one axis from item contributions,
//! independent of boxes, so columns and rows share the same steps.
use super::{
    demand::{Demand, Item, Space},
    spread,
    steps::{BASES, LIMITS},
    track::{Side, Track},
};
use std::ops::Range;

pub(super) struct Sizer<'a> {
    pub tracks: &'a mut [Track],
    pub gap: f64,
    /// Stretch automatic tracks over space that nothing else claims.
    pub stretch: bool,
}

impl Sizer<'_> {
    /// Size every track and return the used length of the whole axis.
    pub fn run(&mut self, demands: &[Demand], space: Space) -> f64 {
        for track in &mut *self.tracks {
            track.base = match track.min {
                Side::Fixed(size) => size,
                _ => 0.,
            };
            track.limit = match track.max {
                Side::Fixed(size) => size.max(track.base),
                _ => f64::INFINITY,
            };
        }
        let mut items: Vec<_> = demands
            .iter()
            .map(|d| Item::new(d, self.tracks, self.gap))
            .collect();
        // Items over flexible tracks come last and all together.
        items.sort_by_key(|i| {
            if i.flexible {
                usize::MAX
            } else {
                i.range.len()
            }
        });
        // Layout under an automatic height follows its contents in full.
        // Only the preferred pass may use preferred contributions.
        let content = matches!(space, Space::Content(_));
        let constrained = content || matches!(space, Space::Minimum);
        let mut planned = vec![0.; self.tracks.len()];
        for group in items.chunk_by(|a, b| {
            a.flexible == b.flexible && (a.flexible || a.range.len() == b.range.len())
        }) {
            for (index, step) in BASES.iter().enumerate() {
                let flag = if index == 0 { constrained } else { content };
                self.apply(group, step, flag, &mut planned);
            }
            for track in group.iter().flat_map(|i| i.range.clone()) {
                let track = &mut self.tracks[track];
                track.limit = track.limit.max(track.base);
            }
            if !group[0].flexible {
                for step in &LIMITS {
                    self.apply(group, step, content, &mut planned);
                }
                for track in group.iter().flat_map(|i| i.range.clone()) {
                    self.tracks[track].growable = false;
                }
            }
        }
        for track in &mut *self.tracks {
            track.limit = track.ceiling();
        }
        self.maximize(space);
        self.expand(&items, space);
        self.fill(space)
    }

    fn total(&self) -> f64 {
        let open = self.tracks.iter().filter(|t| !t.collapsed).count();
        let gaps = self.gap * open.saturating_sub(1) as f64;
        gaps + self.tracks.iter().map(|t| t.base).sum::<f64>()
    }

    fn maximize(&mut self, space: Space) {
        let free = match space {
            Space::Definite(size) => size - self.total(),
            Space::Minimum => 0.,
            Space::Content(limits) => limits.max - self.total(),
        };
        if free > 0. {
            let mut rooms: Vec<_> = self.tracks.iter().map(|t| t.limit - t.base).collect();
            let (level, _) = spread::level(free, &mut rooms);
            for track in &mut *self.tracks {
                track.base += (track.limit - track.base).min(level);
            }
        }
    }

    fn fraction(&self, range: Range<usize>, space: f64) -> f64 {
        let tracks = &self.tracks[range];
        let mut left = space;
        let mut flexible = Vec::new();
        let mut open = 0;
        for track in tracks {
            open += usize::from(!track.collapsed);
            match track.max.flex() {
                Some(factor) => flexible.push((track.base, factor)),
                None => left -= track.base,
            }
        }
        left -= self.gap * open.saturating_sub(1_usize) as f64;
        spread::fraction(left, flexible)
    }

    /// §12.7. Give flexible tracks their share of the remaining space.
    fn expand(&mut self, items: &[Item], space: Space) {
        if self.tracks.iter().all(|t| t.max.flex().is_none()) {
            return;
        }
        let all = 0..self.tracks.len();
        let size = match space {
            Space::Minimum => return,
            Space::Definite(size) => self.fraction(all, size),
            Space::Content(limits) => {
                let tracks = self.tracks.iter();
                let bases = tracks.filter_map(|t| Some(t.base / t.max.flex()?.max(1.)));
                let items = items.iter().filter(|i| i.flexible);
                let needs = items.map(|i| self.fraction(i.range.clone(), i.preferred));
                let size = bases.chain(needs).fold(0., f64::max);
                let grown = |t: &Track| t.base.max(t.max.flex().unwrap_or(0.) * size);
                let growth: f64 = self.tracks.iter().map(|t| grown(t) - t.base).sum();
                let total = self.total() + growth;
                let used = limits.fit(total);
                if used == total {
                    size
                } else {
                    self.fraction(all, used)
                }
            }
        };
        for track in &mut *self.tracks {
            if let Some(factor) = track.max.flex() {
                track.base = track.base.max(factor * size);
            }
        }
    }

    /// §12.8. Return the axis length after stretching automatic tracks.
    fn fill(&mut self, space: Space) -> f64 {
        let total = self.total();
        let used = match space {
            Space::Definite(size) => size,
            Space::Minimum => total,
            Space::Content(limits) => limits.fit(total),
        };
        let count = self.tracks.iter().filter(|t| t.max == Side::Auto).count();
        if self.stretch && count > 0 && used > total {
            let share = (used - total) / count as f64;
            for track in self.tracks.iter_mut().filter(|t| t.max == Side::Auto) {
                track.base += share;
            }
        }
        used
    }
}
