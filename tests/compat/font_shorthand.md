# Font shorthand

The [native matrix](../../crates/engine/tests/font_shorthand.rs) contains
48 distinct, original declarations. These expectations come from the
[fixture grammar](../../docs/decisions/198-font-shorthand.md) and arithmetic
below. This is an independent group, outside both the 592 pinned calls
and the earlier 240 local observations.

## Counting

Use a 16 px root and a 20 px italic serif parent with normal weight
and factor 2. Set the target to bold italic 13 px Menlo with a fixed
31 px line, then apply each candidate as important. Each row checks
size, weight, slant, family, computed height kind and value, used height,
inheritance on a 10 px span and a following 37 px width. Count a row
once only if every field matches exactly. Count each mismatch as a
failure and print the input. Missing or duplicate rows, crashes, skips
or timeouts fail the run. No row is skipped. Profiles and controls add
no observations.

## Accepted inputs

Each line below corresponds to one entry of `VALID`, in source order.
Regular and bold use the threshold 600. An omitted slant is upright.
Heights are shown as the computed value and the used pixels on the
target and child. Normal uses a factor of 1.2. A percentage or length
freezes on the target. The last four rows expose the parent on a div
without a UA font override.

| Row | Input | Size | Face | Height | Used px | Child px |
| --- | --- | ---: | --- | --- | ---: | ---: |
| 1 | `20px serif` | 20 | serif | normal | 24 | 12 |
| 2 | `normal 20px Georgia` | 20 | serif | normal | 24 | 12 |
| 3 | `normal normal 20px/normal serif` | 20 | serif | normal | 24 | 12 |
| 4 | `italic 700 20px/1.5 serif` | 20 | bold italic serif | 1.5 | 30 | 15 |
| 5 | `700 italic 20px / 1.5 Georgia` | 20 | bold italic serif | 1.5 | 30 | 15 |
| 6 | `ITALIC BOLD 1em /1.5 SERIF` | 20 | bold italic serif | 1.5 | 30 | 15 |
| 7 | `bold italic 125%/ 120% Menlo` | 25 | bold italic mono | 30px | 30 | 30 |
| 8 | `normal italic 1rem/2em monospace` | 16 | italic mono | 32px | 32 | 32 |
| 9 | `italic normal 10px/2rem serif` | 10 | italic serif | 32px | 32 | 32 |
| 10 | `normal 600 20px monospace` | 20 | bold mono | normal | 24 | 12 |
| 11 | `bold normal 20px serif` | 20 | bold serif | normal | 24 | 12 |
| 12 | `599.5 20px serif` | 20 | serif | normal | 24 | 12 |
| 13 | `1 20px serif` | 20 | serif | normal | 24 | 12 |
| 14 | `1000 0/0 serif` | 0 | bold serif | 0 | 0 | 0 |
| 15 | `0 monospace` | 0 | mono | normal | 0 | 12 |
| 16 | `20px 'Page, Book', Missing Face, 'MENLO', serif` | 20 | mono | normal | 24 | 12 |
| 17 | `20px Georgia, monospace` | 20 | serif | normal | 24 | 12 |
| 18 | `20px/calc(1em + 5px) serif` | 20 | serif | 25px | 25 | 25 |
| 19 | `20px/calc(3 * .5) serif` | 20 | serif | 1.5 | 30 | 15 |
| 20 | `initial` | 16 | serif | normal | 19.2 | 12 |
| 21 | `INHERIT` | 20 | italic serif | 2 | 40 | 20 |
| 22 | `unset` | 20 | italic serif | 2 | 40 | 20 |
| 23 | `revert` | 20 | italic serif | 2 | 40 | 20 |
| 24 | `revert-layer` | 20 | italic serif | 2 | 40 | 20 |

## Rejections

All 24 entries of `INVALID` retain the target's prior five values.
The span must keep bold italic mono and the same 31 px line.

| Rows | Inputs |
| --- | --- |
| 25–29 | `caption`, `bold serif`, `italic 700`, `20px`, `20px/1.5` |
| 30–33 | `-1px serif`, `12pt serif`, `20 serif`, `1001 20px serif` |
| 34–36 | `bold 500 20px serif`, `italic italic 20px serif`, `normal bold italic 20px serif` |
| 37–38 | `small-caps 20px serif`, `oblique 20px serif` |
| 39–43 | `20px 1.5 serif`, `20px/ serif`, `20px/-1 serif`, `20px/1/2 serif`, `20px/calc(1 + 1px) serif` |
| 44–48 | `20px Unknown`, `20px serif,`, `20px serif,,Menlo`, `20px serif, inherit`, `20px serif, url(face)` |

## Independent controls

The [native controls](../../crates/engine/tests/font_shorthand/controls.rs)
cover priority, UA rollback, container widths and quoted fallback names.
With half-em advances, the heading “Start here” fits exactly at 100 px.
At 99 px the two words occupy 50 and 40 px on separate lines. The
42 px code link moves down by 24 px and retains the second destination.

The [guest control](../../crates/isolator/tests/font_shorthand.rs)
compares each complete v4 response to native bytes. Independently
check every RGBA pixel and hit in the 64 × 72 window. All boxes start
at x = 0. Link ink and background are red on a white page. The heading
has six digits and the sample has four. Pinned serif digits advance
half an em. At 20 px only four fit in the 40 px column. Each mask
blocks elements on bit 0 and attributes on bit 1. The linked sheet
continues to supply the 12 px fallback with a 16 px line.

| Mask | Chapter rectangles, width × height | Example rectangle, width × height | Total height |
| --- | --- | --- | ---: |
| 0 | 40 × 24 then 20 × 24 | 32 × 20 | 68 |
| 1 | 36 × 16 | 32 × 20 | 36 |
| 2 | 40 × 24 then 20 × 24 | 24 × 16 | 64 |
| 3 | 36 × 16 | 24 × 16 | 32 |

See the [verification commands](../../docs/verification/rendering.md#font-shorthand).
