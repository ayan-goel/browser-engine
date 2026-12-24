# Authored grid tracks

The [matrix](../../crates/engine/tests/grid_tracks.rs) fixes **107**
original fragments for [ADR 243](../../docs/decisions/243-grid-tracks.md).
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
| [Track sizes](../../crates/engine/tests/grid_tracks/sizes.rs) | 21 | Lengths, percentages, calculations, fractions and their floors, intrinsic sizes, bounded growth and stretching |
| [Contributions](../../crates/engine/tests/grid_tracks/spans.rs) | 13 | Spanning items over fixed, automatic and flexible tracks, item limits and edges, implicit patterns and recovery |
| [Repetition](../../crates/engine/tests/grid_tracks/repeat.rs) | 15 | Counts, patterns, automatic filling on both axes and collapsed empty tracks |
| [Placement](../../crates/engine/tests/grid_tracks/place.rs) | 20 | Positive and negative lines, spans, implicit tracks on both sides, locked rows, column flow and sparse holes |
| [Rows](../../crates/engine/tests/grid_tracks/rows.rs) | 15 | Fixed, flexible, percentage and content rows under automatic, limited and definite heights |
| [Alignment](../../crates/engine/tests/grid_tracks/align.rs) | 23 | Items and tracks on both axes, overflow, automatic margins, shared baselines and plain grids |

[Controls](../../crates/engine/tests/grid_tracks/controls.rs) check
intrinsic widths, tables, pictures, definite row heights, source order and
hostile counts. [Guest checks](../../crates/isolator/tests/grid_tracks.rs)
compare complete replies and literal pixels under each style mask. Neither
adds rows. The [local total](README.md) excludes this group until it is
registered. Keep the [592 pinned observations](../wpt/README.md#combined-observations) apart.
