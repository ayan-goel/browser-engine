# Compatibility and performance

**Offline baseline (G4, V03).** Measure the Rust pipeline on pinned local
documents and generated trees of exactly 1,000, 10,000 and 100,000 nodes
including the root. Keep first-frame timing separate from resize layout.
Verify output before accepting samples. Retain the environment, raw timings,
warm-up policy, medians, dispersion and process peak memory. This single-build
[baseline](../../benchmarks/README.md) is partial M6 evidence.

For the [paired cascade study](../../benchmarks/cascade.md), time
width-aware style computation on a parsed tree, including sheet lookup
and parsing. Compare computed maps in DOM order, media flags, resource
callbacks, scenes and complete frames before sampling. Count requests
separately from timings.

The [retained viewport study](../../benchmarks/README.md#retained-viewport)
separates repaint after scrolling from the reflow and repaint on resize.
Timing begins with an available scene, after any input handling.
The separate [allocation example](../decisions/119-viewport-alloc.md)
counts Rust requests at the same stage boundaries on native Linux.
It provides no timing or peak memory evidence.
For [block storage](../decisions/120-layout-storage.md), compare the six
workloads with the same probe on both builds and check geometry and pixels
independently across revisions.
The [paired paint study](../../benchmarks/paint-work.md) holds both
layouts fixed to isolate CPU replay. It counts display items, derives
box intersections and preserves both sets of alternating samples.
The [viewport comparison](../../benchmarks/paint-index.md) repeats that
study and checks allocation requests and unordered band replay separately.

The [paired line study](../../benchmarks/line-speed.md) measures normal flow
at two widths, including joined words, mixed Unicode, fallback and scalar
limits. Compare complete scenes and frames before timing. Keep allocation
counts and operation counts separate from timings. For the
[positioning comparison](../../benchmarks/metrics-speed.md) use the
layout callback on both builds, including both allocation probes.

For [short lines](../../benchmarks/short-layout.md), compare complete
reflows separately from replay of the recorded callback arguments.
Check every replayed advance against ordinary measurement before timing.
Compare allocation counts and guest output in separate processes.

The [styled setup comparison](../../benchmarks/flow-cost.md) records
time before final placement on separate instrumented copies. Keep both
ordinary layout and allocation probes free of the diagnostic clock.

For [nested placement](../decisions/181-nested-cost.md), vary depth,
row count, offsets and preceding text. Compare complete scenes, painted
frames and callback counts before measuring layout. Report exhausted
guest requests separately from full reply comparisons.

For [scene storage](../../benchmarks/scene-storage.md), compare the
same control streams and allocation counts across all three revisions.
Use only positioning-capable builds for mixed layers and masked guest
requests. Require complete replies in every guest comparison.

The [target replay](../../benchmarks/apple.md) records Darwin process
peaks separately from synchronous Rust allocation requests.

The [paired Apple Silicon study](../../benchmarks/style-memory.md) covers
native child peak RSS for the calculated-edge change. Paired steady-state
timing, end-to-end latency, actual allocation counts and signed worker
pressure for this change remain open. The [follow-up Linux comparison](../../benchmarks/compact-edges.md)
isolates computed storage and layout on synthetic literal, sparse and dense
trees with fixed visibility. It does not measure worker headroom.

**Combined local cases.** In the [original corpus](../../tests/compat/README.md),
count 12 combined fragments only after both viewport widths, full link
geometry and hit edges agree. Require a further 12 [folder links](../../tests/compat/directory.md)
to match the independently derived colors, breaks and final hit bounds.
Include 48 selector lists, 48 font shorthands and 48 logical edge cases.
Include the 48 [media width cases](../../tests/compat/media_width.md) once each.
Count 48 [variable box pairs](../../tests/compat/variable_edges.md) only after both computed style and full layout agree.
The 700 local observations remain independent of the upstream selection.
Keep both denominators. The combined reading list is a guest check only.

**Local HSL evidence (R05, R08–R09, V01–V02, X1).** Count the
[48 authored HSL cases](../../tests/compat/hsl.md) once each after
checking foreground, currentcolor and the following width. Verify paint,
transparent links, guest masks and depth refusal separately.

**Local selector evidence (R05, V01–V02, X1).** Keep the
[48 authored attribute cases](../../tests/compat/attributes.md)
separate from WPT. Distinguish a valid miss from list rejection with
a second subject. Require exact geometry and paint after state edits
and compare native and guest discovery and frames under every style mask.

For the [48 structural selectors](../../tests/compat/structural.md),
require every subject and a separate list control to agree before
counting one row. Keep edit, guest, depth and allocation checks separate.

For the [functional selector matrix](../../tests/compat/selector_lists.md),
keep a separate count of 48 unique rows. Require four link widths,
the independent control and all following heights. Report specificity,
edited link boundaries and exact masked guest replies separately.

**Logical edges (V01–V02, X1).** Count the [48 unique inputs](../../tests/compat/logical_edges.md)
only after all eight computed sides and a trailing width agree. Keep
the limits, cancellation, resize and guest controls outside that count.
Check complete guest replies and independent pixel and hit expectations
at both widths under every style mask.

**Authored sizing cases (V01–V02, X1).** Keep the [24 local border
rectangles](../../tests/compat/box_sizing.md) separate from WPT.
Count each unique fragment once. Check resize, cancellation, guest
policy masks and allocation requests independently.

**Offline CSS evidence (V01–V02, X1).** Compare the [pinned WPT subset](../../tests/wpt/README.md)
against computed RGBA8, margin and padding edges and invalid declaration
fallback in Rust. For [colors](../decisions/125-modern-rgb.md), check
declaration counts and both inherited red and a prior explicit color.
For [calculated colors](../decisions/146-rgb-calc.md), require exact
RGBA8 after math. Require the original root definitions for both
[variable rows](../decisions/154-variable-color.md) and repeat with
changed root numbers in a separate control to exclude inherited red.
Check box declaration acceptance separately before the
cascade. Preserve units and compare all sides before layout for literal,
validity and shorthand references. For explicit resolved pixel references,
compare all sides using normal flow with the pinned containing width and
font size. For [line height](../decisions/108-line-height.md), check declaration
acceptance and resolved pixels separately. Preserve the computed file's
[container context](../decisions/115-line-sign.md) and compare the number,
percentage and length results exactly. Require the [computed keyword](../decisions/180-line-normal.md)
on line 24 and verify it also replaces a factor and a length with the
same used pixels. For [display](../decisions/116-display-vectors.md),
check declaration counts and computed keywords against two prior values.
Count each [position](../decisions/182-position-flow.md) and
[float](../decisions/183-float-flow.md) group once after all 17
computed assertions and both clears on the same target. Check geometry,
links, images, cancellation, mask policy, CPU paint, scroll, reverse
hits and guest replies independently.
For [white-space](../decisions/122-white-space-vectors.md), compare parser
acceptance and the [computed mode](../decisions/163-space-finish.md) independently.
Check all seven prior modes plus a preformatted control with all three
[trim flags](../decisions/156-space-trim.md). Count each top-level
shorthand call once. Compare each supported trimming spelling with
literal source cuts in separate scene and RGBA checks.
Count every selected vector once, including known gaps. Unexpected
results in either direction fail the run.
Report the [24 local text alignment cases](../../tests/compat/text_align.md)
separately. Require all runs in each fragment and compare mask policy,
cancellation, recovery and link surfaces outside that count.
For [72 local box limits](../../tests/compat/box_limits.md) compare each
complete scene with a control that states the used geometry. Keep the
generated flex rows, measured containers, viewport edges, masks and
depth checks outside that count.
For [34 generated content cases](../../tests/compat/generated_content.md),
require equality with a document that writes each box out as an element.
For the [53 box effect pairs](../../tests/compat/box_effects.md) require
equality with plain boxes and literal colors. Keep both groups apart from
the pinned observations.

For [24 local overflow-wrap cases](../../tests/compat/overflow_wrap.md)
compare the ordered lines and height. Keep additional table, mask,
depth, work and whole-run checks outside that count.
For [48 local text spacing cases](../../tests/compat/text_spacing.md)
compare pixels, hits and height with explicit geometry. Keep prefix,
form, limit and guest checks outside that count.
Separately compare [flow aliases](../decisions/118-display-flow.md)
with the canonical block and inline scenes and CPU frames on a local fixture.
For [list items](../decisions/145-list-flow.md), check outside marker
geometry, numbering, links and pixels separately from the 22 paired
valid and computed observations. Require guest and native agreement.
For [implicit grids](../decisions/177-grid-flow.md), check all eight
spellings against independently stacked scenes and pixels. Verify
row stretching, intrinsic overflow, images and hit boundaries separately
from the 16 display calls. Compare both wires, scrolled hits, all four
style masks and depth refusals in the guest and native renderer.
For [block tables](../decisions/172-table-flow.md), compare repaired
and explicit grids as scenes and pixels. Check shared column edges,
wrapping, visual grouping, source link ownership, hits and image
arrival. Require matching native and guest scans and frames under
each style mask and compare deep nesting with a single grid.
For [additional table roles](../decisions/178-table-roles.md), check
group constraints and layer pixels, caption reflow, ignored descendants,
first row alignment, inline repair and run-in destination geometry.
Require the same link edges through guest translation.
For [run-ins](../decisions/166-run-in.md), compare all spellings to
paragraphs with explicit inline or inline list-item prefixes. Check the
marker width, spacing and link. Require identical display lists, link
regions, anchors and RGBA. Verify anonymous groups and nested fixup
separately. Compare native and guest outputs for each policy mask.
For [single-line flex](../decisions/176-flex-flow.md), check the 16
display observations separately from measured shrink, stretch, anonymous
items, source order, baseline alignment and link hits. Require guest and
native agreement for image discovery and every style mask. Exercise
both accepted depth boundaries and the next rejected level.
For [horizontal ruby](../decisions/174-ruby-flow.md), compare the 18
display observations separately from authored geometry. Check independent
stacked-line pixels, both link hits, wrap thresholds, ordinary fallback,
v2 and v4 agreement and all four v4 style masks.
For [inline flow items](../decisions/164-inline-list.md), require all
eight spellings to agree in geometry and pixels. Check marker-only links,
suffix hits, line fitting and mixed numbering. Compare native and guest
frames under all four masks and check wrapping on v2 and v4.
For [atomic flow roots](../decisions/171-atomic-flow.md), compare all
17 spellings to explicit destination boxes. Check the margin box,
baseline, child wrapping, indentation, source order, image arrival and
linked overflow separately. Require native and guest agreement.
For [block flow roots](../decisions/155-flow-root.md), check inner
margins, sibling gaps, empty boxes, link edges and image arrival.
Compare native and guest scans and frames under all four style masks.
For [contents](../decisions/137-display-contents.md), compare the resulting
scene and frame to an independent fixture without the wrapper decorations.
Check discovery and linked image regions under each inline policy mask.
No script execution, CSSOM serialization, public access or M6 qualification.
