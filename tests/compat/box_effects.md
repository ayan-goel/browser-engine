# Authored box effects

The [matrix](../../crates/engine/tests/box_effects.rs) fixes **55**
original page pairs for [ADR 242](../../docs/decisions/242-generated-content.md).
Each pair holds a page with an effect and a page that reaches the same
result through plain boxes, explicit sizes and literal colors. No external
input or browser rendering is involved.

One observation passes when both pages produce equal 160 × 120 px frames,
equal text runs, anchors, links and document height, and the same
destination at each of 19,200 points. Display items may differ. Text
advances 10 px per character on 20 px lines. Require distinct names. No
filters or skips. A mismatch, changed count, timeout or crash fails the
run.

| Group | Count | Distinctions |
| --- | ---: | --- |
| [Visibility](../../crates/engine/tests/box_effects/visibility.rs) | 13 | Blocks, text, links, controls, visible descendants, boxless parents, flex items, table cells, collapsed borders, markers, generated boxes and clips |
| [Opacity](../../crates/engine/tests/box_effects/opacity.rs) | 25 | Values, overlap, nesting, inline boxes, floats, flex, both grid paths, tables, clips, transforms, positioned and sticky layers, and controls |
| [Shadows](../../crates/engine/tests/box_effects/shadow.rs) | 17 | Offsets, both spreads, colors, layers, the open interior, corners, scaling, flex and grid items, fading, clips, hits, narrow and generated boxes |

[Blur checks](../../crates/engine/tests/box_effects/blur.rs) compare a
rounded shadow with direct integration to within two levels per channel
and test symmetry, window joins, the clamp and the budget. Controls beside each group check rejected values and limits.
[Guest checks](../../crates/isolator/tests/box_effects.rs) compare complete
replies under each style mask. Neither adds rows. Keep the
[592 pinned observations](../wpt/README.md#combined-observations) apart.
