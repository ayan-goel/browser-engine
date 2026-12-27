# 266 · Absolute insets

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Extends [independent jobs](182-position-flow.md) and
[relative blocks](265-relative-blocks.md) for badges, overlays and
viewport links. Follow the [CSS positioning rules](https://www.w3.org/TR/css-position-3/)
for horizontal left-to-right boxes in the supported contexts.

## Capture

Keep the static point for automatic insets. As each relative block closes,
attach its padding rectangle to each pending descendant that has no
nearer owner. Retain the intersection of applicable relative clips.
Translating an atomic item, table cell or outer relative block moves
the point, containing box and clip together. Only pending points pay
for this optional allocation. Resolving during the first walk would
guess a bottom edge before the parent's content had reached its end.

When the relative layer is raised above ordinary content, place its
positioned descendants after its background. Otherwise even an opaque
card without a link could cover its own badge. Use the existing source
ranks and nonnegative stack levels. No DOM mutation or recursive layout.

## Placement

Honor a definite left or right against the padding box. With both
insets and automatic width, deduct the insets, margins, borders and
padding before applying width limits. With neither, start at the static
point. A single inset permits the existing shrink-to-fit measurement.
Distribute unused width between automatic margins only after both
insets resolve. Top and left take precedence when overconstrained.

Format at a local vertical origin. The bottom inset can position an
auto-height element after its children have finished. A pair of resolved
insets can instead supply a definite height. Translate all nested origins
before scheduling them. Clip the resulting paint and hit regions together
and exclude hidden overflow from the document extent.

## Limits

Fixed elements use the viewport directly. Its width is known, but the
height of a raster window is only the requested band. The viewport
bottom and viewport-relative vertical percentages remain unresolved.
Known padding boxes supply both dimensions. Retain the offset ceiling
and the existing process, document and packet limits.

This covers ordinary rectangular block placement. It does not establish
containing boxes for transforms, relative inline fragments, direct flex
or grid items or sticky ancestors. Complex stacking contexts, scroll
containers between owners, auto-sized replaced elements with two
opposing insets, tables and vertical writing need further cases.
No new capability, protocol field, dependency or persisted record.

See [the measurements](../progress.md#absolute-insets) and
[verification](../verification/rendering.md#absolute-insets).

[ADR 267](267-relative-items.md) extends this subset to direct flex and grid items.
