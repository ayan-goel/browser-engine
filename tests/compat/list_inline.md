# Authored lists and inline text

Five matrices fix **90** original cases for
[ADR 252](../../docs/decisions/252-list-inline.md). No case comes from WPT.

In four groups one side uses a list, a text line, `align` or quirks mode, and
the other writes the same boxes out with unknown elements. One observation
passes when text runs, positions, fonts, height and pixels agree at 160 and
640 px. Inline placement compares with positions worked out by hand. Names
and sources must be distinct. No filters or skips. A mismatch or crash fails
the run.

| Group | Count | Distinctions |
| --- | ---: | --- |
| [Lists](../../crates/engine/tests/list_inline/lists.rs) | 30 | Marker types, nesting, numbering, reversed lists, positions, attributes and items that begin with a block |
| [Lines](../../crates/engine/tests/list_inline/lines.rs) | 18 | Under, over and through, colors, thickness, propagation and where it stops |
| [Placement](../../crates/engine/tests/list_inline/shift.rs) | 18 | Each keyword, lengths, percentages, nesting and room on the line |
| [Alignment](../../crates/engine/tests/list_inline/align.rs) | 17 | `center`, `align` on divisions, tables, headings and images, and `nowrap` cells |
| [Quirks](../../crates/engine/tests/list_inline/loose.rs) | 7 | Case in class and ID selectors, and items outside every list |

[Controls](../../crates/engine/tests/list_inline/controls.rs) cover search and
copy, rollback, clipping, transforms and hostile values.
[Guest checks](../../crates/isolator/tests/list_inline.rs) require byte
equality with native replies. Neither adds rows.

## Results

At `1ca15c5` 13 of 90 matched on Linux debug: 2 lists, 3 lines, 1 placement,
4 alignments and 3 quirks. [Revision 1.05-lists.1](../../docs/progress.md#lists-and-inline-text)
matched all 90.
