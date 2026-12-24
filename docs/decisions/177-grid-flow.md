# 177 · Implicit grid rows

[ADR 243](243-grid-tracks.md) adds explicit tracks, placement and alignment.

**Offline fixtures · 2026-12-23 · M6 · X1, R04–R09, S03, V01–V04**

## Roles and items

Use [CSS Display 3](https://www.w3.org/TR/css-display-3/#the-display-properties)
for the grammar and [CSS Grid 1](https://www.w3.org/TR/css-grid-1/#grid-containers)
for the independent formatting context. Preserve block, inline and run-in
as distinct outer roles. Accept the legacy `inline-grid` only on its own.
None of the eight [pinned spellings](../../tests/wpt/README.md#display-selection)
requests explicit tracks. Keep other layout families, HTML defaults and
the separate reader unchanged.

Apply [item blockification](https://www.w3.org/TR/css-grid-1/#grid-item-display)
during the cascade after inheritance. Propagate item status through
`contents` until the next box. Preserve a grid's inner role when changing
its outer display at the root, in a grid or under a plain run-in.
This leaves the DOM, child selectors, counter order, hidden content and
resource discovery intact. A definite container width remains available
for queries, but a percentage item may depend on an overflowing track.
Treat that basis as unknown during style computation.

[Automatic placement](https://www.w3.org/TR/css-grid-1/#auto-placement-algo)
with no explicit tracks, spans or placement rules needs one column.
Use a row for each box and each contiguous run of rendered text. Let
the existing line builder collect that text across comments, suppressed
elements and boxless boundaries. Discard a run that collapses completely.
A row per DOM node would split adjacent words and create phantom tracks.
Ordinary block flow would collapse margins and miss empty stretched items.

## Measurement and placement

Reuse the [atomic intrinsic pass](171-atomic-flow.md) and the same
[visit stack](../../crates/engine/src/styled/traversal.rs). A blockified
item closes its own lines and contributes its outer widths. An anonymous
item can contain several lines. Take the largest minimum and preferred
contributions independently. Fit auto inline and run-in grids at their
destination. Allow the track to overflow a narrow container if the
minimum exceeds the available width. Resolve horizontal percentages
at this used width. Auto horizontal margins on ordinary items take the
space left after fitting the content. Preserve [table probes](172-table-flow.md)
and one picture lookup per visible image per layout, even inside tables.

[Rows](../../crates/engine/src/styled/grid.rs) use a fresh local origin
and separate margins. Auto-height grids place each completed row
immediately. A definite height requires retaining row scenes until
the last item establishes the total natural height. Following
[auto track stretch](https://www.w3.org/TR/css-grid-1/#algo-stretch),
share positive remaining space equally. Never shrink rows into a short
container. Grow ordinary auto-height items with fixed vertical margins.
Auto vertical margins absorb spare height first. Direct images keep
the existing replacement path and intrinsic ratio. Keep fixed sizes.
Paint item decoration behind its contents once the final rectangle is
known, including transparent linked areas. Translate runs, clips, hit
rectangles, overflow and anchors together using atomic scene placement.
Align inline grids to the first row's first line, using the box edge
when no line exists. A [run-in](166-run-in.md) moves as one unit.

## Limits and rollback

The extra measurement pass and per-node widths cost time and memory.
Retaining rows for definite heights costs space proportional to the
actual items and their output. A descendant can move once per enclosing
context, without recursive layout. Keep HTML depth, text, frame, hit,
memory and fuel limits unchanged. Apply the existing intrinsic estimates
for kerning and indefinite percentages. This subset does not rerun
descendants for percentage heights or propagate late stretch into
nested track sizing. No general baseline synthesis, explicit tracks,
gaps, spans, placement or alignment properties, writing modes or
subgrid. No permissions, public activation, scripts or release changes.

Repeat [geometry and replay](../verification/rendering.md#offline-display-vectors)
and both [paint diagnostics](071-paint-checkpoint.md) after integration.
On rollback remove the three roles and layout together, restore the 16
known failures and rebuild the guest. No persisted data changes.
