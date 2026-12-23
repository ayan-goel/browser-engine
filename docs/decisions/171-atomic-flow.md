# 171 · Atomic flow roots

**Offline fixtures · 2026-12-22 · M6 · X1, R04–R09, S03, V01–V04**

## Box roles

[CSS Display 3](https://www.w3.org/TR/css-display-3/#the-display-properties)
defines `inline-block` as the legacy spelling of `inline flow-root`.
Keep that spelling standalone. Accept either keyword order and the
corresponding run-in pair. Both pairs can also include one `list-item`
in any position. Keep four distinct computed roles. An ordinary inline
would slice the edges on wrap. A block would end the surrounding line.
Keep the complete declaration and inheritance checks from
[ADR 116](116-display-vectors.md).

Apply [§2.7](https://www.w3.org/TR/css-display-3/#transformations)
after inheritance. At the document root, blockification drops flow-root
on inline blocks and run-in flow roots and retains the marker flag.
A [flow run-in](166-run-in.md) inlinifies block children, including
through ordinary inline and boxless ancestors. Preserve their block
container by giving them inline flow-root. This replaces the earlier
block fallback. An independent context stops this transformation.
Run-in flow roots travel as a unit to their [§5](https://www.w3.org/TR/css-display-3/#run-in-layout)
destination. Plan their children as a separate sequence. The same
source pass assigns numbers, links and first ID owners before moving
any box. Ignore hidden subtrees. Share the plan across width and
placement passes. Keep a separate context stack off the call stack.

A definite atomic width can provide the [query basis](115-line-sign.md).
The receiving paragraph is unknown during style computation. A percentage
against that paragraph therefore preserves the earlier line-height choice.
A definite width inside the prefix starts a new known percentage chain.

## Width and line fitting

Follow [CSS 2.2 §10.3.9](https://www.w3.org/TR/CSS22/visudet.html#inlineblock-width)
for horizontal auto margins and shrink-to-fit sizing. For an auto width,
subtract horizontal margins and insets from the receiving block's full
width. Clamp that amount between the widest unbreakable group and the
preferred width. Remaining space on a partially occupied line determines
whether the whole box moves, never whether its contents shrink further.

When an auto atomic width occurs, make one additional iterative
[traversal](../../crates/engine/src/styled/traversal.rs). The existing
line builder supplies [break groups](../../crates/engine/src/styled/lines/intrinsic.rs)
for both intrinsic bounds. Take the maximum over forced lines and
block children. Include definite widths and horizontal decorations.
Measure preserved tabs from the local content origin. During intrinsic
measurement, use a zero percentage basis inside the undetermined box.
Use the final containing dimensions on placement. The fixture estimate
sums separate advances across soft breaks. It can differ from shaping
an entire unbroken line, especially with custom kerning. It does not
solve general cyclic percentage sizing. Actual line fitting retains
the ordinary joined measurements and font limits.

Keep [widths and picture results](../../crates/engine/src/styled/atomic/intrinsic.rs)
by document node only for the current operation. An image lookup can
change between layouts and must happen once per visible image in each.
Recursive subtree measurement would repeat nested work. Pointer identity
cannot distinguish edits or allocation reuse. The extra traversal and
maps cost time and memory on documents with auto atomic boxes.

## Mixed layout

Use the same [iterative walk](../../crates/engine/src/styled/traversal.rs)
for ordinary placement, intrinsic atomic widths and the two [table
probes](172-table-flow.md). Build nested grids first. During atomic
measurement a grid contributes its already computed minimum and
preferred sizes. When the page has atomic boxes, give each cell an
intrinsic pass before probing it. In each table probe, substitute one
measured span for an atomic subtree and pair it with an empty scratch
scene. Final placement still consumes the real subtree. Reuse image
lookup results through all probes and discard them after this layout.
This costs another pass on mixed pages, including cells without atomic
content, and avoids recursively measuring all descendants at each depth.

Keep suspended cells and inline contexts separate on the [visit
stack](../../crates/engine/src/styled/traversal/contexts.rs).
When [ruby](174-ruby-flow.md) and an atomic baseline share a line,
reserve the larger of their top clearances once. Add the atomic
descent below the line. This avoids pushing annotations down by the
height of an unrelated inline. Retain the supported table roles inside
a plain run-in because there is no inline table formatter yet. A block
ruby in that context becomes inline ruby.

## Placement

Suspend the complete parent line state while formatting a fresh content
box. Keep child margins and preserved indentation local. Resolve auto
height after the last child margin. Fixed sizes allow visible overflow.
For marked containers, use the [inline marker](164-inline-list.md) as
the first child. This is a fixture convention for atomic inline-level
items. [CSS Lists §3.5](https://www.w3.org/TR/css-lists-3/#list-style-position-property)
describes inline boxes and leaves placement details open for other
boxes. Direct replaced images retain the measured label before the
image, in one outer group. The existing block marker on a receiving
list item precedes the inserted prefix and follows its baseline.

Use [CSS 2.2 §10.8.1](https://www.w3.org/TR/CSS22/visudet.html#leading)
for the last in-flow line baseline and bottom margin fallback. Grow
the outer line independently above and below its strut. The strut uses
the pinned serif or mono horizontal header metrics with half leading,
as in [text paint](../../crates/engine/src/paint/text.rs). Preserve
ordinary mixed-run centering. No arbitrary font metrics, vertical-align
property, CSS text-indent property, overflow clipping, floats, bidi or
general intrinsic sizing claim.

Only the final emitted span consumes the [queued scene](../../crates/engine/src/styled/atomic/placement.rs).
This avoids copying descendants into speculative wraps. Translate
rectangles, clips, text positions, targets and overflow together and
rebase text indices. Global link and image indices remain valid.
Paint principal decoration behind the children and keep transparent
linked gaps hittable. Storage grows with document nodes and emitted
geometry. Deeply nested scenes can move each descendant at every
enclosing depth. Existing HTML, geometry, interpreter, paint and reply
limits apply throughout.

## Verification and rollback

Compare [native and guest controls](../verification/rendering.md#offline-display-vectors)
separately from the [17 paired spellings](../../tests/wpt/README.md#display-selection).
Recheck original workloads and [both fixed pauses](071-paint-checkpoint.md)
after integration. No dependency, permission, public loading, UI, script
or distribution change. Revert the display roles, traversal, line
placement and expectations together to restore the previous fallback
and 34 known failures. Rebuild the guest before repeating verification.

## Later extension

[ADR 178](178-table-roles.md) supersedes the earlier table exclusions
for columns, captions, inline wrappers and run-in placement. The
original scope and measurements above describe the earlier revision.
