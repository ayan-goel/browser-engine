# Logical margins and padding in horizontal LTR

These [48 original cases](../../crates/engine/tests/logical_edges.rs)
exercise [ADR 199](../../docs/decisions/199-logical-edges.md) with local
markup and hand-derived expectations. Keep this selection independent
of the [592 pinned observations](../wpt/README.md#combined-observations)
and the earlier [240 local cases](README.md). No browser captures,
upstream inputs, network access or script execution.

## Matrix

Count each distinct pair of stylesheet addition and inline declarations
once. Compare all four margin and four padding lengths in top, right,
bottom, left order and require the following width to be 73 px. The
target list starts with authored margins of 1, 2, 3, 4 px and padding
of 5, 6, 7, 8 px. Its font is 12 px and the root font is 16 px. The
20 px parent supplies computed margins of 20, 40, 60, 80 px and
padding of 11, 22, 33, 44 px. The list's built-in vertical margins
are 12 px and its left padding is 40 px.

| Rows in source order | Count | Required observation |
| --- | ---: | --- |
| Inline 1–4 | 4 | Each one-value shorthand replaces both ends with 9 px. |
| Inline 5–8 | 4 | Two values apply start then end, including signed margins, zero, em and rem. |
| Inline 9–16 | 8 | Each longhand updates exactly one physical side. |
| Inline 17–24 | 8 | Inherit copies computed sides, initial and unset clear them, both rollback keywords restore built-in sides. |
| Cascade 1–8 | 8 | Interleave physical and logical declarations by specificity, order, inline priority and importance. |
| Invalid 1–16 | 16 | Excess or missing components, bad separators, illegal padding, mixed keywords, malformed units and calculations preserve all eight prior values even with importance. |

The arrays in the source give every expected tuple. For example, the
first cascade row puts a 9 px start and 10 px end on the ID selector.
A later class rule clears all margins but loses on both inline sides,
leaving 0, 10, 0, 9 px. The second cascade row reverses that contest.
A higher-priority physical top of 9 px survives the lower-priority
block pair, which still sets the bottom to 11 px.

Require 48 selected and 48 passed with zero skips or expected failures.
Record each mismatch once with source, expected and actual values.
A duplicate, missing row, crash, timeout or mismatch fails the run.

## Separate controls

The [native replay](../../crates/engine/tests/logical_edges/replay.rs)
uses one computed map at 160, 320 and 160 px. The centered parent
is 80 then 160 px wide. The link content takes half of that. Its
start padding is 10% minus 12 px, clamped to 0 then 4 px. With 4 px
end padding, the centered link spans x = 58–102 then 116–204.
Its top margin is 10% minus 4 px and its bottom margin is 5%.
The document heights are 20 and 36 px. Interrupt each paint and
check every pixel and hit on the fresh render. Check the calculation
limits, rollback, border exclusions and computed units separately.

The [v4 guest](../../crates/isolator/tests/logical_edges.rs) uses a
linked physical fallback. Bit 0 blocks the style element and bit 1
blocks the attribute. The parent is centered at half viewport width.
The attribute sets half-width content with an auto start margin.
The style element sets the end margin to 5% plus 2 px and overrides
the bottom margin with an important physical 4 px. At 200 px with
both allowed, the end is 150 − 7 = 143 px and the link width is
50 + 5 + 3 = 58 px. All ranges exclude the upper bound.

| Width | Mask | Link x | Link y | Blue content x | Blue content y | Document height |
| ---: | ---: | --- | --- | --- | --- | ---: |
| 200 | 0 | 85–143 | 7–17 | 90–140 | 7–13 | 23 |
| 200 | 1 | 89–146 | 7–18 | 94–144 | 8–14 | 32 |
| 200 | 2 | 60–143 | 5–13 | 62–140 | 5–11 | 19 |
| 200 | 3 | 56–146 | 5–15 | 60–144 | 6–12 | 22 |
| 400 | 0 | 175–288 | 12–26 | 185–285 | 16–22 | 32 |
| 400 | 1 | 184–296 | 12–23 | 194–294 | 13–19 | 37 |
| 400 | 2 | 120–288 | 5–17 | 122–285 | 9–15 | 23 |
| 400 | 3 | 106–296 | 5–15 | 110–294 | 6–12 | 22 |

Compare complete native and guest replies before checking document
height and every pixel and hit in the 40 px window. Require red padding,
blue content and the destination `entry` on both. Require white and
no destination elsewhere. No replay, mask, profile or guest result
adds a matrix row. See the [procedure](../../docs/verification/rendering.md#logical-edges)
and [Linux results](../../docs/progress.md#logical-edges).
