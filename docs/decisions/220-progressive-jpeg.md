# 220 · Progressive JPEG

**Offline fixtures · 2026-12-23 · M6 · X1, R07–R08, S03, V01–V02**

Extend [the baseline decoder](015-baseline-jpeg.md) with a bounded subset
of ITU-T T.81 Annex G. Reuse Huffman parsing, the integer inverse transform,
chroma replication and the clipped unit writer. Keep SOF0 streaming with
its existing restart and admission behavior. No decoder dependency, new
image interface, intermediate display or change to public access.

## Scan order

The [preflight pass](../../crates/engine/src/image/jpeg/progressive/plan.rs)
holds up to 16 borrowed entropy slices with the Huffman tables in force
at each start of scan. This fits the six- and ten-scan reference scripts.
A smaller fixed script would exclude alternative spectral splits. A
dynamically growing list would let input length govern metadata allocation.
Find boundaries by skipping stuffed bytes. Check segment sizes, table
references, sampling, selectors and a final EOI with no surplus bytes.

Keep the last transmitted low bit for each component and zigzag position.
Start DC for all components together. Accept first AC transmissions in
disjoint bands and permit later scans to join bands only at a common
precision. Each refinement must take exactly one step toward bit zero.
Require every position to finish there, even for all-zero blocks. This
excludes deliberately abbreviated images but prevents a missing scan
from silently becoming a preview.

## Storage and work

Interleaved DC includes edge padding. AC scans visit only the visible
block grid of one plane. Map that grid back into padded unit order so a
single coefficient array can supply the existing pixel writer. A separate
per-channel sample image would need extra storage. Replaying compressed
scans for each output region would repeat entropy work and need predictor
and end-of-band state across regions.

Limit storage to 131,072 blocks of 64 signed 16-bit coefficients, at
most 16 MiB. This leaves most of the 128 MiB document allowance available
for other pixels. Also require the array and the full pending RGBA frame
to fit together in the remaining store allowance. Reserve both fallibly,
allocating output only after every scan passes. On success only RGBA
stays charged to the store. Unlike the smaller [baseline scratch](065-image-costs.md),
the temporary coefficient array can cause a local refusal.

Cap cumulative scan visits at 1,048,576 blocks, enough for eight full
passes at the storage limit. This bounds work even when one code covers
many zero blocks. Before either allocation or any entropy decoding, offer
[image admission](068-image-admission.md) the padded output block count
plus each DC or AC block visited, even for a single coefficient or bit.
Weight each visit like a whole baseline block. This overcharges sparse
scans and can refuse valid images. The encoded charge, pixel charge, fuel,
memory and deadline limits stay independent. Marker scanning still costs
work within the existing input cap.

## Reconstruction and refusal

Limit approximation indices to ten. After scaling, DC must be in
−1024 through 1023 and AC magnitude at most 1023 before dequantization.
DC appends two's-complement bits. AC refinement inserts a new signed
magnitude or increases an existing magnitude. Existing values consume
correction bits even across an end-of-band run. Reject surplus run length,
truncation, invalid padding and unused entropy bytes. No partial frame or
refund for a failure after admission. The [fixture checks](../verification/rendering.md#progressive-jpeg)
do not establish cancellation during decoding, target memory use or
readiness for untrusted navigation.
