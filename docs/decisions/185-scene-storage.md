# 185 · Scene storage

**Offline · 2026-12-23 · M6 · R06, R08–R09, S03, V01–V04**

## Why one slot suffices

[Automatic positioning](182-position-flow.md) added two vector headers
to every scene. Neither vector allocated when empty, but each nested
grid row, queued inline scene or suspended flow could include those
headers by value. The [integrated comparison](../progress.md#position-and-float-integration)
also includes separate state for [float exclusions](183-float-flow.md).
That state can coexist with provisional positions and stays independent.

Use an internal [placement enum](../../crates/engine/src/layout.rs).
An empty slot needs no allocation. The first captured point selects a
vector of pending origins. [Child placement](../../crates/engine/src/styled/atomic/placement.rs)
translates these in the existing order and keeps the [buffer transfer](181-nested-cost.md)
rules. A child can pass that vector directly to an empty parent. Moving
a scene with final item ranges would invalidate their indices and is an
internal error.

[Scheduling](../../crates/engine/src/styled/position.rs) takes the
points before appending each positioned subtree. Pending work keeps
its document's handles only during this layout. A local vector tracks
nonempty viewport ranges while the work list drains. Install it once
at the root after the final item order is known. An absolute-only
result leaves the slot empty. Fixed descendants, clips, paint and
reverse hits use the original range ordering and binary search.
The display list, public methods and debug fields are unchanged.
[ADR 214](214-sticky-flow.md) later adds an optional final state for
sticky ranges sharing this slot.

## Cost and rollback

A boxed side structure would shrink empty scenes further but add an
allocation on first use, including in nested provisional scenes.
Keeping two vectors would preserve that space cost on every ordinary
wrapper. The enum spends a tag and dispatches on phase, with room
for the larger vector in either case. On the measured Linux host the
slot occupies 32 bytes instead of 48. This changes neither the number
of origins nor the size of a display item. See the [three-build
comparison](../../benchmarks/scene-storage.md) for cumulative requests,
guest costs and remaining overhead.

No persistent state, new callback, CSS change, cache, permission or
resource limit change. Keep existing abort and replay behavior.
To roll back, restore the two vectors and direct field access from
`475d31b`, revert the storage expectations and rebuild the release
guest. Repeat the [placement checks](../verification/rendering.md#scene-storage),
including both original paint observations. No gate changes.
