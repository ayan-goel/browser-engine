# Local structural selector observations

The [native test](../../crates/engine/tests/structural.rs) fixes 48
unique selector strings and two original fragments. The expectations
come from counting elements by hand. No reference browser, downloaded
cases or external measurements. Keep these observations independent
of the [592 pinned controls](../wpt/README.md#combined-observations).
See [ADR 192](../../docs/decisions/192-structural.md) and the
[verification procedure](../../docs/verification/rendering.md#structural-selectors).

## Oracle

Each fresh page gives all elements width 7 px. Put `#check` and the
literal selector in a single list setting width 23 px. A following rule
sets height 11 px. Require all seven heights, the width of every named
element and the separate check width. For valid selectors the check is
23 px even on a miss. For rejected lists all seven widths stay at 7 px.

The list contains six items a through f. The second is hidden and the
third carries class hot. Text and comments between them occupy no
positions. The table has two rows in the first body (a b, c d) and
one in the second (e f). Columns and rows restart at one in each parent.
The table below gives the 23 px subjects in source array order, excluding
the check. A dash denotes a valid miss.

| Array | One-based rows | Expected subjects |
| --- | --- | --- |
| ITEMS | 1–6 | a, f, –, ace, bdf, c |
| ITEMS | 7–12 | b, –, –, abcdef, def, abc |
| ITEMS | 13–18 | bdf, ace, ad, bdf, d, – |
| ITEMS | 19–24 | bdf, c, b, ce, –, abcdef |
| CELLS | 1–8 | cd, bf, e, ef, cd, f, ace, – |
| INVALID | 1–16 | Reject all lists, including the check arm |

The invalid rows cover arguments on simple pseudo-classes, extra
colons, missing or separated function bodies, broken sign and digit
sequences, decimal and exponent spelling, a nested comma, filtering,
calculation and the first coefficient over budget. Count one mismatch
per input even when several subjects differ. Duplicate or missing
rows, crashes and timeouts fail the run. No skip path.

## Linux results

| Group | Selected | Passed | Failed | Skipped |
| --- | ---: | ---: | ---: | ---: |
| ITEMS | 24 | 24 | 0 | 0 |
| CELLS | 8 | 8 | 0 | 0 |
| INVALID | 16 | 16 | 0 | 0 |
| Total | 48 | 48 | 0 | 0 |

See the [progress entry](../../docs/progress.md#structural-selectors)
for profiles, failures and separate controls. Replaying a build or an
edit, checking another mask and comparing guest bytes add no rows.
