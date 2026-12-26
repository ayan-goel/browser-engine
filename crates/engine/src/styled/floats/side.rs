use std::collections::BTreeMap;
use std::ops::Bound::{Excluded, Unbounded};

// Total ordering keeps malformed geometry out of partial comparisons.
// Existing replay validation remains responsible for rejecting bad bounds.
#[derive(Clone, Copy, Debug)]
struct Y(f64);

impl PartialEq for Y {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Y {}
impl PartialOrd for Y {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Y {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

#[derive(Default)]
pub(super) struct Side(BTreeMap<Y, Option<f64>>);

impl Side {
    pub(super) fn edge(&self, y: f64) -> Option<f64> {
        *self.0.range(..=Y(y)).next_back()?.1
    }

    /// The edge that takes the most room anywhere from `y` to `end`.
    pub(super) fn widest(&self, y: f64, end: f64, most: fn(f64, f64) -> f64) -> Option<f64> {
        let below = self
            .0
            .range((Excluded(Y(y)), Unbounded))
            .take_while(|(at, _)| at.0 < end)
            .filter_map(|(_, edge)| *edge);
        self.edge(y).into_iter().chain(below).reduce(most)
    }

    pub(super) fn next(&self, y: f64) -> f64 {
        self.0
            .range((Excluded(Y(y)), Unbounded))
            .next()
            .map_or(f64::INFINITY, |(k, _)| k.0)
    }

    pub(super) fn cover(&mut self, top: f64, bottom: f64, edge: f64) {
        // Float tops never move backwards. Below the latest top the older
        // edge can only recede, so the new edge hides every intervening
        // transition. Each float adds at most two keys, each removed once.
        let after = self.edge(bottom);
        while let Some((&key, _)) = self.0.range(Y(top)..Y(bottom)).next() {
            self.0.remove(&key);
        }
        self.0.insert(Y(top), Some(edge));
        self.0.insert(Y(bottom), after);
    }
}
