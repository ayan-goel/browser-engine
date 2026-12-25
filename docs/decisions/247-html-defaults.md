# 247 · HTML defaults

**Offline fixtures · 2026-12-25 · M6 · X1, R05–R09, S03, V01–V04**

Extends [ADR 009](009-styles.md) and settles the default alignment left open
by [ADR 233](233-table-spans.md#cell-alignment).

## Decision

Give styled pages the defaults of the HTML Standard's
[rendering section](https://html.spec.whatwg.org/multipage/rendering.html) for
elements the engine can already lay out. The
[contract](../contracts/rendering.md#html-defaults) lists every value. Table
elements previously resolved to `inline`, so a page without
`display:table` showed its cells as running text. The
[first candidate page](../first-load.md#candidate-first-page) is one.

This work was offline and drew on knowledge of the Standard. A later
[comparison with its text](248-html-tree.md#corrections-to-the-defaults)
corrected seven values.

## One layer in the cascade slots

[UA rules](../../crates/engine/src/css/ua.rs) write the same slots that author
declarations later replace. [Legacy attributes](../../crates/engine/src/css/ua/hints.rs)
write them in between, which is where the Standard places presentational
hints. A parsed UA sheet would be easier to compare with the Standard but
would add rule matching to every element. Here an unaffected element costs
name comparisons and no allocation.

`revert` returns to the UA value and drops an attribute as well. `text-align`,
`vertical-align`, `box-sizing`, `border-spacing` and `border-collapse` had no UA
value before and treated rollback as `unset`. They now keep one.

Already present and not repeated: `blockquote` margins, `address` and `hr` as
blocks, underlined `u` and monospace `kbd`. The `hidden` attribute still
removes a box even when an author sets `display`. The Standard would let the author
win. That existing guard also covers source text and stays.

## Default cell alignment

The Standard gives row groups, and rows directly in a table, `middle` and
lets rows and cells inherit it. Follow that instead of storing `middle` on
each cell, so `vertical-align` or `valign` on a row reaches its cells. The
parser of this slice added no implied `tbody`, so a direct row was common.
[ADR 248](248-html-tree.md) supplies it, and only an edit makes a direct row.

Cells that are not HTML elements have no UA rule. They now start at the CSS
initial value of baseline. Keeping `top` for them would preserve three
fixtures but match neither CSS nor HTML.

## Attributes

Parse numbers with HTML's rules, not CSS's, and clamp them so that sums stay
finite. A cell looks for its table through at most a row and a group.
Searching further would let nesting multiply the work and reach the wrong table.

The Standard reads any other `bgcolor` text as digits. The engine knows few
CSS color names, so `lightblue` would paint an unrelated color. Ignore plain
words that are neither a known name nor hexadecimal. This also ignores
nonsense words that browsers do paint.

## Updated fixtures

Each file assumed the old defaults. No assertion was removed or loosened.

| Fixture | Change | Reason |
| --- | --- | --- |
| [table_spans](../../crates/engine/tests/table_spans.rs), [table_borders](../../crates/engine/tests/table_borders.rs) | The shared sheet resets spacing, sizing, padding and alignment | Their coordinates count only lengths written in a case |
| [table_align](../../crates/engine/tests/table_align.rs) | The same reset. "undeclared" uses `revert` and expects 20 px, not 0. "rows do not pass it down" becomes "rows pass it down" and expects 40 px, not 0 | These two cases fixed the old answer to the open question |
| [Guest spans](../../crates/isolator/tests/table_spans.rs), [guest stripes](../../crates/isolator/tests/structural.rs) | The same kind of reset | As above |
| [Table roles](../../crates/engine/src/css/display_tests_table.rs) | `table`, `tr` and `td` compute to table roles, not `inline` | It asserted the missing defaults |
| [Ruby cells](../../crates/engine/src/styled/tests/ruby/boundaries.rs), [image arrival](../../crates/engine/src/styled/tests/table.rs), [hidden cells](../../crates/engine/tests/box_effects/visibility.rs) | Write `vertical-align:top` | Their unknown elements now start at baseline |

The bundled pages use none of the affected elements, so their output and
the Field Notes captures do not change.

## Limits

- `s` needs a line-through that the painter lacks. It stays plain, since an
  underline would mean something else.
- `sub` and `sup` shrink but do not shift. Inline boxes ignore `vertical-align`.
- `li` stays a plain block. [ADR 145](145-list-flow.md) ties a change to the
  pinned index and guide workloads.
- `center` and a cell's `align` move text but not child boxes.
- A `legend` sits inside its field set, below the border. Groove, inset and
  outset borders are one solid color.
- Rows do not inherit the table's border color. Doing so would allocate
  for every row under a table with one colored side.
- `rules`, `frame`, `nowrap`, `background`, `span` on columns, bottom captions
  and `align` outside tables and `hr` are not read.
- Column percentages still have no effect on table sizing.
- [ADR 248](248-html-tree.md) later closes an open cell or row before the next one.

No UI, dependency, permission, network, script or persistence change.

## Verification and rollback

Run the [pairs and controls](../verification/rendering.md#html-defaults). To
roll back, remove the module and its hooks, restore the listed fixtures and
rebuild the guest. No stored state changes.
