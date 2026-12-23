# 157 · Compute the physical viewport once per CPU frame

**Offline · 2026-12-22 · M6 · R08–R09, S03, V01–V04**

After [ADR 138](138-paint-work.md), the [new profile](../../benchmarks/paint-index.md)
still attributes most executable samples on a long scroll to per-item
drawing. The release binary converted the same physical window to a
rectangle inside every draw, even when the item supplied no clip.

## Decision

Build the rectangle in [Frame](../../crates/engine/src/paint/frame.rs)
after accepting the view and allocating the white surface. Its left
edge is zero and its top is the physical document row of this band.
Keep CSS scroll and scale in the existing projection. A valid view
has positive width and height, so an item without an explicit clip
can take the frame rectangle directly.

Keep the [dispatch](../../crates/engine/src/paint.rs) inside the ordered
loop. This removes the per-item draw call in the measured release build
and delays focus comparisons until text or a visible image needs them.
Every item still gets a cancellation check. Validate an explicit clip,
then intersect it with the window. Only an empty intersection suppresses
box validation. Preserve missing-run errors for distant text, overhanging
ink, image lookup after clipping and the final cancellation check.

## Cost and alternatives

One extra rectangle (four doubles) lives with the active frame. Even an
empty scene now builds one. The loop can generate separate code for
distinct cancellation callbacks. No heap index, retained scene pointer,
new allocation or change to mask eviction. A new frame always derives
its own window, including after cancellation or edits in place.

A row index keyed by a scene address cannot detect edits to public
vectors. A borrowed index would need a new lifetime across paints and
a way to preserve failure and cancellation order for excluded items.
Rebuilding on every paint adds a traversal and storage. Keep linear
visits and the [existing contract](021-cpu-paint.md). Rollback restores
per-item viewport construction and draw dispatch. No data conversion,
budget, guest calibration or gate change.

## Verification

Repeat the [paired replay and stress cases](../../benchmarks/paint-index.md#reproduction)
and [CPU checks](../verification/rendering.md#m3-cpu-compositing).
Require identical scenes, RGBA, checkpoints and allocation requests
on the fixed native workloads. Check [unfinished paint](071-paint-checkpoint.md)
separately after rebuilding the combined guest. A change in interpreter
fuel at a fixed pause requires review on both hosts.
