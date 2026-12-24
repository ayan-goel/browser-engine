# Authored text spacing

The [matrix](../../crates/engine/tests/text_spacing/cases.rs) fixes **48**
pairs of original local fragments. The first uses one tested property.
The [reference](../../crates/engine/tests/text_spacing.rs) spells the same
result with margins, forced breaks or literal text and may not contain
any of the four property names. Paint both through the bundled fonts at
120 × 96 CSS pixels and 1× scale.

One observation requires equal RGBA bytes, equal link destinations at
all 11,520 pixel centers and equal document height. Names and sources
are unique and every reference must contain black ink. No filtering or
skips. A mismatch, missing row, timeout or crash fails the run.

At 20 px the pinned serif digits advance 10 px and a space 5 px. Whole
pixel spacing therefore lands separate reference runs on the same grid
as one spaced run. Case rows compare identical run boundaries, so
their fractional advances and kerning also match.

| Group | Rows | Coverage |
| --- | ---: | --- |
| Letter spacing | 21 | Units, sign, inheritance, resets, priority, rejection, wrapping, cuts, marks, alignment, links, shrink-to-fit, table cells and tabs |
| Word spacing | 8 | Units, sign, no-break and collapsed spaces, wrapping, combination and rejection |
| Case | 11 | Three mappings, expansions, accents, word joins, inline edges, reset, escapes and rejection |
| Indentation | 8 | Units, sign, centering, child blocks, shrink-to-fit, cuts and rejection |

## Separate controls

[Native controls](../../crates/engine/tests/text_spacing/controls.rs)
check source prefixes across an expansion, underlines, form resets,
words cut between lines, floats, table cells, negative tracking, run
limits and computed values. [Guest controls](../../crates/isolator/tests/text_spacing.rs)
compare complete replies under four style masks, scrolled hits, literal
case and recovery from a refused expansion. Neither adds rows. Keep the
[592 upstream observations](../wpt/README.md#combined-observations)
independent. See [ADR 231](../../docs/decisions/231-text-spacing.md)
and [reproduction](../../docs/verification/rendering.md#text-spacing).

## Results

With the tests added to `40fff81`, 3 of 48 rows passed and 45 failed on
Linux debug. Only letter-normal, letter-initial and case-none matched.
During development three rows had the wrong reference. The inherited
row used bold text on one side, the marks row used a fractional base
advance and the table cell was 5 px too narrow for its spaced space.
The corrected set also gives 3 passes and 45 failures on `40fff81`.

On x86-64 Linux with Rust 1.88.0, [revision 0.95-spacing.1](../../docs/progress.md#text-spacing-and-case)
passed all 48 of 48 in debug and release, with no skips.
