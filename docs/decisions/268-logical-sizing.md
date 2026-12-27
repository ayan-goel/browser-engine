# 268 · Logical sizes and insets

**Offline fixtures · 2026-12-26 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Extend the horizontal left-to-right mapping of
[logical margins and padding](199-logical-edges.md) to the
[sizing](https://www.w3.org/TR/css-logical-1/#dimension-properties)
and [inset](https://www.w3.org/TR/css-logical-1/#inset-properties)
properties used by cards and overlays.

## One winner per side

Route inline size to width and block size to height, including min
and max variants. Use the current physical value grammar and the
same storage, so the final declaration still wins at equal priority.
An independent logical pass would lose the order of competing rules.

A shared edge selector maps inline start and end to left and right
and block start and end to top and bottom. Validate the entire pair
before applying either value. One value repeats. A CSS-wide keyword
sets both sides together, including rollback to automatic insets.
A missing variable resets exactly the selected sides. An unknown
suffix cannot claim the whole inset shorthand during substitution.

Keep the original name for the quirks-mode allowlist. This prevents
accepting unitless lengths through a new alias. Logical offsets keep
the [relative](265-relative-blocks.md) and [absolute](266-absolute-insets.md)
placement rules and the existing restricted sticky top.

## Limits

The early mapping works only because the supported direction is fixed.
Adding RTL or vertical writing would require determining each axis
before selecting sides. Logical borders and new dimension values remain
outside this change. Computed storage, style policies, worker budgets
and the wire format are unchanged.

See [measurements](../progress.md#logical-sizes-and-insets) and
[verification](../verification/rendering.md#logical-sizes-and-insets).

[ADR 269](269-calculated-dimensions.md) adds flat calculations and optional percentage storage for width and height.
