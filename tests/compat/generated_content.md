# Authored generated content

The [matrix](../../crates/engine/tests/generated_content.rs) fixes **35**
original fragments for [ADR 242](../../docs/decisions/242-generated-content.md).
Each row declares a `::before` and an `::after` rule and marks where the
boxes belong in the page. The runner writes a second document with
ordinary elements at those places, the same declarations and the literal
text. No external input or browser rendering is involved.

One observation passes when both documents produce equal scenes apart
from the generated mark, equal 160 × 120 px frames and the same
destination at each of 19,200 points. Text advances 10 px per character
on 20 px lines. The explicit elements use a different emergency wrap mode
to keep their runs separate. No fragment overflows, so that mode moves
nothing. Require distinct names. No filters or skips. A mismatch, changed
count, timeout or crash fails the run.

| Group | Count | Distinctions |
| --- | ---: | --- |
| [Text](../../crates/engine/tests/generated_content/boxes.rs) | 10 | Escapes, adjacent strings, attributes, fonts, wrapping, case, preserved breaks, collapsed spaces and custom properties |
| [Boxes](../../crates/engine/tests/generated_content/boxes.rs) | 11 | Block, inline-block, padded inline, table, both clearfix forms, flex items, both grid paths, a float and a positioned box |
| [Placement](../../crates/engine/tests/generated_content/boxes.rs) | 4 | Block children, nested owners, an empty link and a table cell |
| [Counters](../../crates/engine/tests/generated_content/counters.rs) | 10 | Numbering, steps, nested and sibling scopes, implicit counters, hidden elements, several names and trailing boxes |

[Controls](../../crates/engine/tests/generated_content/controls.rs) check
rejected values and selectors, the document and counter limits, replaced owners,
links, edits and clearing. [Guest checks](../../crates/isolator/tests/generated_content.rs)
compare complete replies and literal pixels under each style mask. Neither
adds rows. Keep the [592 pinned observations](../wpt/README.md#combined-observations)
apart.
