# 089 · Calculated style memory

**Assessment only · 2026-12-22 · M6 · V03, S03, R05–R06**

[ADR 085](085-calculated-edges.md) keeps a percentage and signed offset
until layout. On Apple Silicon with Rust 1.88.0 the [release probe](../../benchmarks/style-check.rs)
confirmed that `Length` grew from 16 to 24 bytes, `Computed` from 232 to
312 and `(NodeId, Computed)` from 248 to 328. Each style carries ten
lengths, including width and height, which cannot use this calculation.

## Risk

The [cascade](../../crates/engine/src/css.rs) reserves a map for all
elements, including hidden ones. Each element has one style. At
50,001 elements in the 100,000-node fixture, the additional occupied
value storage alone is 4,000,080 bytes. This excludes unused buckets,
allocator rounding and the rest of the pipeline. Every retained map pays
this cost even on pages with no calculations. Declaration storage and
calculation-heavy sheets were not profiled.

[Two paired runs](../../benchmarks/style-memory.md#observations-on-2026-12-22)
showed about 5.1 MiB more median peak RSS on that tree. All 40 measured
pairs increased. The highest new peak was 122,961,920 bytes. Smaller
trees did not scale proportionally. These peaks include two scenes and
a retained reference frame. The 600,039-byte synthetic document exceeds
the [16 KiB worker HTML limit](../../SPEC.md#security). This is a native
benchmark, outside the signed worker. Do not subtract this peak from
the 256 MiB worker ceiling or combine it with other isolated peaks to
infer available memory.

## Options before expansion

Keep the current behavior and limits. First evaluate a compact literal
length with an index into a document-owned pool for mixed edges. That
could recover space on literal-heavy documents at the cost of indirection,
checked ownership across inheritance and bounds on dense pools. Restricting
the wider representation to the eight edges alone would save only 16
bytes of field storage per style here. Resolving to pixels early would
break resize and padding that crosses zero.

Before changing representation, compare sparse and dense calculations,
map capacity and live allocations, including element-heavy hidden trees.
Repeat exact output and both reflow widths, then measure the signed worker
on admitted inputs with image and frame pressure. Verify refusal,
cancellation and recovery at the existing limits. No change to the
[worker policy](035-worker-limits.md), privileges or gate status.

[ADR 091](091-compact-edges.md) replaces the per-field storage with grouped
unit tags and records the follow-up Linux comparison.
