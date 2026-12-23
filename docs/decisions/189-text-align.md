# 189 · Horizontal text alignment

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

## Cascade

Keep start, left, center, right and end as distinct computed values.
The [parser](../../crates/engine/src/css/line_keywords.rs) consumes one
case-insensitive identifier, including escapes. Initial selects start.
Inherit and unset copy the parent. With no layers or UA alignment,
revert and revert-layer also expose inheritance. Revisit rollback
if either condition changes. A compound or unsupported value drops
only that declaration. No substitution outside the existing color subset.

The [line-height tag](180-line-normal.md) needs only two bits.
Store alignment in the same byte and preserve the full coefficient.
Separate bytes would exceed the computed style ceiling on the fixture
host. A physical-only flag would lose the difference between start and
left on inheritance. The tradeoff is decoding two small tags on access.
The float and length encodings stay independent.

## Final placement

An inline can pass its own alignment to descendants, but only the
block formatting its line sets the offset. Save and restore the same
block style for alignment and tab stops. A floated box formats its own
lines. The outer line uses the [remaining interval](183-float-flow.md)
across its final height, including changes below the first band.
Use the cell content width after table sizing. Keep block markers at
their outside edge and count inside markers with the adjacent content.

Apply positive spare width once at the [line origin](../../crates/engine/src/styled/fragments.rs),
after wrapping, before continuing or opening fragments. This moves all
in-flow spans and their paint, static inline points and hit regions
together. Adjusting text runs afterwards would leave decoration, images
and link bounds behind. Center uses half the spare width without rounding.
In horizontal LTR flow start and left use zero, right and end use all.
An overfull line stays at the leading edge to keep its start reachable.
Use the unshifted advance for intrinsic sizing and missing-image estimates.

Extend [pre-wrap](147-preserve-wrap.md) beyond start alignment. At a
soft break exclude its trailing spaces and tabs from alignment. Keep
the whole advance for decoration and hits. Forced and final lines
count those advances while they fit and have no spare space on overflow.
Break-spaces and pre keep their advances. Count the pending group's
suffix separately from the accepted line's suffix. Joined text can cross
a change of whitespace mode. Trimming every trailing blank would also
shift earlier non-hanging spaces. A backward walk of the emitted suffix
can require one more prefix measurement. Retain full-run validation,
including over-budget text that would be outside the viewport.

The line builder borrows its block style instead of copying a font.
An outside marker records the nonzero position after inserting its
display item. Reserving zero for absence keeps this handle one word.
Those two changes pay for the two suffix counts on the 64-bit fixture
host. Keep the [ADR 185](185-scene-storage.md) suspended layout size
check separate from the computed style and declaration limits.

## Scope and rollback

No justification, match-parent, RTL, bidi, vertical writing, changes to
HTML defaults, general table alignment, UI, new privileges or gate changes.
Keep the [authored cases](../../tests/compat/text_align.md) independent
of every pinned WPT call. Repeat [verification](../verification/rendering.md#horizontal-text-alignment)
after integration, including the fixed paint observations. Reverting
requires removing the cascade, line offset and corresponding assertions
together, restoring the previous line tag and rebuilding the guest.
No stored state changes.
