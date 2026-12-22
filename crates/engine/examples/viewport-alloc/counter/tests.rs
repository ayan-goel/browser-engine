use super::*;
use std::hint::black_box;

#[test]
fn counts_each_request_once_and_forwards_zeroing_growth_and_shrink() {
    let layout = Layout::from_size_align(16, 8).unwrap();
    let small = Layout::from_size_align(8, 8).unwrap();
    let large = Layout::from_size_align(64, 8).unwrap();
    let (_, counts) = measure(|| {
        // SAFETY: Both layouts are nonzero. Check each result before use,
        // transfer ownership on successful resize and free only live blocks
        // using their current sizes and original alignment.
        unsafe {
            let ordinary = black_box(TRACKER.alloc(small));
            assert!(!ordinary.is_null());
            TRACKER.dealloc(ordinary, small);
            let zeroed = black_box(TRACKER.alloc_zeroed(layout));
            assert!(!zeroed.is_null());
            assert_eq!(zeroed.cast::<[u8; 16]>().read(), [0; 16]);
            zeroed.write(37);
            let grown = black_box(TRACKER.realloc(zeroed, layout, large.size()));
            assert!(!grown.is_null());
            let shrunk = black_box(TRACKER.realloc(grown, large, small.size()));
            assert!(!shrunk.is_null());
            assert_eq!(shrunk.read(), 37);
            TRACKER.dealloc(shrunk, small);
        }
    });
    assert_eq!(
        counts,
        Counts {
            calls: 4,
            bytes: 96
        }
    );
}

#[test]
fn only_the_current_interval_counts() {
    let outside = black_box(vec![1u8; 512]);
    let (inside, counts) = measure(|| {
        drop(outside);
        black_box(vec![2u8; 73])
    });
    assert_eq!(
        counts,
        Counts {
            calls: 1,
            bytes: 73
        }
    );
    assert_eq!(measure(|| drop(inside)).1, Counts::default());
}

#[test]
fn nested_measurement_fails_and_unwinding_disarms_the_counter() {
    assert!(std::panic::catch_unwind(|| measure(|| measure(|| ()))).is_err());
    assert_eq!(measure(|| ()).1, Counts::default());
}

#[test]
fn overflow_invalidates_the_interval_outside_the_allocator() {
    assert!(
        std::panic::catch_unwind(|| measure(|| {
            charge(1);
            charge(usize::MAX);
        }))
        .is_err()
    );
    assert_eq!(measure(|| ()).1, Counts::default());
}
