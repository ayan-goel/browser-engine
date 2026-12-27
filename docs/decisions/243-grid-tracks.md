# 243 · Explicit grid tracks

**Offline fixtures · 2026-12-24 · M6 · X1, R05–R09, S03, V01–V04**

Extends the single column of [ADR 177](177-grid-flow.md) with the tracks,
placement and alignment of [CSS Grid 2](https://www.w3.org/TR/css-grid-2/).

## Two paths

Keep the streamed rows of ADR 177 for a grid that sets none of these
properties. It holds no finished row under an automatic height, so a long
plain list retains nothing. Any grid value, alignment or item placement
selects a [second cursor](../../crates/engine/src/styled/tracks.rs). It
borrows item discovery, content scheduling, scenes and decoration from
the [flex cursor](232-flex-layout.md). Moving plain grids over as well
would leave one path but charge every such list for retained scenes. Forcing
the older grid tests through the new path matched all but one detail: an
`id` target points to the border edge, as in flex, not the content edge.

## Computed values

Accept px, em, rem, percentages, additive calc, nonnegative fr, auto,
min-content, max-content, `minmax()` and `repeat()` in the template
properties, and the same sizes without repetition in `grid-auto-columns`
and `grid-auto-rows`. Automatic repetition needs a definite side on every
track, as specified. Reject named lines, areas, subgrid, `fit-content()`,
dense packing, the `grid`, `grid-template`, `grid-area` and `place-*` shorthands and
safe, unsafe or last-baseline keywords as whole declarations. Dropping only the
unknown part would shift every later track or line number.

[Lists](../../crates/engine/src/css/grid/list.rs) stay compressed and are
shared by every element that a rule matches. An element adds only the font
sizes for its relative lengths. A resolved copy per element would let 40
bytes of CSS allocate 1,000 tracks for each match. The values hang from
the existing optional flex extension, so no ordinary or decorated element
grows. Alignment uses the shared flex keywords. `justify-items` and
`justify-self` add left and right.

## Placement

[Resolve lines](../../crates/engine/src/styled/tracks/areas.rs) before any
sizing. Items with both positions come first, then those locked to a row,
then the rest behind a cursor that never moves back. `grid-auto-flow:column`
swaps the axes. A [bit set per occupied row](../../crates/engine/src/styled/tracks/occupied.rs)
lets the search jump past a conflict. Generated cases match a plain
cell-by-cell search.

## Track sizes

[One sizer](../../crates/engine/src/styled/tracks/size.rs) serves both axes
and knows nothing about boxes. It follows §12.4–12.8, including shares for
spanning items from narrow to wide, fractions from content under an
automatic size, and stretched automatic tracks. Sorting replaces the two
specified loops that freeze tracks or restart, since both settle at the
same level. Restarting as written costs quadratic time on crafted factors.
A test compares both forms.

Columns are final before anything is formatted. Row sizes need contents,
so each item is formatted once at its width and then moved. Rows whose size
cannot depend on contents, such as `minmax(0,1fr)` in a definite height,
settle once the other items are done. Items only in those rows format last
with a definite height, so percentage children resolve and nested centered
boxes fill the row. A plain `1fr` keeps its automatic minimum and must see
the contents first. A second format would close that case at a cost that
doubles with every nested grid. [Flex columns](232-flex-layout.md#columns)
follow the same rule for items with an explicit minimum height.

Percentage rows under an automatic height first act as auto and then
resolve against the result. Percentage gaps stay zero there, as in ADR 232.
A picture with a percentage width does not hold its column open.

## Bounds

A declaration may name at most 1,000 tracks after repetition. A longer one
is rejected as a whole. Automatic repetition stops at the same total and
counts a track as at least 1 px. Numbered lines reach 1,000 tracks to either
side of the first line, and areas beyond are clamped to the edge.

Each document has [65,536 slots](233-table-spans.md) for sizing and again
for placement, the ceiling that table spans already use. Charge every
explicit track, every covered cell after an item's first and every track
skipped to reach a line, before storing any of them. A refused template
falls back to implicit tracks and a refused item to one automatic cell.
Later grids can use the remainder. Implicit tracks are then bounded by the
parsed items plus these slots. Cap track lengths and factors at 16,777,216
so that sums stay finite.

## Limits

[ADR 264](264-item-order.md) adds item ordering. No baseline alignment along the inline axis, writing modes or
overflow clipping on items. Controls and pictures keep their natural size
unless told to stretch, and a control keeps its natural height. Positioned
children keep their static origin at the content start. A percentage height
in a row that depends on contents acts as auto. No UI, permissions, network,
scripts, persistence or distribution changes.

## Verification and rollback

Run the [matrix and controls](../verification/rendering.md#explicit-grid-tracks).
To roll back, remove the grid values, cursor and tests together and
rebuild the guest. No stored state changes.
