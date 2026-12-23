# Authored emergency wrapping

The [matrix](../../crates/engine/tests/overflow_wrap.rs) fixes **24**
distinct local HTML fragments. Each has a unique name and source.
No external input or rendering is involved. Use a 30 px viewport,
zero body margin and 20 px lines. Count 10 px per character except
for U+0301 and U+0302, which share the preceding base advance.
Compare every line's complete text in run order, consecutive y positions
from zero and total height. Count each fragment once. No filtering or
skips. A duplicate, missing observation, mismatch, timeout or crash
fails the run.

## Hand-derived lines

Each comma below separates lines. A dot stands for one preserved
or collapsed space. The marks row uses a decomposed e with two accents.

| Name | Expected lines | Distinction |
| --- | --- | --- |
| default | ABCD | Overflow by default |
| normal | ABCDEF | Explicit ordinary wrapping |
| anywhere | ABC, DEF, G | Two cuts |
| break-word | ABC, DEF | Exact last fit |
| alias | /re, ad/, 7 | Path inside a link |
| inherit | ABC, D | Boxless ancestor |
| reset | ABCD | Initial overrides inherited alias |
| important | ABC, DE | Alias wins by priority |
| recovery | ABC, DE | Reject two keywords |
| natural | A, BB, CCC | Earlier spaces win |
| fresh | A, ABC, D·Z | Move the word first and reuse its last line |
| forced | AA, BBB, B | Explicit break |
| nowrap | AB·CDEF | Collapse without wrapping |
| pre | A··B, CDEF | Preserve spaces and newline |
| pre-line | ABC, D, EFG, H | Trim spaces at the newline |
| pre-wrap | ABC···, DEF, G | Hang three spaces |
| break-spaces | ABC, D··, EF | Count both spaces |
| marks | ABé̂, CD | Both marks stay with the base |
| unicode | Éøç, àß | Split at UTF-8 boundaries |
| styled | ABC, DEF | Break across a bold run |
| edges | AB, CD, E | Five pixels at each outside edge |
| zero | X, Y, Z | Consume one cluster despite no space |
| min-anywhere | ABC, DE | Shrink the auto inline block |
| min-break-word | ABCDE | Keep the 50 px intrinsic floor |

## Separate controls

[Native controls](../../crates/engine/tests/overflow_wrap/controls.rs)
exercise variable advances, measured work, cancellation, reflow, table
widths, floats and link bounds. [Guest controls](../../crates/isolator/tests/overflow_wrap.rs)
compare complete replies and every pixel and destination in the mask
fixture, with a second offset window. Neither adds rows. Keep the
[592 upstream observations](../wpt/README.md#combined-observations)
independent. See [ADR 194](../../docs/decisions/194-overflow-wrap.md)
and [reproduction](../../docs/verification/rendering.md#emergency-text-wrapping).

## Results

With tests added to `df839db`, 7 passed and 17 failed on Linux debug.
Only default, normal, reset, natural, nowrap, pre and min-break-word
matched. No crashes, timeouts or skips.

On x86-64 Linux with Rust 1.88.0, [revision 0.87-wrap.1](../../docs/progress.md#emergency-text-wrapping)
passed all 24 of 24 in debug and release. Zero failures, skips, timeouts
or crashes. The two separate fixed paint observations failed in both
profiles. Neither contributes to the denominator.
