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
