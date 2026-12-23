# 156 · Whitespace at box edges

**Offline · 2026-12-22 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

## Cascade

Extend the five modes of [ADR 147](147-preserve-wrap.md). The August 14
2026 [CSS Text 4 draft, §3](https://www.w3.org/TR/2026/WD-css-text-4-20260814/#propdef-white-space)
allows one trim component alongside collapse and wrapping.
[Section 4.2](https://www.w3.org/TR/2026/WD-css-text-4-20260814/#white-space-trim)
defines its initial value as none and its inheritance as no. Support
`white-space-trim` directly so an author can trim an inherited mode.
An ordinary child inherits only the mode. Explicit `inherit` on the
shorthand copies both, `unset` inherits the mode and resets trimming,
and `initial` restores normal and none. Every valid shorthand replaces
both components at its cascade priority.

[CSS Values 4 §2.2](https://www.w3.org/TR/css-values-4/#comb-any)
distinguishes nested groups from freely interleaved options. Accept
the trim group in any position, with each flag at most once and the
flags contiguous. Report active keywords in before, after, inner order.
Keep the pre-defined forms standalone. Reject malformed or unsupported
values in full, including break-spaces and preserve-breaks with nowrap.
Keep [all 72 calls](122-white-space-vectors.md). Compare canonical
components against the references without adding a CSSOM serializer.

A separate flags field made each x86-64 style 240 bytes even after
packing the flags into a byte. Keep the [232-byte limit](091-compact-edges.md)
by storing the mode and flags in one private byte. Replace the public
`Computed.white_space` field with `white_space()` and `white_space_trim()`.
Callers must migrate to the accessors. The five-mode enum is unchanged.

## Layout

The draft requires processing before Phase I, so trimming can remove
a wrap opportunity. An already measured separator can belong to an
earlier link or sit inside closed padding. Retrofitting the operation
after line breaking would require undoing those fragments. Instead
[walk visible nodes](../../crates/engine/src/styled/trim.rs) once from
each end, recording byte ranges over the original document. This keeps
the original inline events, fonts, link owners and tab positioning.
An empty intersection contributes no text. Do not rewrite DOM strings.

Use source order for discard-after and reverse order for discard-before.
Only collapsible neighbors qualify. Respect the neighboring text's mode,
including preserved pre-line breaks. For discard-inner remove spaces,
tabs and normalized LF at both ends of an inline, even when preserved.
A block instead trims through the last LF on the way in from either end.
Keep intervening whitespace nodes pending until a later LF confirms
their removal. With no edge LF keep the indentation, including an
all-space block. An all-whitespace block containing LF loses both
overlapping edge sequences.

For nested boxes the draft gives no detailed traversal algorithm.
Evaluate all cuts against the original text. Allow a whitespace sequence
to span inline descendants, comments and hidden siblings. A contents
wrapper contributes style but has no box to trim. Treat child blocks,
visible br and images as boundaries, including missing images with alt
text. Attribute text stays outside these cuts. Limit this interpretation
to the engine's normal flow. No bidi, generated content, general Unicode
segmentation or other collapse or wrap longhands.

Layout always checks the styles for trim flags. With none, allocate no
trimming buffers. Otherwise the two iterative walks use linear additional
work over nodes and text, with expected constant-time map access. Stack,
pending entries and changed ranges are bounded by document nodes.
Only ASCII whitespace bytes can be cut. Keep existing font, memory,
fuel and cancellation limits.

[ADR 179](179-flow-cost.md) now checks for trim during the shared
style scan. Both source walks still precede box fixup.

## Verification and rollback

Run the [native and guest controls](../verification/rendering.md#offline-white-space-vectors)
and inspect the [results](../progress.md#whitespace-at-box-edges).
Rollback restores the original field and five prior controls, removes
the trim grammar and walks, reinstates the 22 known failures and rebuilds
the guest. Repeat the fixed paint checkpoint on the combined build.
No persistence, dependency, privilege or gate change.

[ADR 163](163-space-finish.md) adds break-spaces and preserve-breaks
with nowrap and checks the same selection from eight prior states.
