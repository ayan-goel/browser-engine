# 262 · Image fitting

**Offline fixtures · 2026-12-26 · M6 · R05–R09, X1, S03, V01–V04**

Extends [box limits](230-box-limits.md) and [CPU paint](021-cpu-paint.md)
for decoded raster images. A square thumbnail used to stretch a wide
photograph even when its author asked for a crop.

[ADR 263](263-aspect-ratio.md) later adds preferred ratios to the layout
box while preserving the bitmap's intrinsic shape for fitting.

## Decision

Follow [CSS Images 3](https://www.w3.org/TR/css-images-3/#the-object-fit)
for fill, contain, cover, none and scale-down. First use the existing box
rules, including the intrinsic ratio, borders, padding and size limits.
Then determine the bitmap rectangle relative to the content box.
Percentages of the remaining width and height can be negative for cover.
For example a 120 × 60 image covering an 80 × 80 box becomes 160 × 80.
Centering moves its left edge to −40 px. Right alignment moves it to −80.

Keep plain images unchanged. A fitted image carries its source index and
a local destination in one paint item. Translating a table, line or flex
item moves the outer box once. A transform scales the local destination
too. Keeping this information until paint lets focus, hit testing and
legend widths use the whole content box even when much of it is empty.

The painter intersects the visible part of that box with the destination
and samples the original image at pixel centers. Cropping the source
earlier would require a separate copy per placement and lose fractional
coordinates. Changing the layout dimensions to match the bitmap would
move adjacent text and give the wrong link target.

## Storage

[Revision 1.14.1](../progress.md#compact-image-destinations) replaces
four double-precision destination components and a machine-sized index
with [four single-precision components](../../crates/engine/src/layout/bitmap.rs)
and a 32-bit index. The larger variant widened every display item to 136
bytes, including text. Keeping a separate per-image side table would
require remapping indices each time two scenes join.

Keep the bitmap relative to the content box. Expand its offset before
adding the full-precision page coordinate. A large local offset or many
transforms can round a sample near a pixel boundary. The independent
link and clipping geometry keeps double precision throughout. A handle
too large for 32 bits becomes an invalid index, never a wrapped slot.
The store admits only 100,000 entries.

## Limits

Keep the original nearest-neighbor sampler, source checks, paint budgets,
cancellation and image lookup. No additional request or pixel buffer.
Store placement only in optional effects. The existing image handle
carries both source dimensions through line breaking. Separate tags for
quirks mode preserve the 88-byte inline span limit on 64-bit hosts.

See the [supported positions](../contracts/rendering.md#image-fitting)
and [tests](../verification/rendering.md#image-fitting). No fit is
applied to missing images, unpainted drawings or frames. No new decoder,
network permission, script capability or change to the browser window.
