# 203 · Width-aware fixture packets

**2026-12-23 · M6 · R05–R09, S03, X1, V01–V04**

The same static document can put different images and links in view
at two widths. A scan that ignores width may omit an image needed by
the next raster or report a hidden one. Use the existing validated
request width in CSS pixels. This admits no new packet fields, callbacks,
service calls or application entry points.

## Decision

Use width during [v1 text layout](../../crates/protocol/src/render.rs),
[v3 and v4 discovery](../../crates/protocol/src/render/discover.rs)
and [v2 and v4 raster](../../crates/protocol/src/render/raster.rs).
Both scans receive the width of their own packet. V1 still uses fixed
advances and resolves no linked sheets. Keep the element and attribute
restrictions for every v4 pass. The linked sheet quota remains 64 KiB
including repeated references. Nothing about style computation makes a
reference valid for loading.

A band is a vertical slice of the document. Its height and starting
row must not change the width match. Recompute the cascade in each
fresh operation. A cache shared between operations could retain
stale style policy or state from another document and would need its
own lifecycle and memory accounting. The current design repeats parsing
and predicate evaluation on each pass within existing guest limits.

## Resize and resource ownership

A [session surface](../../crates/session/src/surface.rs) reuses a
closed set of resources on resize. A new width can hide an existing
image and show another. If the second image is absent, keep normal
missing-image behavior. Never substitute the previous image, initiate
a load during paint or change policy. Only a separate discovery pass
can report that name. Automatic resource acquisition on resize
remains outside this change.

The [checks](../verification/renderer.md#responsive-packets) compare
native and interpreted output on both sides of an inclusive breakpoint,
then check the expected names, colors and destinations independently.
This covers the fixture protocol only. Roll back width forwarding in
all three engine calls together and rebuild the guest. No persisted
data or protocol migration is involved.
