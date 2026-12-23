# 172 · Block table flow

**Offline fixtures · 2026-12-22 · M6 · X1, R05–R09, S03, V01–V04**

## Box tree

[CSS Display 3](https://www.w3.org/TR/css-display-3/#layout-specific-display)
distinguishes a table's outer role from its internal rows and cells.
Keep six computed roles. Accept the implicit block outer role and both
explicit orders. Blockify internal roles at the document element before
inheritance. Reject unsupported combinations in full. Neither a table
nor a cell provides a fixed container width during style computation,
because its content can change the used width. Leave HTML defaults and
the separate reader unchanged.

Follow [CSS 2.2 §17.2.1](https://www.w3.org/TR/CSS22/tables.html#anonymous-boxes)
for horizontal block fixtures with non-spanning cells. Repair a missing
wrapper around consecutive internal siblings, a missing row around
consecutive non-row children and a missing cell around consecutive
ordinary children. Ignore collapsed whitespace between structural boxes.
Pass through contents wrappers and skip suppressed subtrees. Record
[these runs](../../crates/engine/src/styled/table/repair.rs) on a
work list. Rewriting the DOM would change inheritance and selectors.
Wrapping every stray child separately would split siblings across rows.

[CSS 2.2 §17.2](https://www.w3.org/TR/CSS22/tables.html#table-display)
places the first header before ordinary groups and the first footer
after them. Additional such groups keep their source position. Reuse
the [source pass](166-run-in.md) for link registration, first anchor
ownership and numbering. Multiple measurement passes read the same
run-in prefixes. Only final placement emits published coordinates.
Image names still come from the existing source-order scan under the
same policy, independently of visual reordering.

## Widths, heights and paint

Use the automatic algorithm in
[§17.5.2.2](https://www.w3.org/TR/CSS22/tables.html#auto-table-layout)
as the basis for [sizing](../../crates/engine/src/styled/table/size.rs).
Probe each cell with zero available width and again with soft wrapping
disabled. Both paths use the line builder, font callback, forced breaks,
inline edges and image lookup. The caller must return the same picture
throughout one layout. Retain per-column maxima for the minimum and
preferred sizes. Include fixed cell width as a minimum, cell padding and
separate borders. Fixed descendant blocks contribute their outer width.
Using equal shares alone can wrap short labels while leaving spare space
in the adjacent column.

Clamp an automatic table between the sums of these two bounds, using
available content width after edges and margins. Clamp explicit px
or percentage width only from below. Distribute space in proportion
to each column's range, splitting any surplus beyond preferred widths
equally. Intrinsic probes use zero for an indefinite percentage basis.
Measure nested grids first, then use their aggregate bounds in enclosing
cells. Resolve real descendant widths on the final pass.

[Place cells](../../crates/engine/src/styled/table/place.rs) at the row
top. Advance by the maximum cell extent or definite row height. Keep
definite table height as a floor with surplus below the last row.
Place the group, row and cell layers behind the contents over the table
background. Wait until row close to give each cell its full height,
including transparent link hits. Rotating one layer per row avoids
moving earlier cells once for every later sibling. No dense matrix
or nodes for empty slots. Table storage grows with actual boxes, with
one suspended cursor per open grid on the existing visit stack.
The two extra passes cost time and transient scene storage. Existing
font, HTML, hit, guest memory and fuel limits still apply.

## Limits and rollback

This covers ordinary non-replaced table structures in block flow and
images inside their cells. Image and break elements retain special
handling. No HTML table parsing rules, inline-level anonymous tables,
captions, column roles, spans, baseline alignment, pagination, collapsed
borders, configurable spacing, percentage cell constraints, general
intrinsic sizing or height distribution. Keep inline and run-in table
values rejected. No CSSOM, UI, dependency, permission or gate change.

Keep [ADR 116](116-display-vectors.md) controls for both positive files.
The [16 changed calls](../../tests/wpt/README.md#display-selection)
are independent of [geometry, exact replay and guest checks](../verification/rendering.md#offline-display-vectors).
Recheck [both paint pauses](071-paint-checkpoint.md) on integration.
Rollback removes the grammar and grid path together, restores those
16 known failures and rebuilds the guest. No migration is needed.

## Later extension

[ADR 178](178-table-roles.md) supersedes the earlier table exclusions
for columns, captions, inline wrappers and run-in placement. The
original scope and measurements above describe the earlier revision.

[ADR 233](233-table-spans.md) adds cell spans.
