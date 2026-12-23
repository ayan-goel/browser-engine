# Authored LTR text alignment

The [selection](../../crates/engine/tests/text_align.rs) consists of exactly
24 original HTML fragments with local CSS. Each receives the same
zero-margin body, 100 px viewport, 20 px inherited line height and 10 px
per Unicode scalar. No upstream input, script or external rendering is
used. One observation requires the complete ordered list of text, x, y
and advance tuples to match literal expectations. Duplicate names or
input strings fail. There is no selection filter. The [592 pinned
observations](../wpt/README.md#combined-observations) stay separate.

## Matrix

The x values below follow run order in CSS pixels. Derive each offset
from the free interval after edges and float exclusions, allowing half
pixels for centering. The cases intentionally cover both unshifted and
shifted results. The Rust table also fixes every line and advance.

| Case | Distinction | Expected x |
| --- | --- | --- |
| default | Initial start with collapsed edges | 0 |
| start | Override inherited end | 0 |
| left | Override inherited center | 0 |
| fraction | Half of 61 px spare | 30.5 |
| right | Collapse a multi-space gap | 70 |
| end | Percentage content width inside margin, padding and border | 38 |
| inherit | Pass through contents and restore the parent width | 50, 90 |
| inline | Ignore a conflicting inline value on the containing line | 35, 45 |
| wrap | Fit each soft line and the shorter last line independently | 5, 5, 45 |
| break | Explicit breaks with an empty line between | 35, 45 |
| pre-line | Discard collapsible edges around an LF | 90, 80 |
| nowrap | Preserve the leading edge on overflow | 0 |
| tabs | Resolve an eight-space stop before translation | 10, 20, 90 |
| hang | Exclude two soft trailing pre-wrap spaces | 20, 10 |
| preserve | Count fitting spaces at LF and end of block | 70, 80 |
| spaces | Count break-spaces at a soft break | 5, 25 |
| mixed | Hang only the pre-wrap suffix of a joined run | 20, 10 |
| float | End right and left exclusions on consecutive lines | 40, 45, 30 |
| inside-float | Separate float and outer content widths | 30, 90 |
| outside | Keep the outside list marker fixed | 12, 90 |
| inside | Include the inline marker and its space | 30, 50 |
| table | Align in two equal tracks with a cell override | 40, 70 |
| atom | Center inside a right-aligned atomic box | 55, 90 |
| recovery | Retain right across invalid important input and apply following width | 40 |

## Results

On Linux x86-64 at the parent revision `070da2c` with this test added,
4 passed and 20 failed. Only default, start, left and nowrap matched.
With ADR 189, both debug and release passed all 24 of 24, with zero
failures, skips, timeouts or crashes on Rust 1.88.0.
The denominator excludes [cascade checks](../../crates/engine/src/css/text_align_tests.rs),
[native controls](../../crates/engine/tests/text_align/controls.rs)
and [guest masks](../../crates/isolator/tests/text_align.rs).
See [reproduction](../../docs/verification/rendering.md#horizontal-text-alignment)
and [ADR 189](../../docs/decisions/189-text-align.md) for assumptions.
The sample measures this horizontal fixture contract only. It makes
no claim about justification, bidi layout or general standards coverage.

## Allocation control

For a separate local comparison in each host profile, use the existing
[request counter](../../crates/engine/examples/viewport-alloc/counter.rs).
Parse a zero-margin body with white-space pre-wrap and one of the five
text-align keywords. Give it 64 consecutive copies of this fragment.

```html
<div><a href=x>A  BBB C</a><b style='display:inline-block;width:24px'>DD</b></div>
```

Measure one `styled::layout` per keyword at 55 px with a 10 px ASCII
advance. Exclude parsing and style computation. Check 64 links and
192 runs. In start, left, center, right and end order, the first run
begins at 0, 0, 22.5, 45 and 45 px. Compare request counts and bytes
across the five layouts. This measures neither live memory nor timing.

On x86-64 Linux, the scratch comparison using the checked-in counter
and the same engine libraries as the tests gave 1,261 requests for
345,372 bytes per layout in all ten runs (five values in each profile).
