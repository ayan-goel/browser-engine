# 119 · Viewport allocation requests

**M6 · V03–V04 · 2026-12-22 · Opt-in Linux experiment**

Process peak RSS in [ADR 117](117-viewport-cost.md) cannot tell us which
operation requested storage. Use a separate [release example](../../crates/engine/examples/viewport-alloc/main.rs)
so the ordinary timing binary and engine have no counter overhead. Share
the fixture loader. Keep the short replay loop local to each example and
check both display list lengths, offsets and predicted traversal against
the earlier workloads to catch drift.

## Boundaries

Run one process per case with the same widths, scroll, top reset and
painter lifetime as ADR 117. Count only the scroll render, narrow layout
and narrow render in separate intervals. Add the last two within each
cycle for resize. Keep the scroll result live through the repaint.
Exclude setup, reset, comparisons, output and final drops. A separate
painter supplies reference frames and a reference narrow scene. Reject
any difference in the scene or any of the three RGBA buffers. These
same-engine checks cannot detect a shared rendering error.

Retain all 103 cycles. Report the first warm-up separately because the
painter has drawn the top but has never scrolled or repainted at 320 px.
This does not measure a cold launch. Exclude all three warm-ups from
the steady median and range. Repeat the whole capture to expose variation
across processes. No timing, speed comparison or regression threshold.

The [two Linux runs](../../benchmarks/README.md#allocation-results-at-55a7df0)
report every stage on the unchanged engine from `08164df`.

## Counting rules

The [allocator](../../crates/engine/examples/viewport-alloc/counter.rs)
delegates directly to Rust's System allocator. Count attempts on the
calling thread, even if the request fails. Charge one call and the
layout size for alloc and alloc_zeroed. Charge one call and the entire
new size for realloc, even on a shrink or in-place change. Ignore frees.
Default realloc could introduce a copy and default zeroing could change
the allocator path. Explicit forwarding preserves both operations.

Use only constant-initialized, destructor-free thread-local counters.
Never log, allocate, unwind or retain pointers inside the hooks. Reject
overflow after leaving the hook and discard a failed run. Tests exercise
zero contents, data preservation, exact totals, reset and unwind behavior.

Counts describe calls reaching Rust's global allocator in this build.
Compiler elision, other threads, native allocations outside that interface,
allocator rounding and internal copies are invisible. Requested bytes
can count the same storage repeatedly. They establish neither live
storage nor peak memory, leaks or headroom under any signed worker limit.
