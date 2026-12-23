# 108 · Offline WPT line height

**Partial M6 evidence · 2026-12-22 · X1, V01–V02, R05–R06**

## Decision

Use every call in the [three line-height files](../../tests/wpt/README.md#line-height-selection)
at the [existing pin](027-offline-wpt.md). The engine exposes line height
in pixels, while font weight collapses to a bold flag. Line height allows
a direct comparison with the upstream numeric references, including
fractional percentages. Keep the harness offline and read only quoted
literal fields. Running the upstream scripts would require CSSOM and a
script environment outside this test.

Check [declaration counts](../../crates/engine/src/css/typography_tests.rs)
before the cascade. In a fresh document per call, also verify the
[computed height](../../crates/engine/tests/wpt/line_height.rs) and the
declaration after it. A prior 17 px value distinguishes a rejected input
from a computed zero or the inherited 48 px. Validity calls supply no pixel
reference, so their pixel checks are local controls.

## Limits and review

The [1.2 multiplier](../contracts/rendering.md) is a fixture choice.
Do not count it as evidence of the computed keyword `normal`. Report that
one comparison as skipped, even though the parser accepts it.

[Calculated edges](085-calculated-edges.md) deliberately restrict `calc()`
to margin and padding. Count all seven rejected line-height calculations
as known failures, including the three with `sign()` and container units.
Require the exact input, reference, rejection and fallback at each line.
A different failure or an improvement requires review. Removing those
calls would hide the gap. Changing the grammar would need separate
scope and tests. No product behavior or gate changes here.

[ADR 110](110-line-calc.md) revises four of these expectations after
adding flat sums. The three remaining failures and keyword skip stay pinned.

[ADR 115](115-line-sign.md) closes the three calculation gaps in the
pinned container context. The computed keyword comparison remains skipped.

[ADR 180](180-line-normal.md) replaces the keyword skip with a typed comparison and equal-pixel controls at the original pin.
