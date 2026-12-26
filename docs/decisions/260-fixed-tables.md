# 260 · Fixed tables

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Extends [table widths](256-table-widths.md) and the
[span grid](233-table-spans.md).

## Decision

Use [CSS 2.2 fixed layout](https://www.w3.org/TR/CSS22/tables.html#fixed-table-layout)
when a table has both a non-auto width and `table-layout:fixed`.
The initial value is auto. Keep the computed value on the cascade stack
so an explicit inherit works even through a parent without a table box.
Anonymous wrappers start at auto.

A fixed table uses column widths, then cells in the first visual row.
[Revision 1.12.1](../progress.md#column-groups) limits column-group widths
to groups without child columns. A length on a column wins over the first cell. Two percentages
use the larger, keeping the column on a tie. A spanning length splits
after subtracting the gaps it covers. A percentage splits directly. Include
padding and borders for a single content-box cell when its percentage wins.

Reserve lengths first and let them widen the table if necessary. Scale a
percentage total above 100 down to 100 before adding edges, then shrink
the resulting widths together to fit. Unspecified columns take equal shares
of any surplus. With none, expand the lengths in proportion, then percentages
if there are no positive lengths. All-zero columns share any remainder.

## Cost and limits

Reusing the automatic algorithm would allow a long word or a later width
to move earlier columns. Instead, skip intrinsic text measurements for the
grid, retaining caption measurements and the sizing pass for descendants
such as inline blocks. Later rows can add columns and text can overflow.
The extra positions under a span each use the existing slot budget before
allocation. Only the automatic path drops positions without a cell start.

Keep the existing limits on column elements and border styles. This covers
pixel and percentage column and cell widths. Mixed calculated cell widths
remain outside this rule. No new dependencies, permissions or network access.

## Evidence

See the [fixed table regressions](../../tests/compat/table_widths.md#fixed-tables)
and the [progress entry](../progress.md#fixed-tables). Reverting this slice
restores the automatic algorithm for every table.
