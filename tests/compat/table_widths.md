# Authored table widths

One matrix fixes **35** original tables for
[ADR 256](../../docs/decisions/256-table-widths.md). No case comes from WPT.

One observation passes when the first word of every cell starts at its listed
left edge at 600 px. Chrome put each within one pixel of it on 2026-12-26, with
the same font family. Names must be distinct. No filters or skips. A mismatch
or crash fails the run.

[The cases](../../crates/engine/tests/table_widths/cases.rs) cover content,
declared and percentage columns, surplus and shortage, column elements and
groups, wide headings, limits, padding, spacing, box sizing and nesting.
[Controls](../../crates/engine/tests/table_widths.rs) check totals at 350 widths and
hostile sizes. [Guest checks](../../crates/isolator/tests/table_widths.rs)
require byte equality with native replies. Neither adds rows.

At `70f0733` 10 of 35 matched. [Revision 1.09](../../docs/progress.md#table-widths)
matches all 35. The [span cases](table_spans.md) "deficit by content" and "narrow
spans first" changed with the rule, to what Chrome measures.

## Fixed tables

The [fixed table tests](../../crates/engine/tests/fixed_tables.rs) use
eight pixels per scalar, a 600 px viewport, a 300 px table and no padding
or spacing unless declared. The first row, columns, spans, zero widths,
explicit inheritance, fallback to automatic layout, empty and populated
column groups and percentages with
edges each have geometry assertions. The fractional comparison allows
one Chrome layout unit (1/64 px). The [guest test](../../crates/isolator/tests/table_widths.rs)
checks complete v4 replies with all four style masks at three offsets and
link hits either side of a column edge. These regressions add no rows
to the 35 automatic cases.

## Automatic spanning cells

[Native regressions](../../crates/engine/tests/table_widths/spanning.rs)
cover wrapping and unbreakable headings, empty tracks, equal spans in both
row orders, percentages of different bases, zero shares and surplus.
[Paint checks](../../crates/engine/tests/table_borders/controls.rs)
compare separated and collapsed tables before and after adding a covered
column and require both anchors. The [isolated renderer](../../crates/isolator/tests/table_widths.rs)
must agree with native output for all four style masks and three offsets,
with the link at the compacted column boundary. These are supplementary
checks outside the 35 original width cases.
