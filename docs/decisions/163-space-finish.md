# 163 · Breaks in preserved whitespace

**Offline · 2026-12-22 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

## Shorthand and cascade

Extend [ADR 156](156-space-trim.md) with two inherited states,
`WhiteSpace::BreakSpaces` and `WhiteSpace::PreserveBreaksNoWrap`.
[CSS Text 4 §3](https://www.w3.org/TR/2026/WD-css-text-4-20260814/#propdef-white-space)
allows either order of collapse and wrapping with one contiguous trim
group. Omitted wrapping defaults to wrap. Keep the trim flags in their
existing three bits, reset independently at each shorthand and inherit
them only on explicit request. Exhaustive matches need both new arms.
Keep unsupported combinations outside this subset, including
`break-spaces nowrap`. No new longhands or CSSOM support.

## Fitting

Under [§4](https://www.w3.org/TR/2026/WD-css-text-4-20260814/#propdef-white-space-collapse),
break-spaces provides an opportunity after each preserved space or tab.
A word and its first following separator stay together, even if that
overflows an empty line. Preserve the entire advance for fit and for
decoration and hits. Reusing [pre-wrap](147-preserve-wrap.md) would
hang the spaces and lose interior breaks. Keep a distinct pending break
until the next content so closing edges still count against the last
separator. Retain the block grid for tabs on either side of a wrap.

Measuring every joined prefix would repeatedly scan long runs. Once
the first separator has a position, group the interior of each same-kind
sequence by the remaining width and the fixed space or tab stride.
Always consume at least one separator, including at zero width. The
ordinary joined measurement still checks fit and the font budget.
This relies on the pinned fonts’ uniform space advances. Splitting at
inline boundaries can still require repeated measurements. Retain
the existing block scratch, painter, cancellation and guest limits.

With [preserve-breaks](130-text-breaks.md) and nowrap, keep pre-line
normalization and trimming around LF but use nowrap grouping, including
at image boundaries. Delay a collapsed separator across empty padded
inlines so a forced break can still discard it without losing the
surrounding decoration. Keep the existing trim walks before layout.
This remains the styled ASCII subset. No general Unicode line breaking,
bidirectional layout, UI, authority or gate change.

## Review and rollback

Keep [all 72 calls](122-white-space-vectors.md). The new matches are
valid line 18, computed line 19 and shorthand lines 31–33 and 40–41.
Test each from both additional prior modes. Require the separate
[geometry, replay and guest controls](../verification/rendering.md#offline-white-space-vectors).
Rollback removes both modes, restores the six controls and seven known
failures, and rebuilds the guest. Repeat both fixed paint checks after
integration. No persisted state changes.
