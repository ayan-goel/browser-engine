# 233 · Table spans and cell geometry

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, S03, V01–V02**

Extends [ADR 172](172-table-flow.md) and [ADR 178](178-table-roles.md).

## Span placement

Read `colspan` and `rowspan` from HTML `td` and `th` elements with the
HTML rules for non-negative integers. Clamp columns to 1–1,000 and rows
to 0–65,534. Zero rows means the rest of the row group. Any other
malformed value is one. Place each cell in the first free column of its
row, as in the HTML table model. A wide cell may overlap a span from an
earlier row, and both keep their slots. A span never leaves its row group.

[Placement](../../crates/engine/src/styled/table/span.rs) keeps a sorted
list of open row spans instead of a matrix. An author can declare 65
million slots in one tag, so charge every slot beyond the first against
one budget of 65,536 per document before any storage depends on it. A
cell that does not fit becomes 1 × 1 and later cells may still use the
remainder. Failing the whole document would let one attribute hide it.
Ordinary cells cost nothing here because the DOM already bounds them.

[ADR 261](261-automatic-spans.md) refines the original rule below for
automatic tables. [Fixed tables](260-fixed-tables.md) retain all slots.

Create a column only where a cell starts or a column box defines it.
Browsers keep an empty track for the unused part of `colspan=100` above
two cells. Dropping it avoids storage and spacing for nothing, at the
cost of a small difference where such a track would show.

## Widths and heights

After single cells and column boxes, visit spanning cells from narrow to
wide and share any deficit equally among their columns. CSS 2.2
§17.5.2.2 asks for about the same amount per column. Browsers weight by
content instead, so uneven columns under a long heading can differ.
Column groups still apply last.

CSS 2.2 §17.5.3 requires only that spanned rows contain their cell.
Share that deficit equally among rows without a definite height, or
among all rows if every one is definite. Growing only the last row would
need no second pass but leaves one tall row under a sidebar cell.

A table with a row span [settles](../../crates/engine/src/styled/table/settle.rs)
once at its end. Each [finished cell](../../crates/engine/src/styled/table/cells.rs)
remembers its contiguous scene ranges and moves once. No cell is laid
out twice for this and nesting does not multiply the work. All other tables
still paint each row as it closes and retain nothing.

## Paint, links and order

A settled table emits its [layers](../../crates/engine/src/styled/table/layers.rs)
in CSS 2.2 §17.5.1 order below all contents. A row's background covers
every cell that starts in it, including the part in later rows, and
stays out from behind cells carried from an earlier row. A gradient is
sized to the row box, or to the spanned height behind a tall cell.
Column backgrounds stay within their declared tracks. Text runs keep
row-major order by starting cell and links keep source order, so reading
order does not depend on a span.

## Cell alignment

Accept `top`, `middle`, `bottom` and `baseline` for
[`vertical-align`](../../crates/engine/src/css/table.rs). Reject lengths,
`sub`, `super` and the text keywords as whole declarations. The
value affects cells only. Two spare bits beside the dimension units
hold it, so no style grows and an explicit `inherit` works from any
parent.

Until revision 1.02-html.1 an undeclared cell kept the top placement of
ADR 172, although CSS starts at baseline and an HTML UA sheet at middle.
Fixture elements had no UA table rules, and earlier evidence depended on
top. [ADR 247](247-html-defaults.md#default-cell-alignment) settles this:
HTML cells follow their row, middle by default, and other cells start at
baseline. `initial` and `unset` still select baseline.

Baseline cells share the lowest first-line baseline of the cells that
start in their row, which can make the row taller. A cell without a line
uses the bottom of its contents, not of its definite height. The
used height depends on this result. Contents move with
the same single shift as a settled row. An inline table exports its
first row's shared baseline, then the first line in that row, then
the row's bottom edge.

## Separated borders

Accept one or two nonnegative lengths for
[`border-spacing`](../../crates/engine/src/css/table_model.rs), initially
zero and inherited. Reject percentages and more values. Saturate a gap at
16,777,216 px so that sums stay finite. Spacing surrounds every column
and row and counts toward a definite table size. Spanning cells include
the gaps they cross.

The value inherits, but only a table box reads it. Keep a short stack of
changed values during style resolution and store the result on table
wrappers. A misplaced internal box stores the value around it, which its
anonymous table inherits. Giving every descendant a copy would add
an allocation per element. Pages without the property allocate nothing.

CSS 2.2 §17.6.1 shows the table's own background between cells. A
spaced table settles like one with row spans and clips each row,
group and column background to the cells that start in it. A
missing cell shows the table instead of the row. Painting it would need
storage for slots without a box.

## Collapsed borders

[`border-collapse`](../../crates/engine/src/styled/table/collapse.rs)
inherits and accepts `separate` or `collapse`. Apply CSS 2.2 §17.6.2
to the two border styles the engine has, solid and none. None never
wins. The widest border wins, then cell, row, row group, column, column
group and table in that order, then the upper or left box. Rows,
groups and columns only have borders in this mode.

Center each winner on its grid line and give the smaller half of an odd
width to the box above or to the left, which keeps hairlines on whole
pixels. A cell reserves the largest half along each side. The table
reserves the outer halves as its own border and loses its padding,
spacing and corner radius. CSS 2.2 lets the outer half spill into the
margin. Reserving it follows later browser practice and keeps ink inside
the table box.

A dense lattice names the cell in every slot, including missing ones.
Its rows × columns are charged to the same 65,536 slots before
allocation. A refused table keeps separate touching borders, which look
heavier but lose no content. [Lookups](../../crates/engine/src/styled/table/lattice.rs)
compare the few boxes at an edge, so stored strokes are unnecessary.

CSS leaves joints open. [Painting](../../crates/engine/src/styled/table/joints.rs)
gives each joint to its widest border, then to a horizontal one, and
merges touching pieces of one border. Pieces never overlap, so a
translucent color blends once. The winning box's link owns the hit area
of its border.

## Limits and rollback

`span` on column elements, `rowspan` across groups, percentage column
widths and fixed table layout are not implemented. Neither are `hidden`
or the dashed, double and 3D border styles, which the border parser still
rejects. No HTML default,
image lookup, dependency, permission, UI or gate change. Rollback
removes the attribute reader and settling together and rebuilds the
guest. No persisted state changes.

[ADR 256](256-table-widths.md) later replaces the equal shares of width.
[ADR 260](260-fixed-tables.md) keeps all charged slots in fixed layout.
