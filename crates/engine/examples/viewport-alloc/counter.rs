use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

#[cfg(test)]
mod tests;

#[global_allocator]
static TRACKER: Tracker = Tracker;

struct Tracker;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub calls: usize,
    pub bytes: usize,
}

thread_local! {
    // The engine stages are synchronous. Constant, drop-free storage avoids
    // allocator recursion and excludes unrelated threads in the test harness.
    static ACTIVE: Cell<Option<Counts>> = const { Cell::new(None) };
}

fn charge(bytes: usize) {
    // Allocator methods must never unwind. Reserve MAX as a failure marker
    // and report it outside the hook. Ignore calls after thread teardown.
    let _ = ACTIVE.try_with(|slot| {
        if let Some(mut counts) = slot.get() {
            counts.calls = counts.calls.saturating_add(1);
            counts.bytes = counts.bytes.saturating_add(bytes);
            slot.set(Some(counts));
        }
    });
}

// SAFETY: System owns all blocks. Forward each operation directly without
// touching the data or retaining addresses, including on allocation failure.
unsafe impl GlobalAlloc for Tracker {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        charge(layout.size());
        // SAFETY: The caller supplies a valid nonzero layout.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        charge(layout.size());
        // SAFETY: System zeroes the same nonzero layout supplied by the caller.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // Charge the full request even for a shrink or an in-place resize.
        charge(new_size);
        // SAFETY: The caller owns a live System block with this layout and
        // supplies a valid nonzero replacement size at the same alignment.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: The caller returns a live System block with its exact layout.
        unsafe { System.dealloc(ptr, layout) }
    }
}

struct Interval;

impl Drop for Interval {
    fn drop(&mut self) {
        // A failed stage must also disarm the counter during unwinding.
        ACTIVE.set(None);
    }
}

pub fn measure<T>(work: impl FnOnce() -> T) -> (T, Counts) {
    assert!(ACTIVE.get().is_none(), "nested allocation measurement");
    ACTIVE.set(Some(Counts::default()));
    let interval = Interval;
    let result = work();
    let counts = ACTIVE.get().unwrap();
    drop(interval);
    assert!(
        counts.calls < usize::MAX && counts.bytes < usize::MAX,
        "counter overflow"
    );
    (result, counts)
}
