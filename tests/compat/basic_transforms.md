# Basic block transforms

The [native matrix](../../crates/engine/tests/basic_transforms.rs)
counts 36 distinct declarations once each. Four reset or identity
values and 16 other supported values use the hand-derived box below.
The remaining 16 declarations must preserve the earlier one-pixel
translation on both axes. Compare all four link rectangle coordinates
exactly. Report passed, failed and skipped on the fixed denominator.

The undisturbed 8 by 4 block starts at (8, 8), with center (12, 10).
A 50% horizontal shift contributes four pixels and a 25% vertical
shift contributes one. Scale two doubles both extents and places
the top left at (4, 6). Translating two pixels right after scaling
gives (6, 6). Scaling that translation too gives (8, 6).
Invalid values retain (9, 9) with the original extents.

Additional checks cover both sides of the list, function byte and
scale limits, border-box percentages, explicit inheritance, duplicate
fragment owners, auto height on resize, transparent links, source
order and importance. [Text replay](../../crates/engine/tests/basic_transforms/replay.rs)
compares uniform doubling with a larger type size and requires two
identical columns per original pixel for horizontal doubling.
Check each physical font axis at 511, 512 and 513 pixels, cancellation
with warm ink, exact bands, zoom, scroll, focus and control clips.
Verify the rebased run index inside an atomic parent and the first
red, green, blue and transparent row of the doubled GIF fixture.

The [guest test](../../crates/isolator/tests/basic_transforms.rs)
compares complete native and guest replies and checks an independent
black-to-white ramp. At each pixel center round 255 times the fraction
across the full transformed box. All other pixels are opaque white.
Only the box returns the destination next.

| Blocked styles | Top left | Width by height | Gray columns |
| --- | --- | --- | --- |
| Neither or element only | (6, 2) | 2 by 8 | 64, 191 |
| Attribute only | (2, 2) | 8 by 8 | 16, 48, 80, 112, 143, 175, 207, 239 |
| Both | (2, 1) | 4 by 4 | 32, 96, 159, 223 |

Each of four masks uses offsets 0, 3 and 8 on a 12 by 6 surface,
giving 864 pixel and link pairs. Four more replies check text hits
with and without a horizontal stretch. None of these controls add
cases to the local matrix or the separate 592 pinned observations.
