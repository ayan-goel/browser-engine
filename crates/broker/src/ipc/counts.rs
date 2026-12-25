//! What the launch owner did, for one test build. A process listing can miss
//! a child that lives for a few milliseconds. The owner cannot.
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

static STARTED: AtomicU32 = AtomicU32::new(0);
static GONE: AtomicU32 = AtomicU32::new(0);
static LIVE: AtomicU32 = AtomicU32::new(0);
static MOST: AtomicU32 = AtomicU32::new(0);

pub(super) fn start() {
    STARTED.fetch_add(1, SeqCst);
    MOST.fetch_max(LIVE.fetch_add(1, SeqCst) + 1, SeqCst);
}

/// Call only after a wait returned this child's own status and usage.
pub(super) fn end() {
    LIVE.fetch_sub(1, SeqCst);
    GONE.fetch_add(1, SeqCst);
}

/// Children started, confirmed gone and alive at the same time at most.
pub fn read() -> [u32; 3] {
    [&STARTED, &GONE, &MOST].map(|count| count.load(SeqCst))
}
