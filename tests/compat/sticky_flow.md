# Sticky block flow

The [native matrix](../../crates/engine/tests/sticky_flow.rs) counts
32 original inputs. Each row specifies a declaration change, CSS scroll
and expected viewport y. Count a match only when the two link owners,
following anchor, document height, every RGBA pixel and a reverse hit
per scanline agree. A mismatch, missing case, crash or timeout fails
the run. Extra assertions, profiles and guest replays add no rows.

## Geometry

At 32 CSS pixels wide the leading gap is 8 px, the blue link is 4 px
tall and the red link occupies rows 12 through 31. The last 100 px
belong outside the section. Total height stays 132 px. At top 3 px
the header first sticks after 5 px of scroll and can move 20 px before
its bottom reaches 32. From scroll 25 onward its viewport y is 28
minus scroll. At scroll 30.5 only the last 1.5 px remain. A 2× frame
samples CSS rows at quarter and three-quarter pixels. The blue link
wins overlaps with the red link. Uncovered pixels are white and inert.

| Cases | Count | Expected behavior |
| --- | ---: | --- |
| 1–10 | 10 | Approach, hold, release and leave the viewport at the default inset. |
| 11–16 | 6 | Top values resolve to 0, −1, 2.5, 5, 6 and 4 px using a 10 px local font, 12 px root and 4 px parent inset. |
| 17–19 | 3 | Move at scroll zero, cap the oversized inset and honor importance. |
| 20–24 | 5 | Auto and four resets leave the header at −2 px after 10 px of scroll. |
| 25–28 | 4 | Unsupported percentage, list, unitless length and overflow leave the earlier 3 px winner. |
| 29–32 | 4 | Static and unset cancel sticking. Escaped sticky and recovery after a malformed pair preserve it. |

Additional [edge controls](../../crates/engine/tests/sticky_flow/edges.rs)
check the content bottom of a padded, bordered parent despite a taller
sibling, two distinct containing blocks and an independently reset
gradient. The native suite also checks transparent hit blocking,
fixed and sticky stack levels, clipped focused text and cancellation.

## Document bands

The [v4 test](../../crates/isolator/tests/sticky_flow.rs) compares
complete Wasmi and native replies before decoding. Each of four masks
supplies a 16-row reference plus six 6-row bands starting at offsets
0, 3, 5, 7, 9 and 10. The linked sheet places an 8×4 blue link at y=3.
The style element changes y to 5 and the attribute narrows it to 4.
For masks 0 through 3 expect (top, width) of (5, 4), (3, 4), (5, 8)
and (3, 8). The red link begins at document row 4 throughout. Check
all band pixels and destinations, including rows where blue covers red.
The independent limit test accepts 1,023 and 1,024 one-row linked
headers, rejects 1,025 with a layout failure and accepts a fresh request.
