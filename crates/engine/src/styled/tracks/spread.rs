//! Share space among tracks. Every function here is linear apart from one
//! sort, whatever sizes or factors an author chooses.

/// Raise tracks together until each reaches its own capacity. Return the
/// common level and any space left after every capacity is used up.
pub(super) fn level(mut space: f64, capacities: &mut [f64]) -> (f64, f64) {
    capacities.sort_unstable_by(f64::total_cmp);
    let mut open = capacities.len();
    for &capacity in &*capacities {
        // Repeated equal shares with freezing settle at this same level.
        if capacity * open as f64 > space {
            return (space / open as f64, 0.);
        }
        space -= capacity;
        open -= 1;
    }
    (f64::INFINITY, space)
}

/// CSS Grid §12.7.1. Each pair holds a flexible base size and its factor.
/// `space` already excludes gaps and every other track.
pub(super) fn fraction(mut space: f64, mut tracks: Vec<(f64, f64)>) -> f64 {
    let ratio = |&(base, factor): &(f64, f64)| match (base > 0., factor > 0.) {
        (_, true) => base / factor,
        (true, false) => f64::INFINITY,
        (false, false) => 0.,
    };
    tracks.sort_unstable_by(|a, b| ratio(b).total_cmp(&ratio(a)));
    let mut factors: f64 = tracks.iter().map(|t| t.1).sum();
    // A track that would shrink keeps its base. Removing one only lowers
    // the fraction, so the largest ratio always goes first and one walk
    // replaces the specified restarts. Factors below one leave space over.
    for (base, factor) in tracks {
        if space / factors.max(1.) * factor >= base {
            break;
        }
        space -= base;
        factors -= factor;
    }
    (space / factors.max(1.)).max(0.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_match_repeated_equal_shares() {
        assert_eq!(level(10., &mut [f64::INFINITY; 4]), (2.5, 0.));
        assert_eq!(level(10., &mut [1., f64::INFINITY, 2.]), (7., 0.));
        assert_eq!(level(10., &mut [1., 2.]), (f64::INFINITY, 7.));
        assert_eq!(level(f64::INFINITY, &mut [1., 2.]).0, f64::INFINITY);
        assert_eq!(level(4., &mut []), (f64::INFINITY, 4.));
    }

    // Restart literally as specified and compare on generated tracks.
    fn restarts(space: f64, tracks: &[(f64, f64)]) -> f64 {
        let mut fixed = vec![false; tracks.len()];
        loop {
            let used = |keep: bool| {
                let pairs = tracks.iter().zip(&fixed);
                pairs.filter(move |(_, f)| **f == keep).map(|(t, _)| *t)
            };
            let left = space - used(true).map(|t| t.0).sum::<f64>();
            let size = left / used(false).map(|t| t.1).sum::<f64>().max(1.);
            let short = |(t, f): (&(f64, f64), &bool)| !f && size * t.1 < t.0;
            let next: Vec<_> = tracks.iter().zip(&fixed).map(short).collect();
            if !next.contains(&true) {
                return size.max(0.);
            }
            for (fixed, next) in fixed.iter_mut().zip(next) {
                *fixed |= next;
            }
        }
    }

    #[test]
    fn fractions_match_the_specified_restarts() {
        assert_eq!(fraction(100., vec![(0., 0.5)]), 100.);
        assert_eq!(fraction(100., vec![(0., 1.), (0., 3.)]), 25.);
        assert_eq!(fraction(100., vec![(70., 1.), (0., 1.)]), 30.);
        assert_eq!(fraction(10., vec![(70., 1.), (0., 0.)]), 0.);
        let mut seed = 7_u32;
        let mut next = |n: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            f64::from(seed >> 16 & 0x7fff) % f64::from(n)
        };
        for _ in 0..2000 {
            let tracks: Vec<_> = (0..1 + next(6) as usize)
                .map(|_| (next(60), next(9) / 4.))
                .collect();
            let space = next(200);
            let (actual, expected) = (fraction(space, tracks.clone()), restarts(space, &tracks));
            assert!((actual - expected).abs() < 1e-9, "{space} {tracks:?}");
        }
    }
}
