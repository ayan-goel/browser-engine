# 270 · Responsive size comparisons

**Offline fixtures · 2026-12-26 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Extend [calculated dimensions](269-calculated-dimensions.md) with
[CSS comparison functions](https://www.w3.org/TR/css-values-4/#comp-func).
A card can fill a narrow column minus a gutter and stop growing at a
fixed width. Retain the percentage until its own containing axis is
known. Inheriting the parent's final pixel result would use the wrong
column on a nested card.

## Parsing and use

Use the same argument byte and numeric term limits as flat sums.
Charge every argument, including one optional calc wrapper around a
whole sum, to the same 32-term budget. The outer tokenizer keeps
nested commas intact. Unknown units, invalid separators and unsupported
expressions invalidate the entire declaration. Keep variable substitution
and the original style source restrictions.

For min and max, reduce all fixed arguments with the final font sizes.
At most one argument can depend on a percentage. This makes the used
size a comparison between a single affine function and a fixed length.
Keep the signed addend through resolution. For clamp use two fixed
lengths around a fixed sum or one percentage. Apply the upper bound
first so the lower wins if they cross. Floor the result at zero before
applying box sizing and the element's other size constraints.

## Cost and limits

A retained expression tree would allow arbitrary nesting but require
repeated work for each layout. These cases need at most three full
precision coefficients per axis. Keep one in the existing payload and
the other terms behind the same optional pointer used by mixed sums.
Plain styles have no new field. Owned lengths and the extension for
mixed dimensions take more space. The computed style and temporary
cascade budgets still apply. No new dependency or worker privilege.

This covers width and height and their logical names. It excludes
min-width and other separate limit properties, comparisons between
multiple percentage expressions, mixed clamp bounds, viewport units,
general nesting and track constraints on table cells and columns.

See [results](../progress.md#responsive-size-comparisons) and
[verification](../verification/rendering.md#responsive-size-comparisons).

[ADR 271](271-responsive-limits.md) extends size comparisons to minimum and maximum dimensions.
