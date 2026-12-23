# Local functional selector observations

The [native matrix](../../crates/engine/tests/selector_lists.rs) uses
48 unique literal selectors and one original fragment. The expected
sets below come from the element order and attributes alone. Keep
this denominator separate from the [240 local observations](README.md)
and the [592 pinned observations](../wpt/README.md#combined-observations).
No browser comparisons or downloaded cases.

## Oracle

The first nav has class `front`. Its three links are a (class `pick`,
key `X,Y`), b (hidden) and c (classes `pick last`, key `end)`).
Ignore text and the comment between elements. The second nav has only
d (class `last`, key `x,y`). The two navs are siblings inside main.
Each key is the value of `data-key`.

Give every element width 3 px. Put `#check` and the selector in one
rule setting width 17 px, then set all heights to 6 px in a later rule.
For each accepted selector require width 17 on the separate check
element and precisely the links listed below. A dash is an accepted
miss. Rejection leaves all five widths at 3. Check all five heights.
Count a selector once, even if several values disagree. Duplicate
selectors, missing subjects, crashes or timeouts fail the run.
There is no skip path.

| Array | Rows starting at one | Expected links |
| --- | --- | --- |
| MATCH | 1–6 | ad, acd, b, abcd, bd, – |
| MATCH | 7–12 | abd, c, ac, c, bc, d |
| MATCH | 13–18 | a, cd, c, abc, d, ab |
| MATCH | 19–24 | bcd, b, abc, acd, –, acd |
| FORGIVING | 1–6 | c, cd, d, b, b, a |
| FORGIVING | 7–12 | c, ac, d, –, –, – |
| REJECT | 1–12 | Reject the whole rule, including the check |

The forgiving rows include discarded combinators, unsupported
predicates, malformed suffixes, empty slots and an invalid negation.
The rejection rows include empty exclusions, nested unsupported arms
under negation and invalid outer syntax. [ADR 197](../../docs/decisions/197-selector-lists.md)
defines recovery and limits.

## Linux results

| Array | Selected | Passed | Failed | Skipped |
| --- | ---: | ---: | ---: | ---: |
| MATCH | 24 | 24 | 0 | 0 |
| FORGIVING | 12 | 12 | 0 | 0 |
| REJECT | 12 | 12 | 0 | 0 |
| Total | 48 | 48 | 0 | 0 |

The [verification guide](../../docs/verification/rendering.md#functional-selector-lists)
covers separate specificity, boundary, edit, allocation and guest checks.
See the [progress entry](../../docs/progress.md#functional-selector-lists)
for profiles and checkpoint results. Replays add no observations.
