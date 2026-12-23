# 212 · Block overflow

**2026-12-23 · Offline M6 · R05–R06, R08–R09, S03, X1**

## Decision

Apply one [overflow keyword](../../crates/engine/src/css/overflow.rs)
to both axes. Preserve the existing visible behavior unless the cascade
selects hidden, clip, auto or scroll. Inherit only on request. Keep
the choice in the optional [visual data](211-gradients.md) so ordinary
computed boxes remain inline. A visible reset can reuse an existing
draft and never needs to create one. An element can have both a
gradient and overflow. Reject unsupported syntax as a unit.

Use [explicit fixture offsets](../../crates/engine/src/styled/input.rs)
in a caller-owned map keyed by document-scoped handles. Each layout
starts at zero. Ignore foreign keys. For hidden, auto and scroll,
positive x moves content left and positive y moves it up. Both axes
use CSS pixels. Clip and visible ignore requests entirely. No offset
survives into another layout unless supplied again. Rebuilding the
scene costs more than updating retained layers but avoids giving the
scene a DOM lifetime or changing the wire contract. The ordinary and
guest entry points keep zero offsets.

## Placement

During the final traversal, save the outer height and the index of
the first child item. Separate descendant anchor coordinates only for
a requested vertical shift. Track ordinary block right edges even when
a transparent block emits nothing. A nested clip contributes its own
box to its parent. Unplaced atomic and grid descendants use separate
coordinates, so use their visible items after placement.

At [block close](../../crates/engine/src/styled/traversal/overflow.rs)
measure the excess beyond the content end on each axis, retaining
trailing padding at maximum scroll. Use the normal flow end for auto
height, even when ink reaches farther. Include the child scene height,
and for horizontal shifts include visible item right edges. Keep a
zero lower bound even for negative margins. Clamp each finite request
independently, replacing nonfinite input with zero.

Move descendants, including text runs and earlier clips, by the used
offset. Intersect the shifted clip with the parent's padding box.
Restore outer height using only the prior extent and the owner's bottom.
Paint the owner's background, gradient, link surface and borders at the
original position below its children. A transparent owner still blocks
earlier links. The same half-open clips now govern focus compaction,
reverse hits, paint and guest regions. This costs a walk over each
clipping subtree per enclosing clip, bounded by document nesting.
The overflow stack allocates only on the first clipping block.
Recomputing clips in paint would duplicate hit and region policy.

## Limits and rollback

Only ordinary static block and flow-root boxes in horizontal LTR
flow participate. This fixture treats all clipping blocks, including
clip, as independent for margins and float containment. No viewport
propagation from html or body, separate axis properties, paired values,
variable substitution for overflow, scrollbar layout, snapping, user
input, scroll anchoring, DOM exposure or script access. No independent
ports for inline, atomic, floated, list, positioned, replaced, table,
flex or grid roles or direct track items. Deferred positioned layers
retain [their existing behavior](182-position-flow.md) outside ordinary
clips. Do not infer general scrollable bounds for transformed or
positioned descendants, glyph overhang or invisible atomic intrinsics.
Anchor coordinates can be outside the clip. Automatic reveal is deferred.

Revert the cascade field, layout and scoped tests together and rebuild
the guest. Repeat [the controls](../verification/rendering.md#block-overflow),
including the original paint studies. No persistent state, budget,
permission, dependency or gate change.
