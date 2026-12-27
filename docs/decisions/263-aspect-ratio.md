# 263 · Preferred aspect ratios

**Offline fixtures · 2026-12-26 · M6 · R05–R09, X1, S03, V01–V04**

Extends [box limits](230-box-limits.md) and [image fitting](262-image-fitting.md).
A card, thumbnail or unloaded image with only a declared width needs a
height before the rest of the page can take its place.

## Layout

Follow [CSS Sizing 4](https://www.w3.org/TR/css-sizing-4/#aspect-ratio)
for preferred ratios in horizontal block flow and on images. Transfer
a known side to an automatic one only. Apply limits to the known side
first. If neither is supplied, start from available block width or the
picture's natural width. A height constraint can then transfer back to
width, subject to width limits.

For a declared ratio on a border box, include padding and borders before
transferring the size, then remove the opposite insets. A fallback
paired with auto describes the content box. A decoded image with a
natural ratio uses that instead of the fallback. A plain number without
auto continues to control layout after decoding.

Give percentage children the inferred block height. Allow an ordinary
visible block with an automatic minimum to grow to contain a taller
child. An explicit minimum or a scrolling box keeps the chosen height
subject to its limits. Leading-margin inspection must see the same
inferred height as placement, or the margin below an empty card can
move the card itself.

## Choice and limits

Changing the bitmap's natural dimensions would also change the source
crop. Keep those untouched and apply the preference to the layout box
only. The cost is an optional style value and a size transfer before
placement. Bound the derived dimension to 16,777,216 CSS px, as for
other graphics. The existing document, pixel and worker limits still
apply. A missing image with a declared side keeps its link rectangle.

The flex and grid checks cover images with a known final width. This
does not implement general content-based minimum transfers, cyclic
percentages, new intrinsic track rules, table aspect ratios, vertical
writing or CSS math inside ratios. An image without any size or
available pixels still uses the existing alternative text path.

See [the comparison](../progress.md#preferred-aspect-ratios) and
[verification](../verification/rendering.md#preferred-aspect-ratios).
No new request, script, native view, profile record or dependency.
