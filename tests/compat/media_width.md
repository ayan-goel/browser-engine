# Screen width queries

The [archive and reading rail fixtures](../../crates/engine/tests/media_width.rs)
are original offline inputs for [ADR 201](../../docs/decisions/201-media-width.md).
Expectations come from the declared widths and hand-computed breakpoints.
These 48 rows are independent of the [earlier 384 local cases](README.md)
and [592 pinned observations](../wpt/README.md#combined-observations).

## Archive matrix

The centered archive link starts at 120 px. A matching block sets
240 px. The ordinary rule after the block sets height to 28 px even
on rejection. Give the link a solid background so its entire box
contributes a hit region. At 320 px a match spans x = 40–280 and
a miss spans x = 100–220, excluding the upper bound. Check both sides
of both edges on the last row. Count each distinct rule once after
checking dimensions and hits at all three widths. The letters c, m and w
stand for 320, 640 and 1,024 CSS px respectively. A dash means the width stays at
120 px throughout. The root uses a 24 px author font, so resolving
40 em or rem against it would give 960 px instead of 640 px.

| Query rows | Expected sets in source order | Purpose |
| --- | --- | --- |
| 1–5 | cmw, cmw, c, m, w | Bare types, adjacent group, case and exact lengths |
| 6–10 | cmw, mw, mw, w, – | Zero, fraction, initial em and inclusive minimum |
| 11–14 | –, c, cm, cmw | Fraction, inclusive maximum and initial rem |
| 15–18 | m, mw, m, – | Typed and untyped intersections, exponent and empty range |
| 19–22 | cw, m, w, cm | Alternatives including print, bad units and an embedded comma |
| 23–24 | m, w | Comments beside tokens and across a type conjunction |
| Rejections 1–12 | All – | Print, negation, preferences, device width, missing or invalid units, negative and overflowing lengths, bad or unsupported conjunctions |

The last twelve rules form three groups of four. Each group tests
the following limits in order. Require cmw for each row below and
at its limit, then no match for each row above it.

| Input | Below | At | Above |
| --- | ---: | ---: | ---: |
| Choices starting with screen followed by print arms | 15 | 16 | 17 |
| Conjoined minimum widths of zero | 7 | 8 | 9 |
| UTF-8 bytes inside one feature, including a comment with é | 255 | 256 | 257 |
| Nested all blocks | 3 | 4 | 5 |

Require 48 selected, 48 passed, zero expected failures and zero skips.
A duplicate, missing row, mismatch, crash or timeout fails the run.

## Separate controls

Recompute the same reading rail at 320, 640, 1,024 and 639 px in order.
Its empty block link uses the full width below 40 em, 280 px at that
breakpoint and 336 px from 64 rem. Expect blue, blue, red and blue
respectively. Height remains 24 px. Check the last linked pixel and
the first excluded coordinate. Cancel each paint, then compare every
RGBA pixel in the 25-row replacement, including all white space.

For the linked directory [policy test](../../crates/engine/src/css/media_tests.rs),
blocking the element changes width from 5 to 3 px. The attribute sets
height to 6 px when allowed. Blocking the attribute exposes 4 px with
the element or 3 px without it. Linked important red wins throughout.
Keep these checks, the [allocation comparison](../../crates/engine/examples/viewport-alloc/structural.rs)
and the [paint checkpoints](../../docs/decisions/071-paint-checkpoint.md)
outside the matrix. See the [commands](../../docs/verification/rendering.md#screen-width-queries)
and [recorded results](../../docs/progress.md#screen-width-queries).
