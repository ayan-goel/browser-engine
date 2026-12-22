use super::child::Worker;
use std::path::Path;

const STACK: u64 = 512 * 1024;
const HEAP: u64 = 64 * 1024 * 1024;

pub fn check(worker: &Path) {
    let [used, step, live, buffer, filled, queued @ ..] =
        Worker::start(worker, &["bounds"]).numbers::<11>();
    println!("stack: {used} bytes at the last accepted depth, {step} per step");
    println!("heap: {live} live + {buffer} buffer, {filled} filled by objects");
    println!("queued: {queued:?}");

    // INVARIANT: Native frames below the deepest VM check count against the
    // ceiling too. The lower bound proves that the VM limit, not a smaller
    // accident, refused the next step.
    assert!(step > 0 && step < 16 * 1024);
    assert!(used <= STACK && used + step > STACK - 16 * 1024);
    // Allocator rounding and the buffer's own object fill the remainder.
    assert!(live + buffer < HEAP && live + buffer + 4096 > HEAP);
    assert!(filled < HEAP && filled + 1024 * 1024 > HEAP);

    // Exposed registration refuses before entry 1,001. An internal await
    // is only observed, so its burst runs until the next VM poll. QuickJS
    // polls every 10,000 calls or loop turns, which bounds that overshoot.
    let [at, over, internal_at, internal_over, burst, native] = queued;
    assert_eq!(
        [at, over, internal_at, internal_over],
        [1000, 1000, 1000, 1001]
    );
    for entries in [burst, native] {
        assert!((1001..=11_000).contains(&entries));
    }

    for case in ["late-loop", "late-job", "late-call"] {
        let [median, maximum] = Worker::start(worker, &[case]).numbers();
        println!("{case}: median {median} us, maximum {maximum} us of 11");
        // A shared host can delay any one sample. Use the median for the VM
        // and leave the process deadline to bound a single late return.
        assert!(median < 10_000, "slow interrupt in {case}");
    }
}
