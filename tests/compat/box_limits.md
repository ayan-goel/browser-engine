# Authored box limits

The [matrix](../../crates/engine/tests/box_limits.rs) fixes **72** local
pairs. Each row compares the complete scene of a limited fragment with
a control that states the used geometry explicitly. The controls never
use a minimum or maximum. The viewport is 300 px, each character advances
10 px, lines are 20 px and every image is 100 by 50 px. A following
paragraph exposes the height left behind. Count each pair once. A
duplicate name, mismatch, timeout or crash fails the run. No skips.

| Group | Rows | Independent expectations |
| --- | ---: | --- |
| [Blocks](../../crates/engine/tests/box_limits/cases.rs) | 14 | Centered columns, percentages, calc, font units, minimum priority and box sizing |
| Heights | 11 | Growth, overflow, definite and missing bases, margins and scrollports |
| Shrink to fit | 7 | Floats, inline blocks, absolute boxes and nested contributions |
| Images | 11 | Fluid width, attributes, both ratio directions, conflicts, edges and an input |
| [Flex](../../crates/engine/tests/box_limits/contexts.rs) | 9 | Shrink around held items, zero minimum, line height and stretch |
| Grid | 5 | Width, row stretch, item ceiling, fluid image and auto margins |
| Tables | 7 | Table and cell widths, the content floor, and nested blocks and images |
| Cascade | 8 | Inheritance, resets, importance, variables and rejected values |

## Separate controls

[Native controls](../../crates/engine/tests/box_limits/controls.rs) check
four viewport widths, 36 fluid image layouts, 500 generated flex rows
and nesting to 240 blocks. [Guest controls](../../crates/isolator/tests/box_limits.rs)
compare whole replies, then check each pixel and link against arithmetic
edges. None adds a row. Keep the [592 upstream observations](../wpt/README.md#combined-observations)
independent. See [ADR 230](../../docs/decisions/230-box-limits.md) and
[reproduction](../../docs/verification/rendering.md#box-limits).

[Responsive limits](../../docs/decisions/271-responsive-limits.md)
add eight separate comparisons. The malformed cascade row now uses
an empty middle argument in `min(1px,,2px)`. The former `min(1px,2px)`
is valid and has a positive [one-pixel limit test](../../crates/engine/src/css/limits_tests.rs).

## Results

With the same tests on `40fff81`, 8 passed and 64 failed on Linux debug.
The passing rows expect no change or already matched by coincidence.
On x86-64 Linux with Rust 1.88.0, [revision 0.95-limits.1](../../docs/progress.md#box-limits)
passed all 72 in debug and release.
