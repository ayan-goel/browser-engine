# 065 · Image decoder costs in the fixed renderer

**M4 assessment · 2026-12-22 · R07, A03, S03 · Reviewed `fb96163`**

Keep public input disabled. The [image limits](../../SPEC.md#security)
bound stored pixels. They cannot predict whether a document will finish
within [Wasmi's existing limits](039-wasmi.md). All three full 4000 × 4000
solid images decoded correctly in isolation. Each exhausted fuel and
prevented the raster from returning a frame. A mixed document with more pixels and very
little work per GIF screen succeeded. Keep both limits and the no-retry
rule. Increasing fuel would change the isolation budget without evidence
that the CPU and wall deadlines allow more work.

[ADR 068](068-image-admission.md) subsequently added local admission
for the interpreted raster. The observations below describe the earlier
guest. The [current checks](../verification/image-costs.md#native-wasmi-host)
require all three dense images to fall back locally.

## Which bytes coexist

[Images](../../crates/engine/src/image.rs) checks the input and slot limits
before dispatch. Each decoder validates both axes, then the product, then
four bytes per pixel against the remaining document allowance. The axis
limit keeps these products in range even on wasm32. One mutable store
admits only one pending output at a time. Its completed frames plus this
output fit 128 MiB. Only success charges a slot and the RGBA length.
There is no eviction or refund for hidden pixels. The [v2 worker](../../crates/protocol/src/render/raster.rs)
caches success and failure by exact name, so aliases can cost multiple
decodes. The [bundled reader](../../crates/browser/src/reader/resources.rs)
keys by bytes. Counts, retained bytes and cumulative work are different.

These are source-level storage bounds in addition to the RGBA frame.
They exclude allocator overhead, copies introduced by compilation and
stack layout.

- [PNG](../../crates/engine/src/image/png.rs) borrows palette and transparency
  data. The IDAT join reserves the input remaining after IHDR, even for
  skipped ancillary chunks. It can approach 8 MiB for the decoder alone,
  but a complete v2 payload fits 1 MiB. [Two rows](../../crates/engine/src/image/png/rows.rs)
  require at most 2 × 16,384 × 4 bytes, plus up to 32 KiB of [history](../../crates/inflate/src/lib.rs)
  and fixed Huffman state. These coexist with the reserved output. Filtered
  bytes stream through the sink, with one filter byte per row. Decoding
  still processes each sample and checksums the stream.
- [GIF](../../crates/engine/src/image/gif.rs) zeroes the whole logical screen.
  The rectangle can contain only one pixel. Palette and sub-block data are
  borrowed. [LZW](../../crates/engine/src/image/gif/lzw.rs) uses 16 KiB of
  prefix, suffix and phrase arrays. Phrase walks and writes scale with
  expanded indices. Interlacing needs no second screen.
- [JPEG](../../crates/engine/src/image/jpeg.rs) borrows tables and holds at
  most six 64-byte sample blocks per unit. The [transform](../../crates/engine/src/image/jpeg/transform.rs)
  takes 64 i32 coefficients, 64 i64 partial sums and a 64-byte result per
  block. Edge padding still costs full blocks. Flat DC-only samples skip
  the matrix passes, so the gray case understates work for textured input.

Scratch does not count toward the retained RGBA allowance. Charging it
there would reject the existing [signed native fixture](../verification/renderer.md#signed-worker-resource-samples).
The [guest input](../../crates/render-module/src/lib.rs), [packet and resource copies](../../crates/protocol/src/raster/request.rs),
metadata, document tree, fonts, masks, viewport and serialized reply have
their own lifetimes. The packet copy overlaps resource construction.
Images coexist with painting. Freed guest allocations need not shrink
linear memory. A guest size reading cannot establish the worker's RSS,
host copies or concurrent tab cost.

## Observations

[Reproduction](../verification/image-costs.md) uses a 10 × 10 viewport and
a fresh store per request. All values cover the entire invocation through
the guest call, including setup and layout. They are single observations,
not per-image charges or timing estimates. In a separate temporary copy of
the [host](../../crates/isolator/src/lib.rs), immediately after `run.call` and
before mapping its error, read
`store.get_fuel()`, `memory.data_size(&store)` and `error.as_trap_code()`.
Each large solid returned `OutOfFuel` with too little fuel for the next
charge. The ordinary host returned `Reject::Trap` with no frame.

| Input | Packet bytes | Fuel remaining of 500,000,000 | Guest linear bytes | Result |
| --- | --- | --- | --- | --- |
| Pattern PNG | 373 | 484,370,174 | 3,997,696 | Frame |
| Pattern JPEG | 1,391 | 493,991,349 | 3,932,160 | Frame |
| Pattern GIF | 186 | 496,405,233 | 3,932,160 | Frame |
| Mixed store at 128 MiB | 2,302 | 476,668,030 | 138,215,424 | Frame |
| Solid grayscale PNG | 24,789 | 189 | 68,026,368 | No frame |
| Solid grayscale JPEG | 62,770 | 11 | 68,091,904 | No frame |
| Solid red GIF | 11,202 | 170 | 67,960,832 | No frame |

## Stop and recovery

A decoder error leaves the previous slots unchanged. The worker can
use alt text and continue. A fuel trap instead discards the whole guest.
No image decoder checks cancellation inside a synchronous call. The
[pipe supervisor](../../crates/protocol/src/supervisor.rs) handles stop
outside the guest, discards a completed but unconsumed result and kills
and reaps unfinished children. The [signed launcher control](../verification/renderer.md#disposable-renderer-launcher)
stops before input. Neither a trap nor that control demonstrates mid-decode
cancellation.

Before public input, verify a bounded strategy for local image failure
while preserving enough work for the rest of the page. Exercise stop,
replacement and manual recovery during each codec on the target launch
path. Verify teardown, no late frame, intact previous content and aggregate
CPU, allocations and peak memory including copies under concurrent load.
The remaining [M4 gates](../gates.md) and [decoder review requirements](010-image-decoding.md)
still apply.
