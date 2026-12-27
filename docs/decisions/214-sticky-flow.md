# 214 · Sticky block flow

**2026-12-23 · Offline fixtures · M6 · R05–R06, R08–R09, S03, X1**

## Scope

Extend [automatic positioning](182-position-flow.md) with sticky blocks
in horizontal LTR document flow. The scheme neither blockifies an inline
nor cancels a float. Apply the page constraint to ordinary non-root
blocks with block or flow-root ancestors, excluding floated, positioned
and sticky ancestors. Keep a nested sticky block in its parent's layer
without a second constraint. Separate scrollers, transformed contexts,
table headers, flex and grid items, replaced elements, out-of-flow
descendants of a sticky box, other axes and full stacking contexts are
outside this subset. Independent absolute and fixed jobs retain automatic
insets. Keep the original reader, guest contract and gates unchanged.

Use [the shared cascade](../../crates/engine/src/css/sticky.rs) for
non-inherited top and z-index. Resolve em and rem after font selection,
including explicit inheritance of the computed length. Auto and rollback
restore the initial choice. Top admits unitless zero and finite signed
px, em and rem. The layout API supplies no scrollport height for
percentages. Support auto at level zero and nonnegative integral number
tokens up to 2,147,483,647. Reject negative levels because they need a
painting phase behind normal flow. As elsewhere the tokenizer supplies
numeric values without their lexical spelling. Ignore unsupported
declarations. [ADR 265](265-relative-blocks.md) adds variable substitution on physical
insets. Stack levels retain the original grammar.
Use the [optional style extension](211-gradients.md) only when needed.

## Placement

Leave the cursor, line measurements, source links and anchor ownership
in normal flow. On closing the block, [detach its completed items](../../crates/engine/src/styled/sticky.rs)
before ancestor decoration can rotate them. Keep the existing run
indices. Closing the parent supplies the final content bottom, excluding
border and padding. Travel is the remaining gap below the header's
border box and any positive bottom margin, floored at zero. Do not
extend it to overflowing descendants. Track pending headers by open
block depth so that nested sections finish independently. Ancestor
checks cost at most one bounded parent walk per candidate. Temporary
item buffers cost space proportional to lifted content.

Merge these layers with [independent jobs](../../crates/engine/src/styled/position.rs)
by ascending level, then source rank. This preserves sibling order for
ties, including fixed boxes. Keep transparent surfaces to block clicks
on links behind the header. Explicit ordering costs a sort per sibling
group. Replaying the list twice would risk different ordering for hits,
focus and ink. Reformatting headers separately could change their width
and lose their normal space.

## Replay

At scroll zero apply any positive shift needed to reach top, capped by
travel, to bounds, clips and text runs. This makes the existing v4 hit
encoder and pixel bands agree without introducing viewport state on
the wire. Anchors retain flow positions. For subsequent scroll, retain
only nonempty ranges with travel left. A boxed pair of range vectors
shares the [placement slot](185-scene-storage.md) with the previous
empty, provisional and fixed-only cases. No extra fields on items.
Binary searches select fixed and sticky ranges in final paint order.

For a range beginning to stick at scroll A with remaining travel D,
subtract the lesser of scroll and A until scroll exceeds A + D, then
subtract scroll minus D. The same [projection](../../crates/engine/src/layout/display.rs)
moves ink, focus, clips and reverse hits. The reader's scroll-target
lookup still takes no viewport offset and returns unscrolled link
geometry for sticky content. No change to keyboard reveal policy.

Repeat the [checks](../verification/rendering.md#sticky-block-flow)
including unchanged paint pauses. To roll back, remove the cascade,
collector, stacking and projection together, restore the earlier sticky
rejection test and rebuild the guest. No storage migration, new input,
dependency or privilege.
