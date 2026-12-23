# 188 · Box sizing

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, S03, V01–V04**

## Decision

For a full-width form with padding and borders, let an author choose
whether the stated width includes those edges. Accept just one keyword
for [box-sizing](../../crates/engine/src/css/box_sizing.rs). Retain
content-box as the initial value for every element. A universal rule
can select border-box and explicit inheritance can copy the mode.
Do not introduce UA control styles or change ordinary inline flow.

Keep the mode and lengths separate through the [cascade](009-styles.md).
Packing the two single-unit axis tags together frees a byte in the
[existing representation](091-compact-edges.md). Use an ordinary enum
there and keep both f64 payloads unchanged. This costs a mask and a
small lookup on axis access. Separate per-element storage would widen
the style map or require a second lookup. Group the temporary choice
with the other small fields in the declaration pass to avoid padding
the dimensions aggregate. Check zero coefficients in all nine unit
pairs under both modes. Storage measurements apply to the tested compiler.

## Used sizes

Convert only declared dimensions to content sizes. Resolve CSS lengths
or image attribute fallbacks first. For border-box, subtract each side's
used padding plus effective border width and clamp the remaining size
to zero. Margins and all auto axes remain independent. Intrinsic image
sizes describe pixels inside the edges. Derive an absent image axis
from the converted content dimension. Preserve those dimensions through
fallback, reflow, paint and link placement.

Keeping separate subtraction rules per formatter risks shrinking twice
when an item already has a content allocation. Use the same conversion
for definite widths in [atomic probes](171-atomic-flow.md), proportional
[flex shrink](176-flex-flow.md), [grid](177-grid-flow.md) contributions,
[synthetic tables](178-table-roles.md) and [positioned](182-position-flow.md)
containing blocks. Existing intrinsic probes use a zero basis for cyclic
padding. Resolve percentages again on placement. A table or cell height
remains a minimum. Preserve the table's outside width basis across captions.
Column and row tracks still have no independent padding boxes.

Reducing computed lengths at parse time would freeze percentage edges on
resize. Instead resolve the [container query basis](115-line-sign.md) only
when both the width and any required horizontal padding are known. An
unknown basis preserves the earlier line-height declaration. Widths used
by normal layout depend on the current container on each pass. This adds
bounded arithmetic and can repeat edge resolution, with no new pass,
cache, allocation or callback.

[ADR 210](210-form-paint.md) later adds fixture control edges and
colors. It leaves the initial sizing mode and axis conversion intact.
[ADR 230](230-box-limits.md) converts minimum and maximum sizes the same
way and moves image attributes into the cascade as hints.

## Scope and rollback

Retain existing intrinsic estimates, indefinite height handling, grid
stretch and flex image limitations. No additional sizing properties, table layout
mode, CSSOM, native widget, script or network behavior. Keep the
[authored selection](../../tests/compat/box_sizing.md) independent of
pinned inputs and rerun the [offline controls](../verification/rendering.md#box-sizing).
Revert cascade, tag storage, conversion and expectations together and
rebuild the guest to restore the earlier content-only behavior. No stored
data, permission, budget or gate changes.
