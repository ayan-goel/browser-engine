# 269 · Calculated dimensions

**Offline fixtures · 2026-12-26 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Extend the [flat sums](085-calculated-edges.md) to width and height
and their [logical names](268-logical-sizing.md). Reuse the existing
token, custom property, byte and arithmetic limits. Follow the
[CSS Values calculation rules](https://www.w3.org/TR/css-values-4/#calc-func)
for preserving percentage terms and applying range restrictions.

## Definite and indefinite sizes

Resolve a sum without percentages to nonnegative pixels using the final
element and root font sizes. Remember whether any term was a percentage,
even after variable expansion or cancellation. In an auto-height parent,
a child with `height:calc(0% + 10px)` can depend on its content while
`height:calc(10px)` is definite. Folding both to pixels loses that distinction.

Pass the signed pixel term and percentage to each layout. Clamp after
adding the current percentage contribution and before converting a
border box to content size. Use existing [limits](230-box-limits.md)
and image ratio rules. Treat calculated percentage heights as dependent
when a flex or grid item stretches. Keep the same second-pass limits.
Percentage-dependent images retain their natural contribution while
a flex line still has no width basis.

## Storage

Keeping two full sums in the temporary style exceeded the 592-byte
64-bit budget. Share each parsed sum across matching elements until
font resolution. This adds a reference-counted allocation for a
calculated declaration. The computed value has no link to this data.

Extend [compact edge storage](091-compact-edges.md) using the remaining
two-bit axis tag. The ordinary payload holds pixels for a mixed value.
One optional pair in the style extension owns the percentage coefficients
at full precision. A mixed style pays for this allocation and the
extension. Already extended styles gain one pointer. Plain styles keep
their inline size. Cloned and collapsed table frames retain their pair.

## Limits

No nested functions or multiplication in dimensions. Mixed cell and
column widths do not yet contribute constraints to the table track
solver. No new data source, permission, worker limit or wire field.

See [results](../progress.md#calculated-dimensions) and
[verification](../verification/rendering.md#calculated-dimensions).

[ADR 270](270-size-comparisons.md) extends the axis payload for responsive comparisons.
