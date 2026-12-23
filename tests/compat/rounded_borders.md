# Rounded border comparisons

The [24 original cases](../../crates/engine/tests/rounded_borders.rs)
use a red 10 × 10 link on a white canvas. Check every top-row pixel
and destination. A point outside the curve must be white and have no
owner. A point inside must be red and belong to the link. Count the
whole input once and reject duplicates or skips.

For a circular radius r, the inset at the first pixel center is
r − √(r² − (r − 0.5)²) when r exceeds one half. Radii 0, 1, 2, 3, 4
and 5 exclude 0, 0, 1, 1, 2 and 3 centers on either side. For an
elliptical radius use the vertical radius in the normalized distance
and the horizontal radius for the inset. A 100% / 40% pair reduces
to 5 / 2 px by common scaling. Also test invalid negative sizes,
incomplete pairs, priority, missing definitions and resets.

The [guest comparison](../../crates/isolator/tests/rounded_borders.rs)
overlaps a green link with an inert red box with a blue 2 px border.
The attribute selects 5 px corners. The style element selects 3 px
corners. Blocking both leaves square corners. Compare every pixel and
hit to squared distances, including document rows starting at offset
three. V2 and unrestricted v4 must give equivalent pixels and hits.
The native scale, palette, gradient and inheritance controls do not
increase the observation count.

A separate region-budget test overlays 204 disks, each with five
coalesced row spans. Check all 1,020 records, then require a layout
refusal at 205 disks and an identical successful retry at 204.
