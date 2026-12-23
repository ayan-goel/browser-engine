# 138 · Defer box intersection during CPU replay

**Offline · 2026-12-22 · M6 · R08–R09, S03, V01–V04**

[ADR 117](117-viewport-cost.md) showed expensive scrolls on long
generated pages. After [block storage reuse](120-layout-storage.md),
[allocation counts](119-viewport-alloc.md) still show one frame buffer
per steady paint. In a [CPU profile](../../benchmarks/paint-work.md)
of the 100,000-node case, 475 of 534 samples fell in the per-item draw
routine. Release disassembly showed a full rectangle intersection before
paint dispatch even for text, whose placement uses the original box.

## Decision

Keep ordered traversal. Check cancellation before each item. Project
and validate its clip first, retaining the existing empty-clip return.
For a nonempty clip, project the entire box and check both axes before
any rejection based on its position. Otherwise a distant item could
conceal a nonfinite edge or a negative size.

[Fill and image](../../crates/engine/src/paint.rs) pixels stay inside
the box. In physical coordinates, a top at or beyond the clip bottom,
or a bottom at or before the clip top, guarantees zero intersection
height under the same half-open arithmetic. Skip the full intersection
there. Overlapping rows pay up to two extra comparisons. Intersect
normally before image lookup, sampling, focus or fill. Keep the original
destination for the image sampling grid.

Text still requires a valid run index. Preserve the [ink margin](021-cpu-paint.md),
negative bearings, baseline snapping and clipping of each mask, focus
and underline. Even vertically disjoint line boxes can put overlapping
ink into one window. Culling by the line box loses those pixels.

A spatial index would require extra storage and invalidation, and
skipping items could change failure and cancellation order. Keep
the linear scan, existing frame allocation and every cache limit.
Rollback restores the unconditional intersection and common box guard.
No change to layout, wire formats, budgets, fuel or public gates.

## Verification

Compare both scenes and three frames against the prior release on all
six [retained inputs](../../benchmarks/paint-work.md#work-counts).
Check the [item sequence](../../crates/engine/src/paint/tests.rs) and
[band boundaries](../../crates/engine/src/paint/text_tests.rs) separately.
Repeat the [guest checkpoint](071-paint-checkpoint.md) on any combined
build. This measurement says nothing about target input latency.
[ADR 157](157-paint-index.md) keeps these exclusions and moves repeated
viewport setup out of the item loop.
