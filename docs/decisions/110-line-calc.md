# 110 · Calculated line height

**Offline fixtures · 2026-12-22 · M6 · X1, V01–V02, R05–R06**

## Decision

Extend the [flat sum parser](085-calculated-edges.md) to the length and
percentage branch of [line-height](https://drafts.csswg.org/css-inline-3/#line-height-property).
Use the same term and byte limits, signed coefficients, half-em fallback
for ex and whole-declaration rejection. Keep numbers valid as ordinary
multipliers only. Supporting number calculations would require a separate
result type to preserve multiplier inheritance.

Resolve the percentage against the element’s final font size. Add it to
the signed length and apply [range checking](https://www.w3.org/TR/css-values-4/#calc-range)
to the result. For example, at 20 px, `calc(-10px + 125%)` gives 15 px.
A child with a different font inherits that 15 px. Treating the percentage
as a multiplier on the child would change the inherited height. Carrying
an edge calculation into layout would use the wrong percentage basis.

Keep the sum only in the specified value. This adds space to temporary
text style state but leaves the computed pixel field and reflow path
unchanged. The inherited result stays finite even on overflow. Saturating
font conversions can lose cancellation at extreme magnitudes.

## Compatibility and rollback

This revises the [ADR 108 baseline](108-line-height.md#limits-and-review).
Require computed lines 34, 36 and 37 and valid line 22 to match. Keep the
same [31 calls](../../tests/wpt/README.md#line-height-selection) and exact
input and reference checks. Computed lines 39–41 still require container
units and `sign()`. Computed `normal` remains unobservable as a keyword.
No CSSOM, script, container queries or platform privileges are added.

To roll back, remove the line-height branch and restore the four prior
failure expectations together. Edge support and stored documents require
no migration.

[ADR 115](115-line-sign.md) extends this grammar to numeric calculations,
products, groups and sign with a known ancestor width for cqw. It revises
the three remaining calculation expectations and preserves the keyword skip.

[ADR 180](180-line-normal.md) preserves the calculated result type in the style map and observes the keyword separately.
