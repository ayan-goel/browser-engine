//! Free lists by size class in front of the standard allocator.
//!
//! Documentation pages repeatedly allocate small strings and lists. Reuse
//! their blocks within the single request to avoid interpreting the system
//! allocator on each call. Chunks stay charged against linear memory until
//! the host discards this store, even after their last live block is freed.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr;

const STEP: usize = 16;
const CLASSES: usize = 32;
const LARGEST: usize = STEP * CLASSES;
const CHUNK: usize = 64 * 1024;

pub struct Classes {
    free: [Cell<*mut u8>; CLASSES],
    next: Cell<*mut u8>,
    left: Cell<usize>,
}

#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
compile_error!("The guest allocator requires unshared, single-threaded memory");

#[cfg(target_arch = "wasm32")]
// SAFETY: Only the single-threaded guest installs this allocator. Wasmi
// rejects imports and shared memory, so no callback can reenter it.
unsafe impl Sync for Classes {}

/// The class of a block, or None when the standard allocator owns it. Both
/// allocation and release derive it from the same layout.
fn class(size: usize, align: usize) -> Option<usize> {
    (align <= STEP && (1..=LARGEST).contains(&size)).then(|| (size - 1) / STEP)
}

impl Classes {
    pub const fn new() -> Self {
        Self {
            free: [const { Cell::new(ptr::null_mut()) }; CLASSES],
            next: Cell::new(ptr::null_mut()),
            left: Cell::new(0),
        }
    }

    #[cold]
    #[inline(never)]
    fn refill(&self) -> bool {
        // SAFETY: The layout is nonzero with a valid alignment. The chunk is
        // never returned. The tail of the previous chunk stays unused.
        let chunk = unsafe { System.alloc(Layout::from_size_align_unchecked(CHUNK, STEP)) };
        if chunk.is_null() {
            return false;
        }
        self.next.set(chunk);
        self.left.set(CHUNK);
        true
    }
}

// SAFETY: Each class block is at least as large and aligned as its layout.
// A block is either in use or on one free list, never both.
unsafe impl GlobalAlloc for Classes {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let Some(index) = class(layout.size(), layout.align()) else {
            // SAFETY: The caller supplies a valid layout for this block.
            return unsafe { System.alloc(layout) };
        };
        let block = self.free[index].get();
        if !block.is_null() {
            // SAFETY: A free block is at least STEP bytes and STEP aligned.
            // Release stored the next link there and nobody else owns it.
            self.free[index].set(unsafe { block.cast::<*mut u8>().read() });
            return block;
        }
        let size = (index + 1) * STEP;
        if self.left.get() < size && !self.refill() {
            return ptr::null_mut();
        }
        let block = self.next.get();
        // SAFETY: The chunk still holds size bytes from this position.
        self.next.set(unsafe { block.add(size) });
        self.left.set(self.left.get() - size);
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        match class(layout.size(), layout.align()) {
            Some(index) => {
                // SAFETY: The caller gives up a block of this class, which
                // has room and alignment for one link.
                unsafe { block.cast::<*mut u8>().write(self.free[index].get()) };
                self.free[index].set(block);
            }
            // SAFETY: The same layout chose the standard allocator before.
            None => unsafe { System.dealloc(block, layout) },
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if class(layout.size(), layout.align()).is_none() {
            // Large fresh pages are already zero. Do not clear them twice.
            // SAFETY: The caller supplies a valid layout for this block.
            return unsafe { System.alloc_zeroed(layout) };
        }
        // SAFETY: The block has at least the requested size when non-null.
        unsafe {
            let block = self.alloc(layout);
            if !block.is_null() {
                block.write_bytes(0, layout.size());
            }
            block
        }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let old = class(layout.size(), layout.align());
        let new = class(size, layout.align());
        if old.is_some() && old == new {
            return block;
        }
        if old.is_none() && new.is_none() {
            // SAFETY: Both sizes belong to the standard allocator.
            return unsafe { System.realloc(block, layout, size) };
        }
        // SAFETY: The caller guarantees a valid new size. Copy only bytes
        // that both blocks hold and release the old one after success.
        unsafe {
            let target = self.alloc(Layout::from_size_align_unchecked(size, layout.align()));
            if !target.is_null() {
                ptr::copy_nonoverlapping(block, target, layout.size().min(size));
                self.dealloc(block, layout);
            }
            target
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(size: usize, align: usize) -> Layout {
        Layout::from_size_align(size, align).unwrap()
    }

    #[test]
    fn live_blocks_stay_aligned_distinct_and_intact() {
        let heap = Classes::new();
        let mut live: Vec<(*mut u8, Layout, u8)> = Vec::new();
        // Release every third block in a varied order to mix fresh blocks,
        // reused blocks and the standard allocator in the same run.
        for n in 0..6000usize {
            let layout = layout(1 + n * 37 % 700, 1 << (n % 6));
            // SAFETY: Each layout is nonzero. Writes stay inside live blocks
            // and every block is released once with its own layout.
            unsafe {
                let block = heap.alloc(layout);
                assert!(!block.is_null() && block.addr().is_multiple_of(layout.align()));
                block.write_bytes(n as u8, layout.size());
                live.push((block, layout, n as u8));
                if n % 3 == 0 {
                    let (block, layout, fill) = live.swap_remove(n * 13 % live.len());
                    let bytes = std::slice::from_raw_parts(block, layout.size());
                    assert!(bytes.iter().all(|&b| b == fill));
                    heap.dealloc(block, layout);
                }
            }
        }
        for (block, layout, fill) in live {
            // SAFETY: The remaining blocks are live and released once here.
            unsafe {
                let bytes = std::slice::from_raw_parts(block, layout.size());
                assert!(bytes.iter().all(|&b| b == fill));
                heap.dealloc(block, layout);
            }
        }
    }

    #[test]
    fn growth_keeps_contents_across_the_class_boundary() {
        let heap = Classes::new();
        let mut size = 8;
        // SAFETY: The block is always described by its current size and is
        // released once. Zeroed memory must hide the previous contents.
        unsafe {
            let mut block = heap.alloc(layout(size, 8));
            block.write_bytes(7, 8);
            for next in [16, 17, 512, 513, 4096, 300, 9] {
                block = heap.realloc(block, layout(size, 8), next);
                assert_eq!(std::slice::from_raw_parts(block, 8), [7; 8]);
                size = next;
            }
            block.write_bytes(255, size);
            heap.dealloc(block, layout(size, 8));
            let clean = heap.alloc_zeroed(layout(9, 8));
            assert_eq!(clean, block);
            assert_eq!(std::slice::from_raw_parts(clean, 9), [0; 9]);
            heap.dealloc(clean, layout(9, 8));
        }
    }
}
