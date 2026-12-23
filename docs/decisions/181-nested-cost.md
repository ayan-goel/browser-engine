# 181 · Nested scene placement

**Offline · 2026-12-23 · M6 · R06, R08–R09, S03, V01–V04**

## What moves

A [grid row](177-grid-flow.md), an [inline table](178-table-roles.md)
or a [flow root](171-atomic-flow.md) can contain an entire page of
runs and linked boxes. At `0428ff9` every append extended both vectors
from mapped iterators and inserted each anchor into a different tree.
An inline block can do this twice, once for its edges and once for the
line. With 512 rows and 128 inline blocks, the [probe](../../benchmarks/nested-cost.md)
requested more than 51 million bytes for one native layout. The guest
exhausted fuel before sending a frame.

Transfer owned vectors at [final placement](../../crates/engine/src/styled/atomic/placement.rs).
An empty parent takes the child's storage. If a longer child will not
fit after an existing prefix, extend the child with that prefix and
rotate the prefix to the front. Otherwise append directly. The larger
allocation can retain spare capacity for later siblings, at the cost of
moving elements when a prefix exists. Runs and items choose independently
because decorations have no corresponding run. Record the old run count
before either transfer. Rebase only text paint references. Link and
picture indices already belong to the outer layout.

A shared origin and no earlier runs need no vector walk. For real
offsets, translate runs, bounds and clips in place. Keep each floating
point addition in placement order. Summing offsets and translating
once at the root could round differently near a line or hit boundary.
Update overflow height even when both vectors are empty. A zero offset
has no geometric effect. As with scene equality, this treats positive
and negative zero as equal.

Keep the larger anchor tree. When that is the child, translate its
values before inserting any parent coordinates. An ID's final position
in the child must win over an inline reservation in the parent in either
merge direction. The source walk still chooses one owner before any
caption or run-in can move. Never use visual order to choose an owner.

## Flex rows

The first transfer experiment still copied all items into a temporary
vector for each [flex line](176-flex-flow.md) in the mixed case. A
single item has one contiguous range. Append its final decoration and
any image, then rotate just that range into paint order. Preserve earlier
siblings and the first baseline. For multiple items retain the existing
[interleaving pass](../../crates/engine/src/styled/flex/place.rs).
Repeated rotations there could move the same later siblings for each
item. The single-item path saves temporary storage, though a visible
layer can still move all its descendants.

## Limits and rollback

For a chain of transparent wrappers at the same origin, passing on the
buffers and anchor tree takes constant work per wrapper. Output storage
remains proportional to the live scene, with normal vector growth.
Real offsets, prefixes, extra decoration and multi-item flex lines
can still require work proportional to output times depth. Inserting
smaller sets of anchors still costs tree lookups. The same document,
geometry, font, paint, reply, memory, deadline and fuel ceilings apply.
The layout retains no state across calls. No changes to callbacks,
interruption, CSS, masks, permissions, public access or distribution.

Repeat [placement and replay](../verification/rendering.md#nested-scene-placement)
and [both paint observations](071-paint-checkpoint.md) after integration.
To roll back, restore mapped extension, parent anchor insertion and
the original flex interleaving for all lines. Restore the corresponding
storage expectation and rebuild the guest. No migration.
