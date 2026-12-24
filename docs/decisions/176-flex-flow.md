# 176 · Single-line flex

**Offline fixtures · 2026-12-23 · M6 · X1, R04–R09, S03, V01–V04**

[ADR 232](232-flex-layout.md) later adds gaps, alignment and automatic
cross margins on top of this row, and replaces the sorted shrink below
with a [bounded general resolver](232-flex-layout.md#flexible-lengths).

## Box generation

[CSS Display 3](https://www.w3.org/TR/css-display-3/#the-display-properties)
defines a flex inner role with a block default. Keep three computed
variants, including run-in and the legacy standalone spelling
`inline-flex` for `inline flex`. Reject conflicting roles as a unit.
Apply [blockification](https://www.w3.org/TR/css-display-3/#transformations)
after inheritance, including to children reached through contents
wrappers. Stop at each box. A run-in inside flex becomes a block item.
A flex box in an ordinary run-in becomes inline flex. A run-in flex
container itself moves as one [atomic box](171-atomic-flow.md).
Preserve hidden and metadata suppression and all HTML defaults.

Follow [Flexbox §4](https://www.w3.org/TR/css-flexbox-1/#flex-items)
for one horizontal line of in-flow items. Reuse the [box child list](../../crates/engine/src/styled/visit.rs)
from table repair and the [source plan](166-run-in.md) for numbering,
first IDs and link order. Group contiguous text, including across
comments and suppressed elements. Drop a whole anonymous group only
when the surviving text contains just spaces, tabs or normalized line
breaks. Individual text nodes keep their inherited fonts and links.
Creating one item per node would introduce extra shrink boundaries.

## Sizing

Share the [intrinsic pass](171-atomic-flow.md#width-and-line-fitting)
with inline blocks. Use the existing formatter to measure each item's
unbreakable minimum and preferred lines. Use the first source node of
each group as its per-layout key. A completed row contributes its summed
bounds to the enclosing probe. A table cell reads those bounds for
both of its track probes. Resolve each image once per layout. A second
formatter could disagree on break opportunities, and remeasuring each
subtree at every nesting level would multiply work.

For the default [initial flexibility](https://www.w3.org/TR/css-flexbox-1/#flex-initial),
keep positive space after preferred widths for automatic horizontal
margins or leave it at the end. Start each item at its declared width
or preferred content width. Cap its minimum by that basis. Keep the
image's natural width available when the percentage basis is indefinite.
Other cyclic percentage contributions use the atomic estimate.
Resolve percentages again at placement. Even a definite item width can
shrink, so withhold it as a container query basis during the cascade.

To [resolve negative space](https://www.w3.org/TR/css-flexbox-1/#resolve-flexible-lengths),
subtract margins, borders and padding first. Every unfrozen item
retains the same fraction of its basis. Sort positive bases by decreasing
minimum-to-basis ratio, then freeze each item whose floor exceeds
that share and subtract its minimum from available space. Stop when the
next floor fits. This costs one temporary vector and O(n log n) work
for an overflowing row. It avoids a full scan per frozen item. Never
wrap the row or compress below the remaining minima.

## Placement and limits

Use one [cursor](../../crates/engine/src/styled/flex.rs) per open row on
the visit stack. Give each item an independent content block. Keep
the first item's first line for [baseline alignment](https://www.w3.org/TR/css-flexbox-1/#flex-baselines)
with a border-bottom fallback for a box without a line. Use the definite
container height or the tallest natural margin box. Stretch automatic
border boxes within their margins. A definite line can resolve further
percentage heights before formatting children. An automatic line
stretches decoration and direct pictures after layout without a second
descendant reflow. Interleave each decoration with its descendants in
one pass to preserve overlapping paint and reverse hits. The temporary
item buffer can move content once at each enclosing depth.

At this revision the subset left cross-axis auto margin distribution, further
percentage reflow after stretch, intrinsic aspect-ratio transfers,
general table wrapper sizing, vertical text, reordering, wrapping and
flex properties open. Tables keep their own box inside the assigned
slot. Keep existing document, font, hit, guest memory and fuel limits.
There is no change to dependencies, UI, isolation, public access,
scripts or distribution.

## Grid items inside a flex line

A flex cursor already assigns its item a content box after shrink.
Opening an ordinary second block would resolve the declared width again
and lose the assignment. Open [grid rows](177-grid-flow.md) directly
on that block before scheduling children. Close them before resuming
the row. The intrinsic pass stores the item bounds and leaves placement
to the final pass. This preserves the one-lookup image rule through
nested tables and prevents child visits without an open grid.

## Verification and rollback

Keep the [16 paired calls](../../tests/wpt/README.md#display-selection)
and both [ADR 116](116-display-vectors.md) controls. Check [geometry,
replay, guest and cost](../verification/rendering.md#offline-display-vectors)
separately. Recheck both [fixed pauses](071-paint-checkpoint.md) on
integration. Revert grammar, layout, styles and expectations together,
restore the 16 known failures and rebuild the guest. No migration.

[ADR 230](230-box-limits.md) adds item limits to the shrink calculation.
