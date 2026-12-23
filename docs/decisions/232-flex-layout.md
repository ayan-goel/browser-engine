# 232 · Flexible box layout

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, S03, V01–V04**

Extend the [single flex row](176-flex-flow.md) in ordered slices. Each
slice keeps one formatting pass per item and the same source order.

## Computed values

Follow [Box Alignment](https://www.w3.org/TR/css-align-3/) for `gap`,
`row-gap`, `column-gap`, `justify-content`, `align-items` and `align-self`.
Accept [single keywords](../../crates/engine/src/css/flex/parse.rs), first
baseline and nonnegative lengths or percentages. Reject safe, unsafe, last
baseline and calculations as whole declarations. A partial parse would
silently change where overflow goes. Compute normal gaps as zero, their
used value in both supported modes.

Store the values behind one [optional pointer](../../crates/engine/src/css/flex.rs)
in the extension already used for gradients and transforms. An element
without these properties allocates nothing and its inline style keeps
its size. Inline fields would charge every element. A side map would
need its own lifetime and inheritance rules. A reset with no earlier
flex value also allocates nothing.

## Main axis

Subtract gaps and fixed edges before sizing, so shrinking leaves room
for both. Positive free space goes first to automatic margins, then to
[justify-content](../../crates/engine/src/styled/flex/justify.rs). End and
center keep a negative remainder and overflow the start edge, as
specified for the default overflow alignment. The space modes never
overlap items and fall back to the start edge. Fixed gaps count toward both
intrinsic widths. Percentage gaps count as zero until the width is known.

## Cross axis

A line's height and shared baseline are known only after its last item.
When every item stretches, keep the existing direct path. Otherwise give
each item [its own scene](../../crates/engine/src/styled/flex/align.rs) with
a zero origin, as [grid rows](177-grid-flow.md) do, and append it once at
its final position. Appending moves text, clips, anchors, links and
static origins together. Shifting ranges in the shared scene would miss
anchors, which have no positional index. A second layout pass would
multiply work at each nesting level.

An automatic cross margin suppresses stretch and absorbs only positive
space. Baseline items share the largest ascent, and the line includes
their combined extent. A box without text uses its bottom border edge.

## Order

Decorate and append items in source order whatever their coordinates.
Paint, reverse hit testing, link indices, Find and the
[accessible projection](219-reader-projection.md) all read that order.

## Implicit grids

Apply only the row gap to [implicit rows](177-grid-flow.md). Subtract gaps
before sharing surplus height and add one between placed rows, on both
the streamed and retained paths. An automatic height resolves percentage
gaps to zero. The single column has no column gap.

## Limits

Positioned children keep their static origin at the content start.
Grid item alignment stays open. Overflow still applies only to
[ordinary blocks](212-overflow.md). Items receive no percentage reflow after
stretching. The document, font, hit, geometry, memory and fuel limits
are unchanged, as are the UI, permissions, network, scripts and distribution.

## Verification and rollback

Run the [matrix and controls](../verification/rendering.md#flexible-box-layout).
To roll back, remove the flex extension, cursor changes and grid gap
together and rebuild the guest. No stored state changes.
