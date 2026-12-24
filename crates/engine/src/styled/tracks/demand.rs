//! What each item asks of the tracks it spans, on either axis.
use super::track::{Side, Track};
use crate::css::Bounds;
use std::ops::Range;

/// The smallest outer size an item accepts, before looking at its tracks.
#[derive(Clone, Copy, Debug)]
pub(super) enum Floor {
    Fixed(f64),
    /// An automatic minimum with the item's edges, which always remain.
    Content(f64),
}

/// Outer size contributions of one item along the axis.
#[derive(Clone, Debug)]
pub(super) struct Demand {
    pub range: Range<usize>,
    pub floor: Floor,
    pub minimum: f64,
    pub preferred: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Space {
    Definite(f64),
    /// Measure the smallest container without overflow.
    Minimum,
    /// Follow the contents within the container's own limits.
    Content(Bounds),
}

/// Contributions after the floor meets the spanned tracks.
pub(super) struct Item {
    pub range: Range<usize>,
    pub flexible: bool,
    pub floor: f64,
    pub minimum: f64,
    pub preferred: f64,
    // Every spanned maximum is fixed, so contributions stop at their sum.
    cap: f64,
}

impl Item {
    pub fn new(demand: &Demand, tracks: &[Track], gap: f64) -> Self {
        let spanned = &tracks[demand.range.clone()];
        let flexible = spanned.iter().any(|t| t.max.flex().is_some());
        let gaps = gap * (spanned.len() - 1) as f64;
        let cap = spanned.iter().try_fold(gaps, |sum, track| match track.max {
            Side::Fixed(max) => Some(sum + max),
            _ => None,
        });
        let cap = cap.unwrap_or(f64::INFINITY);
        let floor = match demand.floor {
            Floor::Fixed(size) => size,
            // §6.6. Content holds an automatic minimum only over an auto
            // track, and never across several with a flexible one.
            Floor::Content(edges) => {
                let automatic = spanned.iter().any(|t| t.min == Side::Auto);
                if automatic && !(flexible && spanned.len() > 1) {
                    demand.minimum.min(cap).max(edges)
                } else {
                    edges
                }
            }
        };
        Self {
            range: demand.range.clone(),
            flexible,
            floor,
            minimum: demand.minimum,
            preferred: demand.preferred,
            cap,
        }
    }

    pub fn limited(&self, size: f64) -> f64 {
        size.min(self.cap).max(self.floor)
    }
}
