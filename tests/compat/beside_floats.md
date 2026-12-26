# Authored boxes beside floats

One matrix fixes **39** original pages for
[ADR 255](../../docs/decisions/255-beside-floats.md). No case comes from WPT.

One observation passes when every word lands on its listed left edge and line
top at 600 px. The places follow CSS 2.2 sections 9.5 and 9.5.2. Chrome put
every word within one pixel of them on 2026-12-26, with the same font family.
Names must be distinct. No filters or skips. A mismatch or crash fails the run.

[The cases](../../crates/engine/tests/beside_floats/cases.rs) cover clipping
boxes, flow roots, flexible rows, tables and pictures, exact and excess widths,
automatic margins, stacked floats, inner floats and `clear` on blocks, floats and
line breaks. [Controls](../../crates/engine/tests/beside_floats.rs) cover fills,
cost and hostile sizes. [Guest checks](../../crates/isolator/tests/beside_floats.rs)
require byte equality with native replies. Neither adds rows.

At `77d5fb8` 9 of 39 matched. [Revision 1.08-floats.1](../../docs/progress.md#boxes-beside-floats)
matches all 39.
