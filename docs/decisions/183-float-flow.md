# 183 · Horizontal floats

**Offline fixtures · 2026-12-23 · M6 · X1, R04–R09, S03, V01–V04**

## Cascade and evidence

Apply [CSS 2.2 §9.5](https://www.w3.org/TR/CSS22/visuren.html#floats)
and [CSS Display §2.7](https://www.w3.org/TR/css-display-3/#transformations)
to left and right floats. Keep the computed side even on a boxless
element or a flex or grid item. Resolve inheritance before blockifying
display, so an explicit display inheritance sees its parent's adjusted
role. An independent child context does not inherit the parent's float
unless requested. Map revert and revert-layer to none in the current
unlayered cascade without UA floats. Revisit that mapping with layers
or UA changes. Fit the three typed values into the spare high bits of
the spacing byte. Preserve all white-space modes and trim flags.

[ADR 116](116-display-vectors.md) originally skipped four scripted
callers. Replace only the two float skips with a [Rust translation](../../crates/engine/tests/wpt/affected.rs)
of the source at the unchanged pin. Set the side on the original
target, replace its display declaration 17 times in order and remove
the properties in order. Recompute after each edit, including a final
unfloated inline control. Counting the inner loop separately inflates
the denominator. Keep positioning skipped. This checks computed
styles through DOM attribute edits. CSSOM and the script harness remain
outside the observation.

## Placement

Reuse [atomic measurement](171-atomic-flow.md) to shrink auto content
width between the unbreakable minimum and preferred width, subtracting
horizontal insets and margins from the containing width. Set auto margins
to zero. An earlier float can force a later one down without squeezing
its preferred width. The same iterative visits supply descendant widths,
image lookups, anchors, link indices and independent child scenes. Place
a float when its margin box is known. An ordinary atomic inline instead
waits for the line baseline. Keep width-dependent data local to this layout.

Store the horizontal edge changes on each side in ordered maps, allocated
only when the context receives a float. Successive tops are nondecreasing.
The new edge hides any earlier changes on its side until its bottom.
Two boundaries per float suffice. A blocked box jumps to the next change,
so a giant height or a zero strut never requires pixel stepping. Each
lookup costs logarithmic time in the number of boundaries. Signed margins
and overflow can revisit prior bands. Existing document, paint, geometry,
memory, fuel and reply limits apply without a new cache or callback.

Fit following line groups in the remaining interval. Once final height
is known, check lower floats that start inside the line, preserving the
whole group on conflict. Keep normal blocks in the same coordinate space.
At an independent block boundary place the new block below outstanding
floats and include its own float bottoms in natural height. A fixed
height can still overflow. This extends [ADR 155](155-flow-root.md).
Paint floated boxes above subsequent ordinary block backgrounds. Rebase
their text indices immediately, deferring their items within the context.
The extra items buffer costs space proportional to floated output.

## Interaction with automatic positioning

Apply [CSS 2.2 §9.7](https://www.w3.org/TR/CSS22/visuren.html#dis-pos-flo)
before inheriting the computed side into descendants. A winning absolute
or fixed scheme makes the computed float none, even if a float declaration
has higher importance. Position and float have independent cascades.
Use one display adjustment for either reason to blockify a box.
A positioned parent still contains the floats of its own children
when determining its automatic height. Deferring their final placement
until after closing the parent would leave its hit area too short.

The [combined guest test](../../crates/isolator/tests/mixed_contexts.rs)
switches an empty link between a right float and a fixed overlay.
Require the correct pixels and destinations across each horizontal
coordinate and both sides of the 30 px lower edge. Blocking the sheet
removes the area in both attribute modes.

## Scope and conflicts

Leading floats in horizontal left-to-right flow only. Finish preceding
inline content before a later float. No retroactive line fitting, clear,
logical sides, shapes, positioning, full stacking order for overlapping
ink or general negative-margin repair. A line crossing a later float
can move as a unit instead of rebreaking or recomputing tab stops.
Independent blocks do not seek a narrow space beside an existing float.
Nested intrinsic contributions follow the fixture line builder, including
its cyclic-percentage and kerning approximations. No general combinations
of run-in movement, anonymous table repair or complex ruby are claimed.

The [MDN tile control](084-mdn-delegation.md) has 16 left floats each
one quarter of the 304 px body. The last tile moves to (236, 308).
Check all pixels with inert HTML, without executing the page. The
worker's event checks require separate verification. No input, policy,
permissions, network, scripts, UI or distribution gate changes.

Repeat the [fixture checks](../verification/rendering.md#horizontal-floats),
including both fixed paint observations after integration. Roll back
the cascade, layout, tile expectations and two whole-call counts
together, then rebuild the guest. No persistent state changes.
