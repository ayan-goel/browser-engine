# 085 · Calculated box edges

**Adopted for offline fixtures · 2026-12-22 · R05–R06, V01–V02, X1**

## Decision

Extend [fixture styles](009-styles.md) with the [flat additive subset](../contracts/rendering.md#calculated-edges)
of [CSS Values math functions](https://www.w3.org/TR/css-values-4/#calc-func).
Follow [CSS Box](https://www.w3.org/TR/css-box-3/#paddings) for percentage
bases and padding's nonnegative range. A negative literal padding is invalid.
A calculation can cross zero on resize, so apply [range checking](https://www.w3.org/TR/css-values-4/#calc-range)
once its result is known.

Tokenize each function body only after checking its byte length. The existing
outer tokenizer still scans the whole component to find its boundary.
Limit flat sums to the CSS Values minimum capacity of 32 terms. Reject
unsupported or excessive expressions as a unit, preserving earlier cascade
choices. Combine like units in fixed storage. Resolve em, ex and rem before
inheritance. Use the half-em fallback because font measurement is unavailable
to the style pass. Saturate overflowing font conversions at finite extremes
as for ordinary relative lengths. Carry the signed offset, percentage and
range in `Length::Calc` until normal flow supplies the containing width.

## Alternatives and cost

An expression tree could support nested functions but would add allocation
and traversal to each declaration. Resolving percentages during style
computation would bake one layout into the reusable map. Keeping two f64
components preserves precision at a cost to every computed style. On
x86-64 Linux with Rust 1.88.0, `Length` grew from 16 to 24 bytes and
`Computed` from 232 to 312. Process memory was not measured.
[ADR 089](089-style-memory.md) records the subsequent Apple Silicon size
and native process measurements.
Recheck target budgets before expanding scope.

Continue the [literal WPT adaptation](027-offline-wpt.md) with normal-flow
geometry for the nine explicit pixel references. It verifies the used
values without implementing CSSOM or the upstream positioned layout.
See the [selection and limitations](../../tests/wpt/README.md#margin-and-padding-selection).

[ADR 091](091-compact-edges.md) replaces the per-field storage with grouped
unit tags and records the follow-up Linux comparison.
[ADR 110](110-line-calc.md) reuses the parser for line height with a
font-size percentage basis.

[ADR 269](269-calculated-dimensions.md) adds flat calculations and optional percentage storage for width and height.
