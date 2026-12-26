# 256 · Table widths

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Replaces the width rule of [ADR 233](233-table-spans.md) and extends
[HTML defaults](247-html-defaults.md).

## Problem

Extra width went to all columns in equal parts, a declared width was a hard
minimum, and a percentage on a cell did nothing. Full-width tables with a narrow
fixed column or percentages, which older pages use for their whole layout, came
out wrong. On 600 random tables 389 had a cell elsewhere than Chrome.

## Rule

CSS 2.2 leaves this open. Follow [CSS Tables 3](https://www.w3.org/TR/css-tables-3/#width-distribution-algorithm)
where browsers agree with it.

- Each column has its longest word as a minimum and a wish: its declared width,
  a percentage of the table, or all its text on one line.
- Between those, a table first meets percentages, then declared widths, then
  text. A table too narrow for the next step shares what it has in proportion.
- Surplus goes to flexible columns by their content, else to declared ones, else
  to percentages.
- Percentages count up to 100 in column order. An automatic table grows until
  each holds its content, within the space it has.
- A group length applies to each child column with auto width. An empty
  group supplies one implicit column and can give it a percentage too.
  [Revision 1.12.1](../progress.md#column-groups) corrects the earlier
  rule that copied group percentages to every auto-width child.
- A cell over several columns shares what they lack by the same rule,
  with [ADR 261](261-automatic-spans.md) handling percentages and wrapping. If only
  its first column holds other cells, its width does not fix that column.

A declared cell width may now shrink to the longest word. CSS 2.2 calls it a
minimum, but browsers do not. [ADR 260](260-fixed-tables.md) adds a separate fixed layout.

[The columns](../../crates/engine/src/styled/table/track.rs) are divided in a few
passes over their list, so the cost still grows with the number of columns and
cells only. In the sandbox a bordered table of 2,000 cells costs 3% less.

## Result

On 600 random tables without spans none differs now, with column groups 10 of
700, and with spanning cells 8 of 500, all with percentages under a wide cell. No
new dependency, permission, resource or limit.
