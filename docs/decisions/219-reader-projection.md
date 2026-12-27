# 219 · Project the reader's text and actions with the painted layers

**Bundled reader · 2026-12-23 · B04–B05, R08–R09, V04**

The previous reader subtracted one document scroll from every
rectangle. [Fixed links](182-position-flow.md) can stay still and
[sticky headers](214-sticky-flow.md) travel only until the parent
reaches them. A [stretched run](213-basic-transforms.md) can also
have a different advance from the pinned face at its vertical size.

## Ownership and geometry

Version 4 of the private [reader header](../../crates/platform-macos/Reader.h)
extends the fragment array from [version 3](078-manual-retry.md).
Compile the archive and client together. For each original display
index Rust supplies the document scroll minus the amount applied by
the painter. Add that correction to each clipped document rectangle
before the usual viewport conversion. Use the same correction for
pointer selection, highlights, cursor rectangles and accessible bounds.
The offset is zero on ordinary text. Multiply measured prefixes by
the item's horizontal stretch and use the exact final run extent
at the last boundary. This costs two doubles per copied fragment.
It avoids duplicating fixed and sticky placement rules in Swift.

Each presentation copies its metadata before release. Measure only
through the current generation. Preserve the original document rows
for deciding where a soft-wrap separator belongs. Hit overlapping
text from the last item back and snap a drag outside text to the
nearest visible rectangle. A double-click requires a text rectangle.
Use Foundation word boundaries on the projected string, including
words that cross style boundaries. A double-click release cannot
activate a link. The first single click still has its usual behavior.

[ADR 264](264-item-order.md) separates reading order from paint order for
reordered flex and grid text. Pointer selection still uses the last
painted run first.

## Find and accessibility

[Find](../../crates/platform-macos/ReaderText.swift) retains only the
active query, current index and nonoverlapping UTF-16 match ranges.
Pay one search per query or reflow. Scrolling preserves the index
and refreshes measurement callbacks. On reflow select the same ordinal
or the final remaining match. If none remain, clear the highlight.
Reflow does not issue a nested scroll event. Navigation, tab removal,
manual selection or dismissal clears the cursor.

Build one accessibility action per visible link index. Use visible
text if present, otherwise the bundled destination. Follow each
fragment's current offset on scroll, then union the resulting bounds.
A reflow, detach or new document revokes old elements before replacing
the tree. A retained element has no current frame or press authority.

This is a projection of painted runs. Partially clipped runs still
supply their full text, and the reader has no general occlusion map,
semantic HTML tree or per-glyph visibility index. Curved pointer
actions remain authoritative in Rust. Cursor and accessibility
extents are rectangular. No new clipboard writes, visual redesign,
permissions, script source or renderer wire changes. To roll back,
restore the old fragment layout and its Swift consumers together.
Repeat [the checks](../verification/shell.md#reader-text-projection).
