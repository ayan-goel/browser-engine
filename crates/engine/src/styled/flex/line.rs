//! Resolve flexible lengths for one line, independent of axis and boxes.
//! Limits enter only through `minimum` and `maximum`.

/// Content sizes along the main axis. Factors are finite and nonnegative.
#[derive(Clone, Copy, Debug)]
pub(super) struct Flexible {
    pub base: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub grow: f64,
    pub shrink: f64,
    pub used: f64,
    frozen: bool,
}

// Each pass freezes every item on the violating side, so real lines settle
// in a few. The cap keeps crafted limits linear in the item count. Past it
// the clamped sizes stand and any remainder is left to alignment.
const MAX_PASSES: usize = 64;

impl Flexible {
    pub fn new(base: f64, minimum: f64, maximum: f64) -> Self {
        Self {
            base,
            minimum,
            maximum,
            grow: 0.,
            shrink: 1.,
            used: 0.,
            frozen: false,
        }
    }

    // A minimum wins over a smaller maximum.
    pub fn clamp(&self, size: f64) -> f64 {
        size.min(self.maximum).max(self.minimum)
    }

    pub fn hypothetical(&self) -> f64 {
        self.clamp(self.base)
    }

    // Shrinking weighs items by base size, so small ones keep some width.
    fn weight(&self, growing: bool) -> f64 {
        if growing {
            self.grow
        } else {
            (self.shrink * self.base).min(f64::MAX)
        }
    }

    fn factor(&self, growing: bool) -> f64 {
        if growing { self.grow } else { self.shrink }
    }
}

impl AsMut<Flexible> for Flexible {
    fn as_mut(&mut self) -> &mut Flexible {
        self
    }
}

/// CSS Flexbox §9.7. `space` excludes gaps, margins, borders and padding.
pub(super) fn resolve<T: AsMut<Flexible>>(items: &mut [T], space: f64) {
    let mut total = 0.;
    for item in items.iter_mut() {
        let item = item.as_mut();
        item.used = item.hypothetical();
        total += item.used;
    }
    if !(total.is_finite() && space.is_finite()) {
        return;
    }
    let growing = total < space;
    let mut initial = space;
    for item in items.iter_mut() {
        let item = item.as_mut();
        item.frozen = item.factor(growing) == 0.
            || (growing && item.base > item.used)
            || (!growing && item.base < item.used);
        initial -= if item.frozen { item.used } else { item.base };
    }
    for _ in 0..MAX_PASSES {
        let (mut free, mut factors, mut weights) = (space, 0., 0.);
        let mut open = false;
        for item in items.iter_mut() {
            let item = item.as_mut();
            if item.frozen {
                free -= item.used;
            } else {
                open = true;
                free -= item.base;
                factors += item.factor(growing);
                weights += item.weight(growing);
            }
        }
        if !open {
            return;
        }
        // Factors below one claim only that fraction of the original space.
        if factors < 1. && (initial * factors).abs() < free.abs() {
            free = initial * factors;
        }
        let mut violation = 0.;
        for item in items.iter_mut() {
            let item = item.as_mut();
            if !item.frozen {
                let target = item.target(free, weights, growing);
                item.used = item.clamp(target);
                violation += item.used - target;
            }
        }
        if violation == 0. {
            return;
        }
        for item in items.iter_mut() {
            let item = item.as_mut();
            if !item.frozen {
                let change = item.used - item.target(free, weights, growing);
                item.frozen = change * violation > 0.;
            }
        }
    }
}

impl Flexible {
    fn target(&self, free: f64, weights: f64, growing: bool) -> f64 {
        if weights > 0. {
            self.base + free * (self.weight(growing) / weights)
        } else {
            self.base
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(items: &[(f64, f64, f64, f64, f64)], space: f64) -> Vec<f64> {
        let mut line: Vec<_> = items
            .iter()
            .map(|&(base, minimum, maximum, grow, shrink)| Flexible {
                grow,
                shrink,
                ..Flexible::new(base, minimum, maximum)
            })
            .collect();
        resolve(&mut line, space);
        line.iter().map(|i| i.used).collect()
    }

    const MAX: f64 = f64::INFINITY;

    #[test]
    fn limits_freeze_on_the_side_with_the_larger_violation() {
        // The floor claims 60 first. The rest then splits evenly.
        let floor = [
            (0., 60., MAX, 1., 1.),
            (0., 0., MAX, 1., 1.),
            (0., 0., MAX, 1., 1.),
        ];
        assert_eq!(sizes(&floor, 100.), [60., 20., 20.]);
        let ceiling = [
            (0., 0., 10., 1., 1.),
            (0., 0., MAX, 1., 1.),
            (0., 0., MAX, 2., 1.),
        ];
        assert_eq!(sizes(&ceiling, 100.), [10., 30., 60.]);
        // Shrinking releases a ceiling only below its own limit.
        let mixed = [(100., 0., 30., 0., 1.), (100., 80., MAX, 0., 1.)];
        assert_eq!(sizes(&mixed, 100.), [20., 80.]);
        assert_eq!(sizes(&[(10., 50., 20., 1., 1.)], 100.), [50.]);
    }

    #[test]
    fn fractional_factors_leave_part_of_the_space() {
        assert_eq!(sizes(&[(0., 0., MAX, 0.25, 1.); 2], 100.), [25., 25.]);
        assert_eq!(sizes(&[(100., 0., MAX, 0., 0.25); 2], 100.), [75., 75.]);
        assert_eq!(sizes(&[(0., 0., MAX, 0., 1.)], 100.), [0.]);
        let huge = sizes(&[(1., 0., MAX, f64::MAX, f64::MAX); 2], 100.);
        assert!(huge.iter().all(|v| v.is_finite()));
        assert_eq!(
            sizes(&[(f64::MAX, 0., MAX, 1., 1.); 2], 100.),
            [f64::MAX; 2]
        );
    }

    #[test]
    fn many_distinct_floors_settle_exactly_within_the_pass_limit() {
        let items: Vec<_> = (0..4096)
            .map(|i| (100., f64::from(i * 37 % 101), MAX, 0., 1.))
            .collect();
        let used = sizes(&items, 4096. * 60.);
        assert!((used.iter().sum::<f64>() - 4096. * 60.).abs() < 1e-6);
        let free = used.iter().zip(&items).filter(|(u, i)| **u > i.1);
        let common: Vec<_> = free.map(|(u, _)| *u).collect();
        assert!(common.windows(2).all(|p| p[0] == p[1]));
    }
}
