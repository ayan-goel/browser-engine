# 211 · Directional gradient backgrounds

**2026-12-23 · Offline M6 · R05–R09, S03, X1**

## Decision

Extend the [solid color path](193-hsl.md) to a single linear gradient.
Keep the base color and image as separate choices. A shorthand sets
both together, including implicit resets. A color longhand retains the
image. Accept the existing bounded color functions and references in
the two endpoints. Resolve currentcolor against the final foreground
and freeze the colors before inheritance. Unknown functions and URL
values never enter the resource map.

Use a cardinal axis and two endpoints at 0 and 100 percent. Default to
downwards. Accept left, right, top or bottom after to, a multiple of
90 degrees or unitless zero. Reverse the stored pair for decreasing
coordinates. Stop positions may be explicit only at those endpoints.
Limit a raw argument list to 1,024 UTF-8 bytes. Expanded components
keep [the earlier bounds](154-variable-color.md#bounds-and-rollback).
No arbitrary angles, repeating fills, images by URL, radial gradients
or multilayer backgrounds.

## Storage

Use a [plain or extended model](../../crates/engine/src/css/visual.rs)
to keep all coefficients from [ADR 091](091-compact-edges.md) at full
precision. Place the unit, line and spacing tags beside the aligned
coefficients. A plain style keeps these inline. An extended style owns
a boxed copy with its additional effects. The extra lookup and copy
apply only to those styles. The enum has a branch on geometry access.
The temporary draft is allocated on demand. A solid reset can skip it
unless a previous declaration already supplied an image.
A document-wide side table would complicate ownership after cloning
styles and could couple a second document's geometry to old data.
Compare the ordinary debug representation in tree order to catch
changes across revisions.

The specified width and height now hold only a measure or auto, plus
the cascade choice. Reserve additive calculations and rollback to UA
defaults for the existing edge grammar. This leaves room for the
image choice without increasing the original ceiling. No public
computed field, worker limit or permission changes.

## Replay

Use one [gradient item](../../crates/engine/src/layout/display.rs)
per positive box or inline fragment between its solid fill and
borders. Paint table bands through the same background function.
The [painter](../../crates/engine/src/paint/frame/gradient.rs)
samples each pixel center in the original scaled rectangle. Cropping
to the clip or band first would restart the ramp during scroll. Weight
the two encoded sRGB endpoints by alpha before interpolation, round
straight RGBA8 and apply the ordinary source-over operation. This
avoids a black tint on transparent red. Poll cancellation at each
visible row and discard partial output. Horizontal ramps repeat the
arithmetic on every row to avoid a per-item scratch buffer.

The fixture uses its border rectangle as the gradient area. Each
wrapped inline fragment gets its own ramp. A transparent pixel still
belongs to its link. Repeat the [pixel and mask checks](../verification/rendering.md#gradient-backgrounds)
and rebuild the guest after changes. Reverting the model, parsing,
display item and replay together requires no persisted data migration.

[ADR 215](215-rounded-borders.md) adds a curved mask without moving the gradient origin.
