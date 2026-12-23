# 186 · Nested float replay

**Offline fixtures · 2026-12-23 · M6 · R04–R09, S03, V01–V02**

A [float](183-float-flow.md) can move after its children have been
measured. The [positioned work list](182-position-flow.md) must receive
the final static point exactly once. Comparing two builds alone can
miss the same stale point in both.

Use a [retained document](../../crates/engine/tests/flow_replay.rs)
with an eight-pixel advance inside a padded right float. Halving the
layout width forces that float below its neighbor. The nested layer
takes a quarter of the viewport width. Its right-floating image takes
half the layer and an absolute link takes the first quarter. Check
the inert gap, the image slot after a prior decode, and the lower
link behind the image after scrolling. Switching the layer to fixed
also attaches its absolute descendant to the viewport and removes
its overflow from scrollable height.

Use a separate [v4 fixture](../../crates/isolator/tests/position/flow_replay.rs)
with no text metrics. A linked sheet supplies geometry. The style
element controls viewport attachment and the attribute selects the
outer float side. Compare the three PNG stripes and destinations in
document coordinates under all four masks. A window starting inside
the image must continue the same painting. A separate tall float
checks the height ceiling after translation without a tall allocation.

These checks cost extra native layouts and interpreted requests.
They use existing fixture resources and add no standards observations.
Keep [reproduction](../verification/rendering.md#nested-float-replay)
separate from general float conformance and signed worker evidence.
No layout, wire, permission or limit changes.
