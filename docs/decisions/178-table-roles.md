# 178 · Table wrappers and tracks

**Offline fixtures · 2026-12-23 · M6 · X1, R04–R09, S03, V01–V04**

## Roles and repair

Extend [ADR 172](172-table-flow.md) with the remaining table values in
[CSS Display 3](https://www.w3.org/TR/css-display-3/#the-display-properties).
Keep the legacy inline spelling standalone. Accept either order of table
and one outer keyword. Preserve the inner mode when blockifying the
document element or inlinifying a table inside a plain run-in. Columns,
groups and captions are distinct standalone roles. Leave HTML defaults,
image and break handling and the reader unchanged.

Apply [CSS 2.2 §17.2.1](https://www.w3.org/TR/CSS22/tables.html#anonymous-boxes)
on the existing repair work list. Adjacent orphan internal roles share a
wrapper, including across boxless ancestors. Use an inline table inside
an ordinary inline and a block table in a block container. Columns and
captions separate runs of improper row children. Ignore column contents
and all boxes except columns in a column group. Stop before accepting
descendant links, IDs or list numbers in the source pass. An image
inside either column structure cannot contribute to the frame. Omit
its name from the controlled image scan under the same computed style
policy. With that style blocked, ordinary children are visible again.
Keep scans in document order and honor the existing policy bits.

## Columns and captions

Use [§17.5.2.2](https://www.w3.org/TR/CSS22/tables.html#auto-table-layout)
for horizontal intrinsic sizing. Record disjoint ranges for each
[column layer](../../crates/engine/src/styled/table/columns.rs). A
standalone column or an empty group supplies one track. Start with
cell minima and preferred widths, raise each track to its definite
column minimum, then divide a group's remaining deficit evenly among
its tracks. Giving the whole group minimum to each child would multiply
the request by the number of columns. Keep the original distribution
of available space. After the last row, place group backgrounds behind
columns and both behind row groups with one rotation. This costs
storage per declared range and track, without a dense matrix.

Keep [top captions](../../crates/engine/src/styled/table/captions.rs)
in source order above the first visual row, including any reordered
header. Use the cell probe to obtain the caption's minimum outer width.
Its preferred line length does not force an automatic grid wider.
Use the table border box as the available caption width. Format each
caption with ordinary block edges and independent child margins.
Delay grid decoration until the last caption closes. Treating captions
as spanning rows would put the table border around them and tie their
background to row order. Keep source link order and first ID ownership.

## Inline placement

Reuse [atomic lines](171-atomic-flow.md) for inline tables and
[run-in placement](166-run-in.md) for moved tables. Use the grid's
measured bounds for a single indivisible span on an enclosing probe.
Do not start a flow-root probe solely for an inline table. That would
repeat measurement in each cell and in unrelated paragraphs even though
both grid bounds are available.
On placement use the receiver's width, zero auto margins and the grid's
own solved width. Preserve the entire unfinished parent line while
the shared visit stack formats captions and cells. Queue the resulting
scene with its links, images and targets for translation once the line
fits. No second formatter or recursive measurement of nested grids.

Use the [first row](https://www.w3.org/TR/CSS22/visudet.html#leading)
for the inline baseline. With top-aligned cells the fixture convention
uses the first available line in that row, falling back to its bottom
or the bottom margin edge when there is no row. Ignore captions for
this choice. Flow roots still use the last line. Nested scenes can
move once per enclosing context. Keep the HTML, font, interpreter,
memory and hit limits in force.

No spans, percentage column constraints, configurable caption side,
cell baseline alignment, collapsed borders, general CSS table sizing,
HTML parsing rules or CSSOM. No dependency, UI, privilege, public
access, scripting or distribution change. Check the [16 observations](../../tests/wpt/README.md#display-selection)
separately from [geometry and guest replay](../verification/rendering.md#offline-display-vectors).
Rollback restores the previous grammar, known failures, scan and
layout together and rebuilds the guest. No persisted state changes.

## Later extension

[ADR 233](233-table-spans.md) adds cell spans.
