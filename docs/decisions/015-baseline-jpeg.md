# 015 · Decode baseline JPEG one unit at a time

**Accepted · 2026-12-21 · M3 · R07, S03**

[ADR 013](013-one-engine.md) puts JPEG decoding in the Rust engine. The
[initial subset](../../SPEC.md#rendering) targets the common sequential
form of [ITU-T T.81](https://www.itu.int/rec/T-REC-T.81/en), Annexes A, B,
C and F. Support one complete scan so a minimum coded unit contains every
sample needed to write its pixels. A progressive or separate-channel scan
would require retaining coefficients or partial components across scans
and accounting for that extra memory.

The image store caps encoded bytes and supplies the remaining decoded budget.
Borrow marker payloads and table definitions from that slice. Check dimensions
and byte count before reserving the output. Keep only the current unit and
fixed transform scratch space. Charge the store only after the expected units,
restart sequence, padding and final end marker have all been consumed. Reject
truncated data and trailing bytes. This sacrifices recovery of damaged photos.

Use a separable integer inverse cosine transform with a 14-bit fractional
basis and 64-bit accumulators. A direct matrix calculation is easy to bound
and deterministic across CPUs, at the cost of more arithmetic than a factored
transform. Compare against explicit pixels, since intermediate rounding in
other implementations can differ. Replicate each subsampled chroma value
across its luma samples. Interpolation could reduce visible steps at edges
but needs adjacent samples beyond the current unit. Leave color profiles
and orientation metadata unapplied in this slice.

[ADR 220](220-progressive-jpeg.md) adds a separate storage and work budget
for complete progressive images. The baseline path still streams units. This decision
grants no authority to fetch remote images or decode them in a trusted host.
