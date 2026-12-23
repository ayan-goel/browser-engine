# Offline form paint

The [native matrix](../../crates/engine/tests/form_paint.rs) contains
24 original inputs. Each must match the first linked rectangle, its
half-open hit boundary, run count, content and run ownership. Count a
row once even if several assertions fail. Require 24 unique inputs and
zero skips. Keep replays, masks and all supplemental tests outside this
denominator. These are fixture expectations, separate from pinned WPT.

Use an eight-pixel advance per scalar, a 16 px font, 20 px line
height, a 320 px viewport and no body margins. All boxes start at
x = 0. Short controls align to the line bottom.

| Group | Rows | Expected border boxes in CSS pixels |
| --- | ---: | --- |
| Text | 7 | 170 × 26 by default, 18 × 26 for size 1, 2058 × 26 for size 256, default for 0 and 257 |
| Password | 3 | 170 × 26 or 42 × 26 for size 4, only normalized mask runs |
| Toggle | 4 | 16 × 16, no text, independent of checked state |
| Buttons | 6 | 26 high, width 18 plus the normalized caption advance |
| CSS | 4 | 166 × 22, 160 × 16, 10 × 10 with empty content, 24 × 12 |

The [supplemental tests](../../crates/engine/tests/form_paint/replay.rs)
check line fitting beside a label, source
targets, clipped ink and link boundaries, intrinsic sizing inside
blocks, atomic flow, grid and flex, suppression, disabled colors,
transparent overrides, a checked attribute edit, rich labels and cancellation
followed by a fresh paint. Exercise 4,095, 4,096 and 4,097 masked
scalars with the bundled font. Only the last must fail replay.

## Guest observations

Compare the entire [guest reply](../../crates/isolator/tests/form_paint.rs)
with native output before decoding. Require four bullets in v1 and
the exact v4 raster and hits of a literal four-bullet text control.
An empty control must differ. Compare a band starting nine rows down
to the same rows in the first window. Check each toggle's center for
white, black and muted ink with no link. Sample a corner, the left arm
of the tick and the bottom of the dot to distinguish the two shapes.

A linked sheet fixes block display and a 20 px line height in every
policy. A style element sets red and 32 px width. An attribute sets
blue and 10 px height. The bundled digit advances eight pixels at
the initial font size. Six digits plus the internal eight pixels
and two one-pixel borders give the intrinsic width of 58.

| Blocked sources | Width | Height | Interior |
| --- | ---: | ---: | --- |
| Neither | 34 | 12 | Blue |
| Element | 58 | 12 | Blue |
| Attribute | 34 | 26 | Red |
| Both | 58 | 26 | White |

Check every pixel for link coverage. Verify the frame color,
side gutters, presence of ink and untouched white space outside
the border. See [ADR 210](../../docs/decisions/210-form-paint.md).
