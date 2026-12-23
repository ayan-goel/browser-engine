# 216 · Packed PNG scanlines

**Offline fixtures · M6 · X1, R07–R08, S03, V01–V02 · 2026-12-23**

Extend [the Rust decoder](010-image-decoding.md) to noninterlaced
grayscale and indexed PNG at depths 1, 2 and 4. Keep all five 8-bit
formats. Other color and depth combinations, interlacing and animation
remain outside the subset. No new decoder, platform access or dependency.

## Separate row storage from image storage

After validating the dimensions and available RGBA bytes, compute
the packed row length by rounding up to whole bytes **per row**.
Allow exactly that length plus one filter byte, times the height.
Keep the [two reconstructed rows](../../crates/engine/src/image/png/rows.rs)
packed. A filter acts on bytes, so the left neighbor is one byte
back even when it contains eight pixels. Low padding bits are part
of the previous row for Up, Average and Paeth. Clearing them can change
a visible sample when addition carries into higher bits.

Read high bits first and stop at the width. Expand grayscale with
multipliers 255, 85 or 17. Compare a transparency key against the
original sample. An index always selects an RGB triple directly.
Reject indices outside the palette even on the last row. Discard
the pending frame on any failure. Expanding before reconstruction
would change predictors. A separate unpacked image would duplicate
storage and still require preserving the packed rows.

## Admission

[ADR 068](068-image-admission.md) charges the encoded input plus the
exact filtered length and separately charges all output pixels.
A one-bit input can produce eight pixels from a single data byte.
The decoder still checks four bytes per pixel against the remaining
store before admission. Neither padding nor small compressed size
creates room for more output. The estimate does not cap actual CPU
cost. Keep [interpreter limits](039-wasmi.md), local refusal and
the no-retry rule. The [offline controls](../verification/rendering.md#packed-png)
cannot establish cancellation during decoding or qualify public input.
