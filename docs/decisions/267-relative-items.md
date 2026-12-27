# 267 · Relative flex and grid items

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Extend [relative blocks](265-relative-blocks.md) and
[absolute insets](266-absolute-insets.md) to cards placed by the
flex and grid formatters. Follow [CSS Position](https://www.w3.org/TR/css-position-3/#relpos-insets)
and [grid area sizing](https://www.w3.org/TR/css-grid-2/#grid-area).

## Placement

Keep the unshifted slot for line breaking, alignment, baseline selection
and sibling placement. Use the existing per-item scenes for a flex line
with a relative item. A grid with one uses the track formatter so that
the final area, including gaps inside a span, supplies both percentage
bases. A flex item uses its container width and definite height.

Even an item without offsets can own an absolute badge. After the last
stretch pass, bind pending descendants to the local padding rectangle.
Preserve any nearer owner. Intersect its clip with the item's when
overflow is hidden, and clip the in-flow contents before appending them.
The existing scene merge moves text, fragment targets, clips and pending
points together. Move the item's own decoration and picture by the same
amount. Fixed offsets still use the viewport.

Binding at the start of layout would miss the bottom of a stretched
card. A second walk of the document would repeat sizing and require
matching already reordered siblings. Keeping each completed scene costs
temporary storage per item on affected lines. Ordinary rows retain their
streaming path. Existing grid track, layout, displacement and renderer
limits apply.

## Scope

Keep [item order](264-item-order.md) and source reading order.
This does not implement independent stacking contexts for item z-index,
scroll offsets inside these items, table wrappers or inline fragments.
There is no new wire field, data source, script or network access.

See [measurements](../progress.md#relative-items) and
[verification](../verification/rendering.md#relative-items).
