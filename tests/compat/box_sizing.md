# Offline box sizing

[ADR 188](../../docs/decisions/188-box-sizing.md) tests one property in
styled fixtures. The [24 cases](../../crates/engine/tests/box_sizing.rs)
are original HTML and CSS fragments with hand-calculated expectations.
No browser reference rendering, page loads, external test inputs or scripts.
Keep these results separate from the [592 pinned observations](../wpt/README.md#combined-observations).

## Selection and counting

Select every literal row in `authored_border_rectangles` once. The runner
requires 24 distinct names and 24 distinct fragments. Each row changes a
specific sizing condition or layout context. Use a 320 px viewport, zero
body margin and line height, a fixed 8 px per byte for ASCII fallback
and no decoded image. The red target starts at 80 by 24 CSS px with
4 px padding and 2 px solid black borders on each side. Inline rules
override those defaults. Require one red fill with the exact border
rectangle below. A mismatch on any component fails that row.

| Case | Sizing condition | x, y, width, height in CSS px |
| --- | --- | --- |
| default | Initial content size plus 12 px per axis | 0, 0, 92, 36 |
| reset | Explicit content-box replaces border-box | 0, 0, 92, 36 |
| form | 100% of body | 0, 0, 320, 24 |
| field | 100% block input in 75% form | 0, 0, 240, 24 |
| card | Half width with centered margins | 80, 6, 160, 24 |
| panel | Inherit sizing and halve 80 px of parent content height | 8, 8, 304, 40 |
| local | No implicit inheritance | 0, 0, 92, 36 |
| floor | Asymmetric padding and borders exceed both dimensions | 0, 0, 20, 12 |
| border | 4 px horizontal border minimum | 0, 0, 4, 24 |
| padding | Vertical percentage padding uses 320 px width | 0, 0, 80, 32 |
| auto | Fill between margins and enclose 11 px child | 7, 0, 306, 23 |
| indefinite | Unresolved percentage height encloses 8 px child | 0, 0, 80, 20 |
| relative | 8 em at 12 px and 2 rem at 16 px | 0, 0, 96, 32 |
| atomic | Definite inline-block | 0, 0, 80, 24 |
| shrink-wrap | Auto inline-block around 60 by 18 child | 0, 0, 72, 30 |
| flex | Half of 180 px flex content width | 10, 10, 90, 24 |
| flex-shrink | Split 88 px between equal 68 px content bases | 44, 0, 56, 24 |
| grid | Stretch to 60 px row inside padded grid | 10, 10, 300, 60 |
| grid-track | Second item forces a 100 px overflowing track | 0, 0, 100, 36 |
| float | Right float with 5 px outside margin | 235, 0, 80, 24 |
| position | Absolute box at a quarter of viewport width | 0, 0, 80, 24 |
| table | Width and minimum height of table grid | 0, 0, 80, 24 |
| cell | Decorated cell sets both table minima | 0, 0, 80, 24 |
| fallback | Missing block image reserves declared space | 0, 0, 80, 24 |

## Results and limits

Before implementation, four rows matched at `070da2c` (default, reset,
local and auto). The other 20 differed. The Linux debug and release builds each passed
24 of 24 with zero failures, skips, timeouts or crashes. See the
[verification guide](../../docs/verification/rendering.md#box-sizing)
for reproduction and the [progress entry](../../docs/progress.md#box-sizing)
for profile results. Repeated builds and the separate cascade, image,
intrinsic sizing, resize, paint, hit, depth and guest controls contribute
no extra rows. This sample checks horizontal fixture geometry. It makes
no claim about native form controls, full CSS sizing or live sites.
