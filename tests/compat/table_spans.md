# Authored table spans

The [matrix](../../crates/engine/tests/table_spans.rs) fixes **24**
distinct local HTML tables. Each has a unique name and source. One
observation is every text run with its position in reading order, plus
the document height. Expected values are literals worked out by hand from
10 px advances and 20 px lines in a 320 px viewport. No filtering or
skips. A mismatch, crash or timeout fails the run.

| Group | Cases | Distinction |
| --- | ---: | --- |
| Column spans | 7 | Fit, widening, deficit by content, narrow spans first, definite columns and wrapping |
| Row spans | 6 | Carried columns, tall contents, definite rows, zero rows and group ends |
| Both axes | 3 | A square span and two overlaps |
| Values | 6 | Zero, negative, trailing text, malformed and huge numbers |
| Structure | 2 | Reordered footer and an attribute on a non-cell element |

## Cell alignment

A second [matrix](../../crates/engine/tests/table_align.rs) fixes **20**
cases under the same rules. They cover each keyword, definite heights,
padding, two font sizes, multiple lines, a cell with no line, the
CSS-wide keywords, rejected values, row spans and inline boxes. The font
offset comes from the pinned ascent and descent, as the source explains.
Keep this count separate from the 24 span cases.

## Border spacing

A third [matrix](../../crates/engine/tests/table_borders.rs) fixes **16**
cases. Each also matches the size of the table's background. They cover
one and two values, relative lengths, inheritance and resets, rejected
values, spans, definite widths, groups and columns. Keep this count
separate as well.

## Collapsed borders

A fourth [matrix](../../crates/engine/tests/table_borders/collapse.rs)
fixes **18** cases. One observation is every pixel at both 160 and 1,024
px, compared with painted blocks at coordinates worked out by hand. The
cases cover even and odd widths, each kind of conflict, ties, spans,
ignored padding and spacing, backgrounds, inheritance, resets and
rejected values. Keep this count separate.

## Separate controls

[Native controls](../../crates/engine/tests/table_spans/controls.rs)
compare pixels with ordinary blocks at written-out coordinates, then
check layers, links, targets, reading order and nested tables.
[Limits](../../crates/engine/tests/table_spans/limits.rs) cover the
column clamp and the shared slot budget. [Guest controls](../../crates/isolator/tests/table_spans.rs)
require byte equality with native replies under each style mask. None of
these adds rows here. See [ADR 233](../../docs/decisions/233-table-spans.md).

## Results

At `099e3ef` 7 cases passed and 17 failed on Linux debug. No crashes or
skips. [Revision 0.95-table.1](../../docs/progress.md#table-spans) passed
24 of 24 in debug and release.

At revision 0.95-table.1 4 alignment cases passed and 16 failed.
[Revision 0.95-table.2](../../docs/progress.md#cell-alignment) passed 20 of 20
in both profiles.

At revision 0.95-table.2 2 spacing cases passed and 14 failed.
[Revision 0.95-table.3](../../docs/progress.md#border-spacing) passed 16 of 16
in both profiles.

At revision 0.95-table.3 7 collapse cases passed and 11 failed.
[Revision 0.95-table.4](../../docs/progress.md#collapsed-borders) passed 18 of 18
in both profiles.
