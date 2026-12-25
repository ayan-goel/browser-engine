# 248 · HTML tree construction

**Offline fixtures · 2026-12-25 · M6 · R01–R05, R08–R09, X1, S03, V01–V04**

Replaces the small tree builder that shipped with [the engine](013-one-engine.md)
and corrects some values of [ADR 247](247-html-defaults.md).

## Problem

Real pages leave out end tags and cross their elements. The old builder closed
only `p` and `li`, matched any other end tag by name alone and left table parts
where they stood. An omitted `</td>` nested every later cell. An inner end tag
could close a table around it. An unclosed `<b>` stopped at the next paragraph.

## Decision

Follow the [tree construction](https://html.spec.whatwg.org/multipage/parsing.html#tree-construction)
stage of the HTML Standard, read on 2026-12-25. One [module per group of
insertion modes](../../crates/engine/src/html/tree.rs) keeps the text of the
Standard comparable with the code.

| Part | Behavior |
| --- | --- |
| [Head](../../crates/engine/src/html/tree/head.rs) | Implied `html`, `head` and `body`. Late metadata joins the head. `noscript` content is ordinary. Repeated `html` and `body` tags add attributes |
| [Body](../../crates/engine/src/html/tree/body.rs) | Implied ends of `p`, `li`, `dt`, `dd`, `option`, `optgroup` and ruby parts. Default, list, button and table scopes. Headings end headings |
| [Formatting](../../crates/engine/src/html/tree/active.rs) | A list of active elements with markers, at most three identical ones, reopened in the next block |
| [Misnesting](../../crates/engine/src/html/tree/adopt.rs) | The adoption agency algorithm with its 8 and 3 round limits |
| [Tables](../../crates/engine/src/html/tree/table.rs) and [captions](../../crates/engine/src/html/tree/columns.rs) | Seven modes, implied `tbody`, `tr` and `colgroup`, and foster parenting ahead of the table |
| [Templates](../../crates/engine/src/html/tree/template.rs) | Loose table parts keep their structure |
| End of input | Supplies missing parts in every mode |

The old builder could have gained rules for cells and rows alone. Scopes,
markers and foster parenting depend on one another, so a partial set would
give trees that match neither the old engine nor a browser.

## Bounds

The Standard sets no limit on depth or on repeated work. Keep every
[S03](../../SPEC.md#security) ceiling and refuse the page beyond it.

- **Depth.** Count ancestors in the tree, not open elements. A form that ends
  around an open block leaves the open list but stays an ancestor, so the
  list alone would understate how far layout recurses. The open list has the
  same limit of 256.
- **Steps.** Charge each element that a search, a removal or a move visits to
  one total of 16,777,216. Without it, stray end tags in deep markup multiply
  the page by its depth.
- **Copies.** Reopening an element copies its attributes. Allow 4 MiB of
  copies in total, counting 64 bytes for each attribute besides its text.
  One long attribute could otherwise fill memory through short paragraphs.
- **Formatting list.** Everything after the last marker ends up nested when it
  is reopened, so the depth limit bounds it too.
- **Text.** Join text when an ignored tag split it, but never past the 1 MiB
  that one token may hold.

Stopping reopening quietly would keep more hostile pages alive, but would show
a page that no rule describes. Failing visibly is the existing policy.

## Left out

- [ADR 250](250-foreign-content.md) later adds SVG, MathML, quirks and the
  elements whose content is only text.
- Frames never load, so `frameset` and `frame` tags are skipped.
- Spaces around `head` are dropped. They never paint and would add nodes to
  every page.
- Template content stays below its element, hidden by style. Selectors and
  style sheets inside can still see it, as before.
- An unsupported character reference is unchanged.

## Corrections to the defaults

The rendering section was read as well. These values of ADR 247 differed.

| Value | Was | Now |
| --- | --- | --- |
| Border color of a table and of cells with `border` | Gray | `currentcolor`. The Standard asks for outset and inset, which stay one solid color |
| `sub`, `sup` line height | Inherited | `normal` |
| `dl` inside a list | 1em margins | None. The same rule now covers `ol` and `ul`, which the older table held |
| `width=0` on `col` and `hr`, `height=0` on tables, groups and rows | Ignored | Zero |
| `width` on `colgroup` | Read | Ignored. The Standard maps it on `col` only |
| `form` directly in a table, group or row | A box | Never displayed, even under author rules |
| `cite`, `dfn`, `var`, `tt`, `ins` | Plain | Italic, monospace and underlined |

A margin rolled back with `revert` on an inner list returned to 1em until
[ADR 250](250-foreign-content.md#rollback-of-list-margins).

## Updated fixtures

No assertion was removed or loosened.

| Fixture | Change | Reason |
| --- | --- | --- |
| [table_spans](../../crates/engine/tests/table_spans.rs) "not a cell", [linked spans](../../crates/engine/tests/table_spans/controls.rs), [shared borders](../../crates/engine/tests/table_borders/collapse.rs), [gaps and anonymous tables](../../crates/engine/tests/table_borders/controls.rs), [inline tables](../../crates/engine/tests/table_align/controls.rs) | Built through [document edits](../../crates/engine/tests/support/loose.rs) with the same coordinates | They put a link or paragraph in a row, or a cell outside a table. Markup can no longer state that, but a script can |
| [Caption above shared borders](../../crates/engine/tests/table_borders/collapse.rs) | A `caption` in place of a styled `p` | The paragraph would move ahead of the table |
| [Guest spans](../../crates/isolator/tests/table_spans.rs) | One linked cell stands inside a `td`. The spaced and collapsed tables use other elements with table roles | The same. A page request holds markup only |
| [Deep nested spans](../../crates/engine/tests/table_spans/limits.rs) | 62 tables, not 80 | The implied row group adds a level to each |
| [Contents roles](../../crates/engine/src/css/display_tests.rs) | `frame` and `frameset` are created by an edit | Their tags are skipped |
| [Default elements](../../crates/engine/tests/html_defaults/elements.rs) "rows without a table" | Expects plain text | Loose table tags are ignored. A control keeps the old case through edits |
| The same, "sub and sup" | Reference adds `line-height:normal` | Corrected default |
| [Default attributes](../../crates/engine/tests/html_defaults/attributes.rs) | Four border references are black, one column group has no width | Corrected defaults |
| [Dimension parser](../../crates/engine/src/css/ua/tests.rs) | Zero parses to zero | Callers now decide where it counts |

No UI, dependency, permission, network, script or persistence change.

## Verification and rollback

Run the [pairs, trees and limits](../verification/rendering.md#html-tree). To
roll back, restore the earlier builder and the listed fixtures and rebuild
the guest. No stored state changes.

## Pinned benchmark counts

The Linux suite at `26aa1c0` failed two example tests that pin node counts.
The Standard ignores whitespace before `html` and before `head`, so index,
guide and color each lose two text nodes and two resize visits. A direct
run confirmed the same elements, items and heights at both widths. Reports
from before this change keep their own [earlier baseline](../../benchmarks/native.py).
One report is checked against one whole baseline, and a new capture may
use only the current one.
