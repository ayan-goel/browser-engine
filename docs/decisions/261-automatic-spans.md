# 261 · Automatic spanning cells

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Refines [automatic widths](256-table-widths.md) and the column selection
in [span placement](233-table-spans.md#span-placement). The distinct
[fixed algorithm](260-fixed-tables.md) still keeps all charged positions.

## What takes space

Keep each column where a cell starts or a column or group specifies a
positive width. An unsized column wholly under a span and an unused
trailing column add no gap. Counting every column element made a table
with a trailing empty column narrower inside.

Use one prefix count to map old boundaries to new ones for cells, column
groups and columns together. An empty layer still carries its fragment
target. It cannot style the next column. The temporary vector has one
entry per position plus one, bounded by the column elements, cells and
charged span slots. This avoids sorting cell starts and searching them
for every boundary. It can cost more space for a sparse, very wide span.

## What makes a column wider

Settle the narrowest spans first, then work from left to right. Sorting
only by length let row order decide which overlapping cell distributed
its percentage first. A track assigned zero percent remains distinct from
an automatic column. Otherwise it can absorb all surplus space.

Keep the minimum needed for unbreakable content. The preferred width of
wrapping text does not enlarge a column with only a declared length.
Check each percentage against the span's width even if earlier content
made its preferred width larger. If no unsized column remains, measure
the preferred width of a wrapping span with percentage columns flexible.
Copy just that span's tracks for this calculation. A definite width on
the span still supplies a basis for percentages. All extra positions
remain subject to the same [slot budget](233-table-spans.md#span-placement).

## Evidence and scope

The [regressions](../../tests/compat/table_widths.md#automatic-spanning-cells)
pin dimensions, link hits and column paint. The
[comparison](../progress.md#automatic-spanning-cells) checks horizontal
positions only. It does not establish general table compatibility, vertical
writing or correct rendering of every border conflict. No scripting,
network, persistence or dependency change.
