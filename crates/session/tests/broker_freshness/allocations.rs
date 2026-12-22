use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

#[global_allocator]
static TRACKER: Tracker = Tracker;

struct Tracker;

thread_local! {
    // Count only the synchronous call on this test's thread. Constant,
    // drop-free storage keeps the allocator free of recursive allocations.
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: System handles every allocation and its matching deallocation.
// Default zeroing and reallocation also go through this allocator.
unsafe impl GlobalAlloc for Tracker {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.with(|count| count.set(count.get().saturating_add(1)));
        // SAFETY: The caller's nonzero layout passes through unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: The pointer came from System with this same layout.
        unsafe { System.dealloc(ptr, layout) }
    }
}

pub fn measure(call: impl FnOnce() -> i32) -> (i32, usize) {
    COUNT.set(0);
    let status = call();
    (status, COUNT.get())
}
