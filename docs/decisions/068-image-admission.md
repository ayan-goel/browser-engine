# 068 · Preflight image expansion in the interpreted raster

**Controlled M4 · 2026-12-22 · A03, R07, S03**

[ADR 065](065-image-costs.md) found that three small compressed streams
could each exhaust a whole guest. Rejecting all large screens would also
lose the sparse GIFs that reached the full store successfully. Keep the
[Wasmi profile](039-wasmi.md) and native decoder limits unchanged.

## Decision

Use one [admission budget](../../crates/protocol/src/render/raster/admission.rs)
per wasm32 v2 raster. Before parsing, skip any input whose encoded length
alone exceeds the remaining work estimate. Otherwise the
[engine](../../crates/engine/src/image.rs) checks its existing input,
slot, dimensions and remaining document bytes. In that same parse, before
output allocation or expansion, offer the following counts to the worker.

| Format | Output pixels | Expansion units |
| --- | --- | --- |
| PNG | Width × height | Filtered bytes including one filter byte per row |
| GIF | Logical screen area | Indices in the validated first image rectangle |
| Baseline JPEG | Width × height | 256 per 8 × 8 block, including padding and chroma |

For [progressive JPEG](220-progressive-jpeg.md), charge the same padded
output plus 256 units per scan block visit.

Start with 262,144 work units and the pixel capacity of the existing
128 MiB RGBA store. Deduct encoded bytes plus expansion units and
output pixels atomically on admission. An exact fit succeeds. A refused
estimate leaves both balances available for later images. Keep both
charges if stream validation or allocation later fails. Only completed
images consume store slots and retained bytes. Follow the existing
[exact-name cache](025-raster-ipc.md) in layout order, including misses.
Aliases cost separate attempts. Use ordinary alt text and sizing on refusal.
For [packed PNG](216-packed-png.md) count the final partial byte of each row
and keep the full output pixel charge.

## Scale and limits

The 120 × 60 RGB control in ADR 065 took 15.6 million fuel for the
whole raster and costs 21,899 units here. The estimate fits eleven such
decodes. Even eleven copies of that entire observation would use less
than half the 500 million ceiling. This is a sizing heuristic for small
fixtures. The GIF weight allows one index per unit. Allow four units per
JPEG sample because textured blocks can require both transform passes,
even when a flat control skips them. A byte cap alone misses expansion.
A single weight per pixel misses JPEG edge work and sparse GIFs.

This can reject valid images that would have fit. Neither the weights
nor the header check bound actual instructions. Headers rejected before
admission still take work within the v2 packet limit. Entropy, filters,
allocation, text, layout and paint costs vary. No guest fuel reading,
new import or retry is available. A trap still discards the whole guest.
Before public input, review adversarial and concurrent workloads, memory
including host copies, cancellation during decoding and recovery on the
target launch path. The [fixed checks](../verification/image-costs.md)
leave [M4](../gates.md) open.
