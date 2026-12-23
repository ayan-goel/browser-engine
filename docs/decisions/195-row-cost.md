# 195 · Block edge costs

**Offline · 2026-12-23 · M6 · R05–R06, R08–R09, S03, V01–V04**

## Decision

The [integrated Mac replay](../../benchmarks/short-layout.md#integrated-comparison)
showed a repeated-row regression even though the measurement callback
alone got faster. On the [Linux profile](../../benchmarks/row-cost.md#profile)
each block opened by expanding two sets of four lengths. Closing
expanded all four margins again to read just one. This identifies
avoidable work independent of the cause of the Mac regression.

Keep the [packed tags](180-line-normal.md#storage), [box-sizing
rules](188-box-sizing.md) and public length accessors. In the
[computed style](../../crates/engine/src/css/lengths.rs), compare both
axis tags with the same encoding used to store two auto lengths.
Neither has a declared size to reduce. In [block layout](../../crates/engine/src/styled/boxes.rs)
skip only that conversion. Apply any width supplied by positioning or
grid layout and keep auto height, image sizing and placement unchanged.

When all eight edge tags denote pixels, take the computed coefficients
directly. This includes nonzero and signed edges. An auto side,
percentage or calculation on either group takes the ordinary resolution
path for both, using the current parent width. Keep auto distinct from
a zero margin for horizontal alignment. Decode only the bottom margin
on close and resolve it against the restored parent. Use the same unit
table as the full accessors, including signed and clamped calculations.

## Alternatives and rollback

Returning eight tagged lengths even on the pixel path kept two calls
and intermediate copies in the Linux release probe. Carrying the bottom
margin through the subtree would add storage to the traversal stack.
The chosen path adds tag checks on mixed boxes and inlines the common
case. It leaves computed styles and visit storage unchanged. No new
cache, callback, dependency, budget, public access or gate change.

Retain the repeated-row savings with a recorded [guest tradeoff](../../benchmarks/row-cost.md#allocations-and-guest-work).
Color used about 1.2% more fuel at both widths. The other 14 requests
used less. Keep the two failed paint observations visible for integration.
The guest budgets and fixed test positions remain independent checks.

To roll back, restore the three engine files from `df839db` together,
rebuild the guest and repeat the [controls](../verification/rendering.md#block-edge-costs).
No state migration is needed. See the separate [Apple Silicon comparison](../../benchmarks/row-cost.md#isolated-apple-silicon-comparison)
against the same engine tree.
