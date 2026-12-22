#![forbid(unsafe_code)]
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// A shared source of rising numbers. Give every tab in a process the same
/// document counter, and every tab on a launcher connection that
/// connection's operation counter.
#[derive(Clone, Default)]
pub struct Counter(Arc<AtomicU64>);

impl Counter {
    /// Continue after a number that has already been used.
    pub fn after(last: u64) -> Self {
        Self(Arc::new(AtomicU64::new(last)))
    }

    /// INVARIANT: no number is issued twice, so a late reply names nothing.
    /// Exhaustion refuses the work. Wrapping would revive old replies.
    pub fn allocate(&self) -> Option<u64> {
        // Only uniqueness matters. No other memory depends on this value.
        self.0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .ok()
            .map(|last| last + 1)
    }
}
