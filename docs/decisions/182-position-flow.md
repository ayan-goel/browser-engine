# 182 · Automatic positioned boxes

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 265](265-relative-blocks.md) adds relative blocks without changing
the automatic insets of the original absolute and fixed jobs.

[ADR 266](266-absolute-insets.md) adds explicit insets and the padding
box of supported relative ancestors to that original scheme.

## Cascade and scope

Extend [fixture styles](009-styles.md) for [CSS Position 3](https://www.w3.org/TR/css-position-3/#position-property)
with static, absolute and fixed. Static is initial and non-inherited.
Resolve the scheme independently of display. Use the outer role before
[blockification](https://www.w3.org/TR/css-display-3/#transformations)
for the static point, even after explicit inheritance. The private
[scheme and origin](../../crates/engine/src/css/position.rs) share one
byte. Suppressed and boxless elements contribute no positioned box.
Keep exceptional contents adjustments and metadata suppression.
A positioned box takes precedence over ordinary run-in inlinification.
Its children start a fresh sequence. A percentage width cannot claim a
static ancestor's content width for container units during cascade.

This supersedes the two position skips in [ADR 116](116-display-vectors.md)
only. Reapply inline declarations on one target per group, including
the initial position assignment, all 17 display changes and both clears.
Keep [the upstream files](../../tests/wpt/README.md#display-selection)
unaltered and inert. Count only the original two callers. No CSSOM,
scripting, float support or general conformance claim.

## Placement

Bind owners in source order before measuring any box. On encountering a
positioned child, skip its subtree in intrinsic probes. During placement
save the current block origin and pending gap without consuming the gap.
For existing inline content, carry a zero-advance point with the preceding
word through line fitting. An inline origin uses the pen on that line.
A block origin uses the start of the next line. A direct flex or grid
child uses the container's content start and never claims an item slot.
Translate points with [child scenes](181-nested-cost.md), including
nested atomic boxes. A source index restores sibling order after table
header movement. Avoid deriving order from node handles or map iteration.

The [positioned work list](../../crates/engine/src/styled/position.rs)
runs after ordinary flow. Each independent subtree uses the existing
iterative traversal for intrinsic sizes and final placement. Skip
nested positioned boxes until their parent has a used width. Reuse
the image result between passes. For ordinary non-replaced boxes use
[CSS 2.2 §10.3.7](https://www.w3.org/TR/CSS22/visudet.html#abs-non-replaced-width)
with all insets auto and zero auto margins. Subtract the static offset,
edges and margins from available width and clamp to the intrinsic
interval. Resolve percentages against the nearest positioned padding
box for absolute and the viewport for fixed. Preserve existing image
and table sizing. An independent box contains its children's margins.
Keep absolute overflow scrollable without changing sibling positions.
Absolute descendants of a fixed box share its viewport attachment.

Do not invoke layout recursively or measure positioned descendants in
each ancestor's probe. Sorting sibling points costs at most O(n log n)
for n positions. The work list, points and source ranks are linear in
the visible positions. Temporary child scenes carry two extra vector
headers. Ordinary scenes allocate neither vector. [ADR 185](185-scene-storage.md)
replaces those two headers with one tagged slot after integration.
Existing document, font, image, geometry, paint, hit, worker and guest
limits remain in force.
A rejected frame or cancelled replay publishes no partial output.

## Paint and hits

Append positioned boxes above ordinary content, in source order with
each subtree contiguous. Keep inert hit surfaces even on transparent
positioned boxes so clicks cannot pass through to earlier links. Keep
the original link order for focus and first ownership for anchors.
After placement no point or node handle remains in the scene. Retain
only sorted fixed item ranges, avoiding a flag on every display item
or a second copy of the display list. A binary search selects the
attachment on scroll. Callers must retain the layout's item order.
Use `Scene::default()` for scratch construction because placement data
is private. Ordinary scene dumps retain their previous fields.

For [replay](../../crates/engine/src/paint.rs) apply the same scroll to
both bounds and clip. Use [hit_test_scrolled](../../crates/engine/src/layout/display.rs)
with a clipped viewport point and offset in CSS pixels. The original
`hit_test` takes unscrolled coordinates. Fragment and link bounds remain
at scroll zero. A [v4 window](094-page-packets.md) slices the original
document painting. Treating each band's offset as viewport scroll
would duplicate fixed elements where adjacent bands join. Keep the
existing wire contract and test viewport scroll separately on retained
native scenes. No new reader input, system UI or service operations.

### Reader input

The [native event path](../../crates/browser/src/reader/event.rs)
clips the point and undoes zoom before the scene considers scrolling.
Adding scroll in the viewport would direct clicks on fixed boxes into
the document beneath. For keyboard focus, ask the scene for a scroll
target only when the first visible link fragment moves with the
document. The existing link bounds accessor still reports unscrolled
geometry, including fixed fragments. No navigation or URL rule changes.

## Limits and rollback

[ADR 214](214-sticky-flow.md) later adds sticky page offsets and
nonnegative sibling stack levels. The limits below describe the
original automatic-inset slice.

Only horizontal left-to-right automatic insets and default stacking
are covered. No explicit inset, relative or sticky offset, z-index,
transformed containing block, vertical percentage basis or general
static-position rectangle. Inline points can split shaping and use
the pen before a pending collapsed separator. Complex baseline offsets,
anonymous table repair around positioned children, whitespace trimming
across boundaries and all interactions of moved run-ins remain outside
the evidence. Table fitting uses the existing wrapper algorithm. The
fixture API supplies width only. Document bands cannot model scrolling
a separate viewport or pinning an element across a multi-band viewport.

Repeat the [offline checks](../verification/rendering.md#automatic-positioned-boxes).
Revert the cascade, geometry, replay, tests and two result changes
together to restore the prior fallback. Rebuild the guest and verify
both unchanged [paint observations](071-paint-checkpoint.md). No
persistent state, dependencies, grants or gate changes.
