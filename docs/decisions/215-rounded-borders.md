# 215 · Physical border colors and rounded corners

**Offline fixtures · M6 · R05–R09, X1, S03 · 2026-12-23**

## Cascade

[The border palette](../../crates/engine/src/css/border/colors.rs)
keeps a shared choice for a single declaration and expands only when
a side differs. Resolve each side independently against currentcolor
or the corresponding inherited color. Retain the scalar field as the
top value. The full `border_colors()` accessor returns all four. A
physical shorthand resets that side's width, style and color together.
The all-side shorthand can discard the temporary array.

[Radius](../../crates/engine/src/css/radius.rs) accepts one nonnegative
measure and a second after a slash. The single measure applies on both
axes at every corner. Percentages use the actual border width and
height respectively. Scale both axes by one common factor to prevent
overlap, then retain two f32 ratios in each curved paint item. CSS
coefficients in the computed style remain f64. Ratios permit independent
box scaling without storing a second rectangle. Rounding the ratios can
move a point extremely close to the boundary. An axis of zero uses
the original rectangular path.

## Paint and hits

Reuse [the gradient domain](211-gradients.md). A solid or gradient
background uses the original box for sampling. A uniform solid border
uses the outer ellipse less the inner ellipse, with the rule width
subtracted from both radii. Different colors or widths use the existing
straight side strips clipped to the outer curve. Top and bottom strips
own corner overlaps. This subset does not approximate diagonal color
joins or curved inner joins between unequal sides. It has no dashed
lines, per-corner radii, outlines or rounded descendant clipping.

Use one [scanline calculation](../../crates/engine/src/layout/curve.rs)
for continuous pointer coordinates, [CPU replay](../../crates/engine/src/paint/frame/rounded.rs)
and [wire regions](../../crates/protocol/src/render/raster/regions.rs).
Intersect a ring with a row to obtain at most two horizontal intervals.
Paint only their visible portions. The painter checks cancellation per
visible row. Neither the radius nor the document extent determines
the size of a temporary bitmap. The renderer samples hard pixel centers
without antialiasing. Reserve rectangular layout space even when an
underlying link shows through a missing corner.

A bounding rectangle on the wire would block those corners. Keep the
existing rectangular messages and coalesce vertically adjacent rows
with identical edges for each item. Different intervals or a different
owner begin fresh records. Charge every emitted rectangle to the
existing 1,024-record and 64 KiB limits. Reject oversized results
rather than dropping part of a curved link. V4 still omits an inert
interval where no earlier link needs blocking. This adds work per
visible row and may reject a dense page earlier than square boxes.

## Scope

Reproduce the [matrix and guest comparisons](../verification/rendering.md#rounded-borders).
To roll back, revert palette and radius resolution, curved display
items, sampling and region production together. Restore the single
border color and rebuild the guest. No persistent state, control
activation, protocol format, network, permission or budget change.
