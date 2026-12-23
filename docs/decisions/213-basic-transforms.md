# 213 · Basic block transforms

**2026-12-23 · Offline M6 · X1, R04–R09, S03**

## Decision

Use the existing author cascade and [optional style storage](211-gradients.md).
The [parser](../../crates/engine/src/css/transform.rs) reduces a list
to a positive scale, pixel shift and fractional shift for each axis.
Post-multiplication means that in scale(2) translateX(3px), the
translation contributes six pixels. Swapping the functions gives three.
Keep fractions unresolved through explicit inheritance. The receiving
block supplies its own border width and height after layout.

Accept one or two comma-separated arguments for translate and scale,
exactly one for their X and Y forms. One argument translates only X
or scales both axes. Support none, initial, inherit, unset, revert and
revert-layer alone. A raw argument body can use 256 UTF-8 bytes.
At most 16 functions may contribute and each intermediate axis scale
must remain between 1/16 and 16 inclusive. This bounds secondary
tokenization and magnification within a declaration. Reject unsupported
syntax or nonfinite coefficients before assigning any part of the list.
No variables, calculations, em or rem, separate transform properties,
negative or zero scales, matrix, rotation, skew, perspective, 3D or
authored transform origin. Ordinary styles need no extra allocation.

## Placement

Use a [traversal scope](../../crates/engine/src/styled/transform.rs)
only for final ordinary in-flow block visits. Save the item boundary,
border origin, width and previous anchor map. Closing the block finishes
its normal slot, background, border and descendants. Immediately after
close, read the cursor for the bottom and map the completed range around
the border center, after local clipping and before any sticky offset.
Child scopes finish first. Map existing clips and full item bounds
separately so clipped gradients and image samples retain their origins.
Leave link indices and ordering alone. The mapped border and visible
items can extend the existing height. No sibling, measurement or
wrapping decision uses a transformed box as its flow slot.

Merging the earlier anchors first preserves duplicate ownership even
when unrelated boxes overlap. A geometric search by Y could capture
unrelated anchors. This costs a separate tree for IDs inside a scope
and an item walk per transformed ancestor. Untouched blocks use the
existing stack without an additional visit. The ordinary display list
serves both painting and reverse hits without a second coordinate
conversion at input.

Only the ordinary block path initiates a transform. This excludes
inline, list, flow-root, grid, flex, table, ruby, float, replaced and
absolute or fixed boxes as direct subjects. Already painted descendants
of those types move with their containing block. Separately scheduled
positioned descendants retain their existing layout. No new containing
block, stacking context, horizontal scrolling or change in paint order.
Keep existing overflow extents even when a nested transform moves
ink back up.

## Text and rollback

Update each owned run with its item's rectangle. Scale font size by
the vertical factor for [raster replay](../../crates/engine/src/paint/text.rs).
For unequal axes only, a StretchedText item carries the remaining
width ratio through placement, metadata and replay. Both physical
axes must meet the font limit. [Sample mask columns](../../crates/engine/src/paint/frame/stretch.rs)
at destination centers using nearest coverage and poll cancellation
per row. This avoids allocating another bitmap or changing the cache
key. It can show stepped edges under strong horizontal magnification
and lose thin strokes under reduction. Uniform scaling uses the
existing outline rasterizer at the new size.

Revert the parser, scope, display variant, metadata match and replay
together, then rebuild the guest and repeat the [controls](../verification/rendering.md#basic-block-transforms).
No new protocol field, native transform, dependency, privilege or
change to runtime budgets. Public loading and distribution stay gated.
