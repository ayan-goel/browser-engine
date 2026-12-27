# 230 · Minimum and maximum box sizes

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, S03, V01–V04**

## Decision

Article pages usually center a column with max-width and keep its images
at max-width:100%. Cascade min-width, max-width, min-height and max-height
[separately from the dimensions](../../crates/engine/src/css/limits.rs).
They change only the used size, so `width()` and `height()` keep their
declared values. Accept a nonnegative length or percentage, the existing
[additive calc](207-variable-edges.md), and auto for a minimum or none for
a maximum. Reject the other side's keyword, intrinsic keywords, other
math functions and logical names as whole declarations.

Store the four resolved lengths in one box behind the existing
[optional effects](211-gradients.md). An ordinary element adds no bytes
or allocation. A decorated element grows by one pointer and a limited
element pays two allocations. Inline fields would have widened every
style entry for a property most elements never set.

## Used sizes

Convert limits to content sizes with the [box-sizing rule](188-box-sizing.md)
and raise the maximum to the minimum once. Every formatter then clamps
to one ordered interval. An unlimited interval is infinite on both sides
and leaves existing arithmetic exact. Percentage heights need a definite
containing height. Without one they act as auto or none.

A percentage width limit has no value while its container is still being
measured. Ignore it in intrinsic passes and resolve it on placement.
Images and form controls with a percentage maximum contribute only their
minimum to the container's minimum, as CSS Sizing 3 §5.2.2 describes.
Using the natural width would let an image widen the grid, cell or float
that it should follow. The preferred contribution remains natural.

Scale an image with two auto sides through the CSS 2.2 §10.4 constraint
table. Image width and height attributes now enter the cascade as
presentational hints. The previous fallback ran after the cascade, so
height:auto could not release a height attribute and a limited image
was squashed. As a result a percentage height without a basis now
computes to auto instead of falling back to the attribute.

[ADR 232](232-flex-layout.md#size-limits) replaces the sort below with the
specified loop, which also covers growth.

[Flex items](176-flex-flow.md) shrink from their unlimited basis. Hold an
item at its maximum until the common factor reaches it, then freeze it
at its minimum. Sort at most two events per item. Repeated freezing from
the specification gives the same widths but rescans wide rows. A test
compares both on 500 generated rows. An explicit minimum replaces the
automatic content floor. Minimum heights stretch a flex line or auto
[grid rows](177-grid-flow.md). A maximum bounds stretched items.

[Tables](172-table-flow.md) apply width limits before the measured column
floor, so content can exceed a maximum. A cell maximum lowers only its
preferred width. A table minimum height is a floor under its rows.

## Limits and rollback

CSS 2.2 leaves table height limits undefined. Ignore a maximum below the
table rows and all height limits on rows and cells. An explicit
minimum on a grid item does not lower the content floor of its automatic
track. Percentage heights stay unknown during width measurement, so they
do not transfer through an image ratio there. Percentage image widths keep
their existing zero intrinsic contribution. No fr tracks, flex-grow,
wrapping, aspect-ratio or intrinsic sizing keywords.

Reuse the existing declaration, substitution, node, depth and frame
limits. No new pass, cache, permission or persistent state. Follow the
[checks](../verification/rendering.md#box-limits). To roll back, revert
the cascade slots, clamps, image hints and flex sweep together and
rebuild the guest.

[ADR 271](271-responsive-limits.md) extends size comparisons to minimum and maximum dimensions.
