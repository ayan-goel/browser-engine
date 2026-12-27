# 199 · Logical margins and padding

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

## Decision

Use the [existing declarations](009-styles.md) to set physical edges.
In horizontal left-to-right flow, inline start and end correspond to
left and right. Block start and end correspond to top and bottom.
A later physical longhand must still be able to replace one half of a
logical shorthand at equal priority. Resolving independent logical
winners after the physical cascade would lose that order.

Store a [pair](../../crates/engine/src/css/edges.rs) alongside the
existing one-side and four-side alternatives. Check the complete list
before applying either side. One component repeats even if the other
side had a different earlier value. A CSS-wide keyword addresses the
whole declaration. Both rollback keywords restore just the selected
user-agent edges in this unlayered fixture cascade. Initial and unset
clear those edges even on elements with nonzero defaults.

Use [ordinary length parsing](085-calculated-edges.md) and the final
element font size for relative units. Keep inherited percentages and
mixed sums in [packed storage](091-compact-edges.md). Resolve them against
each containing width in layout. Auto is distinct from zero, including
on the [block fast path](195-row-cost.md). No extra computed fields or
layout pass. The mapping fixes the writing direction at parse time.
Supporting another direction would require delaying this decision until
the element's writing mode and direction are known.

## Limits and rollback

Only margins and padding use this mapping. No logical borders, sizes,
insets, direction selection, vertical writing, cascade layers or new
calculation grammar. Existing inline style restrictions, input limits,
guest fuel and paint checks still apply. Keep the [authored rows](../../tests/compat/logical_edges.md)
separate from pinned CSS and [check](../verification/rendering.md#logical-edges)
guest replies and link boundaries independently. To restore the earlier
subset, revert the parsing, rollback handling and local controls together
and rebuild the guest. No persisted data, permission or gate changes.

[ADR 268](268-logical-sizing.md) extends the horizontal mapping to sizes and insets.
