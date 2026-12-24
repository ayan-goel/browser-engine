//! Expand one axis of a grid and turn its sized tracks into positions.
use super::{demand::Space, size::Sizer, track::Track};
use crate::css::{Bounds, Breadth, Content, Direction, MAX_TRACKS, Repeat, Tracks};
use crate::styled::{flex::Spacing, table::Slots};
use std::ops::Range;

/// The container's content size along the axis.
#[derive(Clone, Copy)]
pub(super) struct Room {
    pub size: Option<f64>,
    pub limits: Bounds,
    pub gap: f64,
}

impl Room {
    pub fn space(&self) -> Space {
        self.size
            .map_or(Space::Content(self.limits), Space::Definite)
    }
}

/// Explicit tracks of one axis, with repetitions counted but not stored.
pub(super) struct Template<'a> {
    list: Option<&'a Tracks>,
    // How often an automatic repetition runs.
    fill: usize,
    pub count: usize,
}

impl<'a> Template<'a> {
    pub fn new(list: Option<&'a Tracks>, room: &Room, budget: &mut Slots) -> Self {
        let none = Self {
            list: None,
            fill: 0,
            count: 0,
        };
        let Some(tracks) = list else {
            return none;
        };
        let fill = repetitions(tracks, room);
        let count = tracks.runs().iter().map(|(range, repeat)| {
            range.len()
                * match repeat {
                    Repeat::Count(n) => usize::from(*n),
                    _ => fill,
                }
        });
        let count = count.sum();
        // INVARIANT: Charge every track before any axis stores it. A refused
        // list falls back to implicit tracks and leaves the remainder.
        if !budget.take(count) {
            return none;
        }
        Self { list, fill, count }
    }

    /// Build the axis around this list. `total` includes implicit tracks.
    pub fn tracks(
        &self,
        auto: Option<&Tracks>,
        before: usize,
        total: usize,
        basis: Option<f64>,
        used: impl Iterator<Item = Range<usize>>,
    ) -> Vec<Track> {
        let mut axis = Vec::with_capacity(total);
        // Implicit sizes repeat outward from both ends of the explicit part.
        let implicit =
            |index: usize| auto.map_or([Breadth::Auto; 2], |list| list.track(index % list.len()));
        for distance in (0..before).rev() {
            let last = auto.map_or(1, Tracks::len) - 1;
            axis.push(Track::new(implicit(last - distance % (last + 1)), basis));
        }
        let mut fitted = 0..0;
        for (range, repeat) in self.list.iter().flat_map(|list| list.runs()) {
            let count = match repeat {
                Repeat::Count(n) => usize::from(*n),
                _ => self.fill,
            };
            let start = axis.len();
            for index in (0..count).flat_map(|_| range.clone()) {
                let source = self.list.unwrap().track(index);
                axis.push(Track::new(source, basis));
            }
            if *repeat == Repeat::Fit {
                fitted = start..axis.len();
            }
        }
        for index in 0..total - axis.len() {
            axis.push(Track::new(implicit(index), basis));
        }
        if !fitted.is_empty() {
            let mut empty = vec![true; axis.len()];
            for range in used {
                empty[range].fill(false);
            }
            for index in fitted.filter(|&i| empty[i]) {
                axis[index].collapse();
            }
        }
        axis
    }
}

/// CSS Grid §7.2.3.2. The parser guarantees a definite side on every track.
fn repetitions(tracks: &Tracks, room: &Room) -> usize {
    let mut fixed = 0.;
    let mut others = 0;
    let mut block = None;
    for (range, repeat) in tracks.runs() {
        let sizes = range.clone().map(|index| {
            let [min, max] = tracks.track(index).map(|side| side.pixels(room.size));
            // An indefinite percentage counts as nothing here.
            max.map_or(min, |max| Some(max.max(min.unwrap_or(0.))))
                .unwrap_or(0.)
        });
        match repeat {
            Repeat::Count(n) => {
                fixed += sizes.sum::<f64>() * f64::from(*n);
                others += range.len() * usize::from(*n);
            }
            // Zero-sized tracks would otherwise repeat without end.
            _ => block = Some((sizes.map(|size| size.max(1.)).sum::<f64>(), range.len())),
        }
    }
    let Some((size, len)) = block else {
        return 0;
    };
    let most = ((MAX_TRACKS - others) / len) as f64;
    let count = |space: f64| {
        let step = size + room.gap * len as f64;
        (space - fixed + room.gap - room.gap * others as f64) / step
    };
    let limit = room
        .size
        .or(Some(room.limits.max).filter(|m| m.is_finite()));
    // A relative tolerance keeps equal fractions of the container together.
    let count = if let Some(limit) = limit {
        (count(limit) * (1. + 1e-12)).floor()
    } else if room.limits.min > 0. {
        (count(room.limits.min) * (1. - 1e-12)).ceil()
    } else {
        1.
    };
    count.clamp(1., most) as usize
}

/// Used position of every track relative to the container's content box.
pub(super) struct Edges(Vec<Range<f64>>);

impl Edges {
    pub fn new(tracks: &[Track], used: f64, gap: f64, content: Content) -> Self {
        let open = tracks.iter().filter(|t| !t.collapsed).count();
        let gaps = gap * open.saturating_sub(1) as f64;
        let mut free = used - gaps - tracks.iter().map(|t| t.base).sum::<f64>();
        // Rounding after a full distribution must not nudge the tracks.
        if free.abs() <= used.abs() * 1e-12 {
            free = 0.;
        }
        let spacing = Spacing::new(content, free, open, Direction::Row);
        let mut cursor = spacing.start;
        let mut separate = false;
        let edges = tracks.iter().map(|track| {
            // A collapsed track gives up its gap with its size.
            if !track.collapsed && std::mem::replace(&mut separate, true) {
                cursor += gap + spacing.between;
            }
            let start = cursor;
            cursor += track.base;
            start..cursor
        });
        Self(edges.collect())
    }

    pub fn area(&self, range: &Range<usize>) -> Range<f64> {
        self.0[range.start].start..self.0[range.end - 1].end
    }
}

pub(super) fn sizer(tracks: &mut [Track], gap: f64, content: Content) -> Sizer<'_> {
    Sizer {
        tracks,
        gap,
        stretch: content == Content::Normal,
    }
}

pub(super) fn has_percent(tracks: &[Track]) -> bool {
    tracks.iter().any(Track::cyclic)
}

/// Whether every track in the range ignores its contents.
pub(super) fn independent(tracks: &[Track], definite: bool) -> bool {
    tracks.iter().all(|t| t.independent(definite))
}
