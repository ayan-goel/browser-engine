# Authored joined margins

One matrix fixes **39** original pages for
[ADR 254](../../docs/decisions/254-joined-margins.md). No case comes from WPT.

One observation passes when every text run and the document height land on the
listed coordinates at 600 px. They follow CSS 2.2 section 8.3.1. Chrome placed
every box of the same pages there on 2026-12-26, apart from the generated
table, which was measured on its own. Names must be distinct. No filters or
skips. A mismatch or crash fails the run.

[The cases](../../crates/engine/tests/margin_joining/cases.rs) cover edges,
fixed and limited heights, empty boxes, list items, quotes, floats, clearing,
tables, pictures, independent boxes, transforms and `display: contents`.
[Controls](../../crates/engine/tests/margin_joining.rs) cover floats, markers,
anchors and fills that are placed before the first line, repeated reading and
hostile sizes. [Guest checks](../../crates/isolator/tests/margin_joining.rs)
require byte equality with native replies. Neither adds rows.
