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

## Flexible lengths

Implement [§9.7](https://www.w3.org/TR/css-flexbox-1/#resolve-flexible-lengths)
in one [line function](../../crates/engine/src/styled/flex/line.rs) that knows
nothing about boxes or axes. It reads a base size, two limits and two
factors and writes a used size. [Size limits](#size-limits) enter only
through those two fields.

This replaces the sorted shrink from [ADR 176](176-flex-flow.md#sizing). With
growth, both limits and factors below one, sorting a single ratio no
longer gives the specified result. Each pass scans the line and freezes
every item on the violating side. A line of 4,096 mixed floors settles
exactly. Stop after 64 passes, so crafted limits cannot make the work
quadratic. The clamped sizes then stand and the line may miss its
width. No temporary vector is needed.

Cap the automatic minimum by a definite width, never by the flex basis,
as specified. Thus `flex: 1` columns stay as wide as their longest word.
In the intrinsic pass, bound a contribution from above by the base size
if the item cannot grow and from below if it cannot shrink. Form controls
keep their natural width as a floor.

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

[ADR 264](264-item-order.md) changes placement and paint for explicit
orders. The original behavior below still applies to equal orders.

Decorate and append items in source order whatever their coordinates.
Paint, reverse hit testing, link indices, Find and the
[accessible projection](219-reader-projection.md) all read that order.

Reversal follows from the same rule. [Placement](../../crates/engine/src/styled/flex/justify.rs)
walks items in source order and subtracts from the far edge, so nothing
downstream sees a reordered list. Physical margins swap roles along the
reversed axis. `start` keeps its writing-mode edge and `flex-start` moves.
Safe fallback for an overflowing space-around or space-evenly line uses
`start`, and space-between uses `flex-start`.

## Columns

A column inverts what is known in advance. Its [widths](../../crates/engine/src/styled/flex/column.rs)
are final before formatting, but its bases are content heights. Format
each item once at its used width in its own scene, then run the same line
function on heights and append. The automatic minimum is the measured
content, capped by a declared height.

Growing such an item stretches its box and decoration without laying
out its children again. Some items never needed their contents. In a
column of definite height, an item with a definite basis and an explicit
minimum, such as `flex:1;min-height:0`, [waits](../../crates/engine/src/styled/flex/column.rs)
until the others are formatted. The column then settles, and the item is
formatted once with its flexed height as definite. Percentage children
and nested centered boxes fill it. Append in source order as before.

An item with an automatic minimum must be measured first, so its children
still see only a declared height. Specified layout formats it twice. That
cost doubles with each nested column, so this case stays open. Controls paint their face while formatting, so
their height never flexes. A nested flex box with a declared height
counts that height as content. These gaps stay open.

The intrinsic width of a column is its widest item, without gaps.

## Wrapping

[Break rows](../../crates/engine/src/styled/flex/wrap.rs) before formatting,
from sizes the intrinsic pass already produced. Compare each item's base
size after its limits, as specified, then size every line separately. An
item wider than the row takes a line alone. A small relative tolerance
keeps equal fractions together. The work is linear in the items.

[Stack the lines](../../crates/engine/src/styled/flex/lines.rs) after their
items are formatted, since heights are unknown until then. Every wrapped
container uses the per-item scenes above. A wrap-reverse container
subtracts line offsets from the bottom, like a reversed main axis, and
still appends in source order. The first source line gives the baseline.
The minimum intrinsic width becomes the widest single item. The preferred
width remains one unbroken line.

Keep columns on one line. Without a definite height a column never
breaks. With one, breaking needs content heights first and then a second
format of stretched items at each line's width.

## Size limits

[Box limits](230-box-limits.md) fill in both limits of the line function,
which follows the specified loop. Freeze inflexible items, share the
space, clamp, then freeze the side with the larger total violation and
repeat. This replaces the sorted shrink of ADR 230. That sort was exact
for shrinking but had no counterpart for growth with both limits. Its
500 generated rows now check the shared loop. Keep the base unlimited,
since shrinking weighs by it, and compare limited sizes when breaking.

An explicit minimum on the main axis replaces the content floor, even
below it. A maximum caps that floor. On the cross axis, limits bound
stretched and fitted sizes. A minimum or maximum container height makes
an automatic column length definite only where it changes the natural
one. Intrinsic contributions apply the flex base bounds first, then the
limits, and compress replaced items with a percentage maximum.

## Implicit grids

Apply only the row gap to [implicit rows](177-grid-flow.md). Subtract gaps
before sharing surplus height and add one between placed rows, on both
the streamed and retained paths. An automatic height resolves percentage
gaps to zero. The single column has no column gap.

## Limits

Positioned children keep their static origin at the content start.
Grid item alignment stays open. Overflow still applies only to
[ordinary blocks](212-overflow.md). The `order` property followed in [ADR 264](264-item-order.md). Measured items receive no percentage reflow after
stretching. The document, font, hit, geometry, memory and fuel limits
are unchanged, as are the UI, permissions, network, scripts and distribution.

## Verification and rollback

Run the [matrix and controls](../verification/rendering.md#flexible-box-layout).
To roll back, remove the flex extension, cursor changes and grid gap
together and rebuild the guest. No stored state changes.
