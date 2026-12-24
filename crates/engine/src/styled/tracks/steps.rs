//! CSS Grid §12.5. Which contributions grow which tracks, and how one
//! item's missing space is divided among the tracks it spans.
use super::{
    demand::Item,
    size::Sizer,
    spread,
    track::{Side, Track},
};

/// One pass of §12.5 over items with the same span.
pub(super) struct Step {
    limits: bool,
    wanted: fn(&Item, bool) -> f64,
    affects: fn(&Track, bool) -> bool,
    // Tracks that take what remains once every limit is reached.
    beyond: fn(&Track) -> bool,
}

// The flag says whether the container itself follows its contents.
pub(super) const BASES: [Step; 4] = [
    Step {
        limits: false,
        wanted: |i, content| {
            if content {
                i.limited(i.minimum)
            } else {
                i.floor
            }
        },
        affects: |t, _| t.min.intrinsic(),
        beyond: |t| t.max.intrinsic(),
    },
    Step {
        limits: false,
        wanted: |i, _| i.minimum,
        affects: |t, _| matches!(t.min, Side::Min | Side::Max),
        beyond: |t| t.max.intrinsic(),
    },
    Step {
        limits: false,
        wanted: |i, _| i.limited(i.preferred),
        affects: |t, content| content && t.min.preferred(),
        beyond: |t| t.max.preferred(),
    },
    Step {
        limits: false,
        wanted: |i, _| i.preferred,
        affects: |t, _| t.min == Side::Max,
        beyond: |t| t.max.preferred(),
    },
];

pub(super) const LIMITS: [Step; 2] = [
    Step {
        limits: true,
        wanted: |i, _| i.minimum,
        affects: |t, _| t.max.intrinsic(),
        beyond: |_| true,
    },
    Step {
        limits: true,
        wanted: |i, _| i.preferred,
        affects: |t, _| t.max.preferred(),
        beyond: |_| true,
    },
];

impl Sizer<'_> {
    pub fn apply(&mut self, items: &[Item], step: &Step, content: bool, planned: &mut [f64]) {
        for item in items {
            let tracks = &self.tracks[item.range.clone()];
            if tracks
                .iter()
                .any(|t| Self::affected(t, item, step, content))
            {
                let gaps = self.gap * (tracks.len() - 1) as f64;
                let size = |t: &Track| if step.limits { t.ceiling() } else { t.base };
                let used = gaps + tracks.iter().map(size).sum::<f64>();
                let extra = (step.wanted)(item, content) - used;
                if extra > 0. {
                    let planned = &mut planned[item.range.clone()];
                    self.distribute(item, step, content, extra, planned);
                }
            }
        }
        // Items of one group see the same sizes. Taking each plan clears it
        // for the next step without a walk over the whole axis.
        for index in items.iter().flat_map(|i| i.range.clone()) {
            let growth = std::mem::take(&mut planned[index]);
            let track = &mut self.tracks[index];
            if !step.limits {
                track.base += growth;
            } else if growth > 0. || !track.limit.is_finite() && (step.affects)(track, content) {
                // The next step may grow a limit that this one made finite.
                track.growable |= !track.limit.is_finite();
                track.limit = track.ceiling() + growth;
            }
        }
    }

    fn affected(track: &Track, item: &Item, step: &Step, content: bool) -> bool {
        (step.affects)(track, content) && (!item.flexible || track.max.flex().is_some())
    }

    /// §12.5.1 for one item.
    fn distribute(
        &self,
        item: &Item,
        step: &Step,
        content: bool,
        mut extra: f64,
        planned: &mut [f64],
    ) {
        let tracks = &self.tracks[item.range.clone()];
        let affected = |t: &Track| Self::affected(t, item, step, content);
        if item.flexible {
            // Flexible tracks have no limit. Share by factor if any is set.
            let chosen = tracks.iter().filter(|t| affected(t));
            let factors: f64 = chosen.clone().filter_map(|t| t.max.flex()).sum();
            let count = chosen.count() as f64;
            for (track, planned) in tracks.iter().zip(planned) {
                if affected(track) {
                    let factor = track.max.flex().unwrap_or(0.);
                    let share = if factors > 0. {
                        factor / factors
                    } else {
                        1. / count
                    };
                    *planned = planned.max(extra * share);
                }
            }
            return;
        }
        let room = |track: &Track| match step.limits {
            true if track.growable || !track.limit.is_finite() => f64::INFINITY,
            true => 0.,
            false => track.limit - track.base,
        };
        let mut growth = vec![0.; tracks.len()];
        // Spill into the other tracks before breaking a limit, but only for
        // bases. A growth limit has no larger limit of its own.
        for chosen in [true, false] {
            if !chosen && step.limits {
                break;
            }
            let picked = || tracks.iter().map(|t| affected(t) == chosen);
            let mut rooms: Vec<_> = tracks
                .iter()
                .zip(picked())
                .filter(|(_, picked)| *picked)
                .map(|(t, _)| room(t))
                .collect();
            let (level, rest) = spread::level(extra, &mut rooms);
            extra = rest;
            for ((track, picked), growth) in tracks.iter().zip(picked()).zip(&mut growth) {
                if picked {
                    *growth = room(track).min(level);
                }
            }
        }
        if extra > 0. {
            let narrow = tracks.iter().any(|t| affected(t) && (step.beyond)(t));
            let takes = |t: &Track| affected(t) && (!narrow || (step.beyond)(t));
            let share = extra / tracks.iter().filter(|t| takes(t)).count() as f64;
            for (track, growth) in tracks.iter().zip(&mut growth) {
                if takes(track) {
                    *growth += share;
                }
            }
        }
        for (planned, growth) in planned.iter_mut().zip(growth) {
            *planned = planned.max(growth);
        }
    }
}
