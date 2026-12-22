# 120 · Reuse drained span buffers between blocks

**Offline · 2026-12-22 · M6 · R06, R08–R09, S03, V01–V04**

[ADR 119](119-viewport-alloc.md) recorded 150,027 allocation requests
during a 100,000-node reflow. Each block with text started with fresh
word and line vectors. Both were empty by the time layout returned to
the parent. The scene already owned the text.

## Block boundary

Finish the current line before changing blocks. This commits or discards
the pending word, drains the line, resets width and clears whitespace
and image break state. Save only the pending opening edges and active
fragments. A decorated inline can straddle a block before or after its
first paint. Child content must see neither set of edges. Restore both
sets in stack order after finishing the child.

Keep each drained vector only up to eight spans of capacity. That covers
a short run with several nested edges while bounding idle storage to
sixteen span slots per traversal. A longer vector is released at the
boundary. It can still grow normally while breaking a line. This policy
can repeat allocations on complex blocks. It keeps the largest word or
line on an early block from setting the memory cost for the rest of the
document. The vectors expire with layout, including on unwind.

Retaining a whole formatter per depth would keep additional scratch
buffers alive and require resetting more state. Pooling across resizes
would need a new owner and lifetime for document borrows. Neither is
needed. Keep the independent image alternative formatters, the measured
advance order, line breaking and all limits unchanged.

## Checks and rollback

The [clean captures](../../benchmarks/README.md#block-layout-storage) compare
`d9835dd` with `931f4ff` on the retained workloads.
Require no increase in calls or requested bytes on any case and verify
the complete scenes and software frames against the earlier revision.
Keep [compatibility counts](../../tests/wpt/README.md#combined-observations)
separate. No timing, live heap, worker budget or target hardware claim.
The [Apple Silicon replay](../../benchmarks/apple.md#allocation-results)
checks the combined build and compares allocation requests against
both Linux captures. The comparison includes other CSS changes.
Rollback restores suspension of the entire line formatter at block
entry and replacement on exit. No data migration or API change.
