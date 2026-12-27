# 265 · Relative blocks

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Extends [automatic positioning](182-position-flow.md) and the
[sticky collector](214-sticky-flow.md) with a third kind of completed
layer. See [CSS Position 3](https://www.w3.org/TR/css-position-3/#relative-position).

## Decision

Leave the normal flow cursor in place and translate a finished block.
Adding offsets when opening it would move the next sibling, change
margin joining and push text around floats. Apply any transform first.
Move paint bounds, clips, owned text runs, anchors and captured
automatic origins together. Parent clipping happens later. Include
positive painted overflow in the document extent.

Use the existing positioned layer sort for ordinary page blocks. A
relative layer has no sticky travel. Keep the earliest owner of a
duplicate fragment ID and register links before moving paint. Do not
detach a layer across another relative box, a clip, transform, float,
sticky or independent positioning context. Those descendants move
inside their enclosing scene. Retain the existing sticky top when
a percentage has no scrollport basis.

[ADR 266](266-absolute-insets.md) later captures this padding box and
its clip for independently positioned descendants.

## Cost and limits

Store noninitial insets behind one optional pointer. A relative block
keeps an anchor map and two start indices during layout. Nested blocks
can revisit their contents once per ancestor, bounded by HTML depth and
worker fuel. Clamp a displacement on either axis to ±16,777,216 CSS px
to keep accumulated coordinates finite. Hit, memory and paint limits
stay unchanged.

This covers ordinary non-root block, flow-root, flex and grid containers
in horizontal flow. Relative inline fragments, floated and replaced boxes,
individual flex or grid items, positioned containing-block selection
inside a relative box, negative stack levels and full stacking contexts
are outside the subset. Absolute and fixed jobs keep automatic insets.
The change grants no script or network capability.

Run [the offset checks](../verification/rendering.md#relative-blocks).

[ADR 267](267-relative-items.md) extends this subset to direct flex and grid items.
