# Local HTML attribute selector observations

Use all 48 literal selectors in [attributes.rs](../../crates/engine/tests/attributes.rs)
once, in array order. This is original project HTML and CSS with hand-written
expectations. No browser output, external reference, WPT rows or network
inputs supply the oracle. Keep the [592 pinned observations](../wpt/README.md#combined-observations)
separate. See [ADR 187](../../docs/decisions/187-attributes.md) for syntax
and [reproduction](../../docs/verification/rendering.md#html-attribute-selectors)
for commands.

## Selection and matrix

Each fresh document contains one probe inside its original parent and a
separate `#check` element. Both start at 7 px width. Place `#check` first
in the candidate selector list, give that list a width of 31 px and set
a height of 13 px on all elements in a following rule. Use both computed
widths and heights before counting one result. A lookup fails the test.
Reject duplicate selectors and any change in the total.

| Expected outcome | Check width | Probe width | Check and probe height |
| --- | --- | --- | --- |
| Hit | 31 | 31 | 13 |
| Valid miss | 31 | 7 | 13 |
| Rejected list | 7 | 7 | 13 |

The one-based indices below refer to the three fixed arrays in the source.
The two valid groups use every entry with its literal Boolean expectation.

| Array and probe | Hit indices | Valid miss indices | Rejected list indices |
| --- | --- | --- | --- |
| LINKS, navigation anchor | 1, 3–4, 6, 8–9, 11, 13, 17–20, 24 | 2, 5, 7, 10, 12, 14–16, 21–23 | None |
| CONTROLS, form input | 1–2, 4, 8–9, 11 | 3, 5–7, 10, 12 | None |
| REJECTED, navigation anchor | None | None | 1–12 |

The anchor covers missing and empty values, folded names, case flags,
decoded text, Unicode, quoted commas and brackets, whole words, language,
ancestor conditions and anchored prefix and suffix tests. The input
covers required and disabled presence, HTML casing, exact overrides,
explicit form values, dash boundaries and compound conditions. The last
group exercises empty syntax, bad operators and operands, invalid flags,
function syntax, namespace syntax and escapes. Rejecting unsupported
syntax is an engine requirement, including for valid CSS outside the subset.

## Linux results

| Group | Selected | Passed | Failed | Skipped |
| --- | --- | --- | --- | --- |
| LINKS | 24 | 24 | 0 | 0 |
| CONTROLS | 12 | 12 | 0 | 0 |
| REJECTED | 12 | 12 | 0 | 0 |
| Total | 48 | 48 | 0 | 0 |

[Revision 0.86-attribute.1](../../docs/progress.md#html-attribute-selectors)
covers the same rows in debug and release. Neither run crashed or timed
out. Geometry after edits, cancellation, guest masks, allocation controls
and parser boundaries add no rows. No CSSOM, scripting, dynamic form
validation, general selector conformance or M6 acceptance claim.
