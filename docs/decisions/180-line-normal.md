# 180 · Computed normal line height

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

The factor of 1.2 for layout was replaced by [ADR 257](257-page-details.md).

## Decision

Expose the [computed value](https://drafts.csswg.org/css-inline-3/#line-height-property)
through [Computed::computed_line_height()](../../crates/engine/src/css/computed.rs).
Return `LineHeight::Normal`, `Factor(f64)` or `Px(f64)`. Preserve the
winning kind through the cascade and inheritance. Use the expression
type from [ADR 115](115-line-sign.md) for calculations. The
[ADR 110](110-line-calc.md) font basis and all existing range checks
still apply. An unavailable query width leaves the prior winner intact.

Keep `line_height` as the used pixel value. Resolve the keyword to
1.2 times the element's final font size for fixture layout. At 40 px,
`normal`, `1.2` and `120%` all give 48 px. On a 20 px descendant, the
keyword and factor give 24 px while the percentage stays at 48 px. Dividing
used pixels by font size would lose precision and fail at zero or after
saturation. A tag alone would lose the actual factor after the cascade.
The computed map now contains all three forms, so remove the temporary
factor from the ancestor stack.

## Storage

Extend the [compact length storage](091-compact-edges.md). Keep the
line coefficient at full precision and its discriminant separate.
Pack each edge's existing unit into four bits, retaining both calculated
range variants. Two groups of four tags and two axis tags now use six
bytes. This leaves room for the line tag within the same alignment
boundary. Each edge read must unpack its tag. Keep every coefficient
inline and avoid an allocation or a reference back to the document.
[Round-trip all 625 combinations](../../crates/engine/src/css/lengths.rs)
with equal coefficients. Compare all pinned box calls and the paired
native scenes, pixels and allocation requests. These sizes are checks
on the fixture build, with no ABI guarantee.

## Evidence and rollback

Replace the [ADR 108 keyword skip](108-line-height.md#limits-and-review)
only for computed line 24. Check the exact call, its computed keyword
and the local 48 px conversion in the [pinned context](../../tests/wpt/README.md#line-height-selection).
In separate controls change the parent to a factor and verify replacement
of both an explicit factor and a fixed length with identical pixels.
Count the call once. No CSSOM, serialization or script execution.

[Verification](../verification/rendering.md#offline-line-height-vectors)
covers font changes, geometry, masked frames and both paint observations.
To revert, restore the earlier tags, factor stack, pixel-only computation
and keyword skip together. No persisted styles or gate changes.

[ADR 189](189-text-align.md) retains the three height kinds and shares
the line tag byte with inherited text alignment.
