# Block overflow

The [native matrix](../../crates/engine/tests/overflow_scroll.rs)
selects 24 original declaration sequences. Each counts once after
the owner's computed mode, the child's initial visible mode, scroll
translation, document height, link rectangle and edge hits agree.
Six inputs cover the default and all five keywords. Two cover casing
and escapes, five cover inheritance and resets, four cover order and
importance, and seven cover invalid or unsupported declarations.
The boxless parent supplies auto for explicit inheritance only.
These are local expectations, separate from the pinned WPT vectors.

A 9 × 10 link starts at the origin of a 4 × 3 block. Request (15, 2).
The horizontal excess is 5 and the vertical excess is 7. Each rectangle
starts at (0, 0) and excludes the indicated right and bottom edges.

| Mode | Link paint origin | Visible right and bottom | Document height |
| --- | --- | --- | --- |
| visible | (0, 0) | (9, 10) | 10 |
| clip | (0, 0) | (4, 3) | 3 |
| hidden, auto, scroll | (−5, −2) | (4, 3) | 3 |

The padding control uses an 8 × 6 border box. The blue padding starts
at (1, 1), the red link at (2, 2) and the black trailing borders at
column 7 and row 5. The following sibling ends at row 7.
[Offset checks](../../crates/engine/tests/overflow_scroll/offsets.rs)
move an inner port to (2, 5), intersect it with the outer port ending
at (6, 9) and compare 2× replay after three CSS pixels of document
scroll with a band starting at physical row 6. A scrolled gradient
keeps its original four-column sampling interval. Invalid requests,
foreign handles, text runs, empty space and zero clips have separate
controls.

The [guest tests](../../crates/isolator/tests/overflow_scroll.rs)
compare native and isolated v4 replies byte for byte, then check
every pixel and link against independent integer rectangles. A linked
sheet places the red link at (1, 2). Masks 0 and 2 allow the outer
style element and end the link at (4, 5). Mask 1 allows only the
inner attribute and ends it at (6, 7). Mask 3 blocks both and ends
it at (9, 10). Document height equals that bottom in every band.
Use offsets 0, 3, 5 and 7. Linked auto and scroll each leave just
the first two blue rows and their first target under mask 3.
The 18 replies and additional native controls add no matrix cases.
