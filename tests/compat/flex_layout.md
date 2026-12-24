# Authored flexible boxes

The [matrix](../../crates/engine/tests/flex_layout.rs) fixes **99**
original fragments for [ADR 232](../../docs/decisions/232-flex-layout.md).
Each row lists container and item styles beside a hand-derived border
box for every item. The runner writes a second document with only block
flow, explicit sizes and signed margins at those rectangles. No external
input or browser rendering is involved.

One observation passes when both documents produce equal scenes, equal
160 × 120 px frames and the same destination at each of 19,200 points.
Scene equality covers paint and text order, coordinates, anchors, links
and document height. Text advances 10 px per character on 10 px lines.
Require distinct names and sources. No filters or skips. A mismatch,
duplicate, changed count, timeout or crash fails the run.

| Group | Count | Distinctions |
| --- | ---: | --- |
| [Alignment](../../crates/engine/tests/flex_layout/align.rs) | 20 | Fixed, percentage and shrinking gaps, every distribution, both overflow rules, automatic margins, cross alignment, baselines and grid rows |
| [Flexible sizes](../../crates/engine/tests/flex_layout/sizes.rs) | 17 | Weighted, fractional and zero factors, bases, shorthands, box sizing, content floors and recovery |
| [Directions](../../crates/engine/tests/flex_layout/direction.rs) | 19 | Column sizing, distribution, widths and margins, and both reversals with source-ordered overlap |
| [Wrapping](../../crates/engine/tests/flex_layout/wrap.rs) | 17 | Breaks, gaps, per-line sizing and margins, line distribution, both reversals and baselines |
| [Limits](../../crates/engine/tests/flex_layout/limits.rs) | 26 | Minimum and maximum sizes with growth, shrinking, bases, gaps, breaks, stretch, columns and grid rows |

[Controls](../../crates/engine/tests/flex_layout/controls.rs) check
intrinsic widths, nested placement, baselines, tables and static origins.
[Guest checks](../../crates/isolator/tests/flex_layout.rs) compare complete
replies and literal pixels under each style mask. Neither adds rows. Keep
the [592 pinned observations](../wpt/README.md#combined-observations) apart.
