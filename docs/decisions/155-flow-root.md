# 155 · Block flow roots

**Offline fixtures · 2026-12-22 · M6 · X1, R04–R09, S03, V01–V04**

## Computed display

[CSS Display 3 §2.2](https://www.w3.org/TR/css-display-3/#inner-model)
requires an independent block formatting context for `flow-root`.
[Section 2.3](https://www.w3.org/TR/css-display-3/#list-items) allows
an optional marker. Extend [normal flow](118-display-flow.md) and
[block list items](145-list-flow.md) with two computed values.
One inner keyword, an optional block outer keyword and an optional
list-item keyword can occur in any order. Parse the complete identifier
sequence, including escapes. Reject competing keywords and all unsupported
outer roles, including inline. Treating inline flow roots as blocks would
give inline-block sizing and line participation the wrong behavior.

A plain block alias would lose the formatting boundary on inheritance.
Separate variants keep the existing exhaustive mapping and restrict
representable combinations. Both supply the same width basis for
[container calculations](115-line-sign.md) as blocks. The document
element is already block-level with this value and always independent
[under §2.8](https://www.w3.org/TR/css-display-3/#root). The
[exceptional adjustments](137-display-contents.md) apply to contents
alone. Keep normal image replacement and discovery, forced breaks,
and hidden and metadata suppression. No new image sources.

## Margins and hits

[CSS 2.2 §8.3.1](https://www.w3.org/TR/CSS22/box.html#collapsing-margins)
distinguishes participation in the outer context from establishing
a context for children. The [block traversal](../../crates/engine/src/styled.rs)
already suspends lines, starts a fresh child cursor and finishes the
last child margin inside the box. Keep that behavior for flow roots.
Their own margins can still join adjacent siblings. An empty flow root
separates two gaps, even with explicit zero height or a suppressed marker.
The document root and replaced images also separate them.

Previously every empty block separated the gaps. For an ordinary leaf
with auto or zero height and no vertical padding, border, line, marker
or child block, keep the outer cursor in place and extend its pending
margin through the leaf. Record the leaf's anchor before adding the
bottom margin. Preserve positive and negative extrema until the next
separating edge. Adding the margins eagerly loses one of the extrema
as soon as a third margin joins. A line or block ends eligibility even
when its used height is zero. Collapsed whitespace alone does not.

Store the extrema and eligibility in the [current block](../../crates/engine/src/styled/boxes.rs).
To keep the traversal stack compact, omit the unfinished rectangle's
unused height and resolve the bottom margin at close against the saved
parent width. This reads the style again. It avoids a separate margin
stack or a second tree traversal. Ordinary blocks still contain their
child margins in this engine. General parent-child collapse, including
collapse through nested empty blocks, requires a separate review of
ancestor positioning and the retained fixture geometry. No floats,
clearance, positioning or new inline formatting contexts.
[ADR 254](254-joined-margins.md) later adds it.

A linked flow root owns the whole principal border box, including gaps
around children. Emit a transparent hit region when no background or
border would otherwise be present. Keep it behind descendants in the
existing display list and retain the [outside marker](145-list-flow.md)
and its unlinked gap. The extra item and any marker consume existing
paint and hit budgets. No change to clipping, the painter or IPC limits.

## Later extension

[ADR 171](171-atomic-flow.md) supersedes the exclusion of atomic
inline and run-in flow roots and the fallback for block children
of a flow run-in. The earlier scope above records the original slice.

## Verification and rollback

Keep [ADR 116](116-display-vectors.md) controls for every literal,
including both prior styles. Check all [11 pairs](../../tests/wpt/README.md#display-selection)
separately from [geometry, images, links and guest policy](../verification/rendering.md#offline-display-vectors).
Recheck the fixed [paint checkpoint](071-paint-checkpoint.md) after
integration. No CSSOM or general BFC conformance claim. No new dependencies,
permissions, UI, persistent data or gate changes.

Rollback restores the earlier display variants and block cursor together,
returns 22 calls to known failures and rebuilds the guest. Repeat scene,
allocation and checkpoint checks on the resulting build.

## Horizontal floats

[ADR 183](183-float-flow.md) supersedes the float exclusion in the original scope for the bounded horizontal fixture subset.
