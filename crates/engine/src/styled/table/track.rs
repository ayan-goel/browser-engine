//! What each column asks for and what it gets, after CSS Tables 3 section
//! 4 where browsers agree with it. Percentages come first, then declared
//! widths, then content.

/// Every width includes the padding and borders of the widest cell.
#[derive(Clone, Copy, Default)]
pub(in crate::styled) struct Track {
    /// The longest word. No column gets less.
    pub min: f64,
    /// The declared width, or all content on one line.
    pub max: f64,
    /// A length was declared, so surplus goes to other columns first.
    pub fixed: bool,
    /// A zero share of a spanning percentage still makes the column
    /// ineligible for flexible surplus in automatic layout.
    pub has_percent: bool,
    /// Share of the table, 0 to 100.
    pub percent: f64,
}

impl Track {
    pub fn set_percent(&mut self, percent: f64) {
        self.has_percent = true;
        self.percent = percent.clamp(0., 100.);
    }

    /// Take in one more cell of the same column. A declared width stays,
    /// even beside a cell whose text would like more.
    pub fn meet(&mut self, cell: Self) {
        self.min = self.min.max(cell.min);
        self.max = match (self.fixed, cell.fixed) {
            (true, false) => self.max,
            (false, true) => cell.max,
            _ => self.max.max(cell.max),
        }
        .max(self.min);
        self.fixed |= cell.fixed;
        self.has_percent |= cell.has_percent;
        self.percent = self.percent.max(cell.percent);
    }
}

/// Later percentages count only up to a total of 100.
pub(super) fn cap(tracks: &mut [Track]) {
    let mut rest = 100.;
    for track in tracks {
        track.percent = track.percent.min(rest);
        rest -= track.percent;
    }
}

/// Smallest width at which every percentage column holds its content and
/// leaves the others theirs.
pub(super) fn wish(tracks: &[Track]) -> f64 {
    let total: f64 = tracks.iter().map(|t| t.percent).sum();
    let other: f64 = tracks
        .iter()
        .filter(|t| t.percent == 0.)
        .map(|t| t.max)
        .sum();
    let share = |part: f64, percent: f64| {
        if part > 0. && percent <= 0. {
            f64::INFINITY
        } else {
            part / percent * 100.
        }
    };
    let alone = tracks
        .iter()
        .filter(|t| t.percent > 0.)
        .map(|t| share(t.max, t.percent));
    let rest = (other > 0.).then(|| share(other, 100. - total));
    let sum = tracks.iter().map(|t| t.max).sum();
    alone.chain(rest).fold(sum, f64::max)
}

fn base(track: &Track, target: f64) -> f64 {
    (track.percent / 100. * target).max(track.min)
}

/// Divide a definite width. The result adds up to `target` unless the
/// smallest widths already need more.
pub(super) fn divide(tracks: &[Track], target: f64) -> Vec<f64> {
    // Four settings, each at least as wide as the one before in every
    // column. The used widths lie between the two around the target.
    let step = |level: usize, track: &Track| match level {
        0 => track.min,
        _ if track.has_percent => base(track, target),
        2 if track.fixed => track.max,
        3 => track.max,
        _ => track.min,
    };
    let total = |level| tracks.iter().map(|t| step(level, t)).sum::<f64>();
    let mut below = total(0);
    for level in 1..=3 {
        let above = total(level);
        if target < above {
            let part = ((target - below) / (above - below)).clamp(0., 1.);
            return tracks
                .iter()
                .map(|t| {
                    let from = step(level - 1, t);
                    from + (step(level, t) - from) * part
                })
                .collect();
        }
        below = above;
    }
    // Surplus goes to flexible columns by their content, then to declared
    // lengths, then to percentages.
    let weigh = |weight: &dyn Fn(&Track) -> f64| {
        let weights: Vec<_> = tracks.iter().map(weight).collect();
        let sum: f64 = weights.iter().sum();
        (sum > 0.).then_some((weights, sum))
    };
    let plain = |t: &Track| !t.has_percent && !t.fixed;
    let (weights, sum) = weigh(&|t| if plain(t) { t.max } else { 0. })
        .or_else(|| weigh(&|t| f64::from(plain(t))))
        .or_else(|| weigh(&|t| if !t.has_percent { t.max } else { 0. }))
        .or_else(|| weigh(&|t| t.percent))
        .unwrap_or_else(|| (vec![1.; tracks.len()], tracks.len().max(1) as f64));
    let surplus = (target - below).max(0.);
    tracks
        .iter()
        .zip(weights)
        .map(|(t, weight)| step(3, t) + surplus * (weight / sum))
        .collect()
}

/// An unsized column takes the span's flexible surplus first. When
/// only lengths and percentages remain, a wrapping span can grow its
/// percentage columns before resolving the table's final width.
pub(super) fn preferred(tracks: &[Track], target: f64, definite: bool) -> Vec<f64> {
    if definite
        || tracks.iter().any(|t| !t.fixed && !t.has_percent)
        || !tracks.iter().any(|t| t.has_percent)
    {
        return divide(tracks, target);
    }
    let mut natural = tracks.to_vec();
    for track in natural.iter_mut().filter(|t| t.has_percent) {
        track.has_percent = false;
        track.percent = 0.;
        track.fixed = false;
    }
    divide(&natural, target)
}
