# 166 · Run-in flow

**Offline fixtures · 2026-12-22 · M6 · X1, R04–R09, S03, V01–V04**

## Scope

[CSS Display 3 §2.1](https://www.w3.org/TR/css-display-3/#outer-role)
defines an inline-level outer role with flow as its default inner mode.
[Section 2.3](https://www.w3.org/TR/css-display-3/#list-items) permits a
marker. Extend [ADR 118](118-display-flow.md) and
[ADR 145](145-list-flow.md) with `Display::RunIn` and
`Display::RunInListItem`. Each accepts an explicit `flow` and any keyword
order. Reject the entire value for duplicate roles or unsupported inner
modes, including `flow-root`. That mode needs an atomic inline box.
Keep hidden and metadata suppression. Apply
[root blockification](https://www.w3.org/TR/css-display-3/#root) after
inheritance and preserve the list-item flag.

[Section 5](https://www.w3.org/TR/css-display-3/#run-in-layout) requires
a sequence of run-ins to become the first inline content after the
marker of a following block in the same formatting context. A block
alias would lose inline participation. An inline alias could join
preceding text and could never reach the next paragraph. Keep this
at-risk feature scoped to authored fixtures in horizontal normal flow.

## Source order and box order

The [fixup pass](../../crates/engine/src/styled/run_in.rs) leaves the
DOM and computed map intact. Record link indices, first boxed ID owners
and marker numbers in source order. The receiving box may itself be
linked or numbered, so deriving any of these from paint order can
change keyboard traversal, fragment coordinates or the next ordinal.
Use the same counter implementation as ordinary flow. Skip hidden
subtrees and pass through contents wrappers without losing their
text style or link.

Collect a [sequence](../../crates/engine/src/styled/run_in/sequence.rs)
of sibling run-ins with intervening spaces, tabs and normalized newlines.
In this subset a collapsible gap before the receiving block travels with
the sequence. Preserve its normal collapse and wrapping, without adding
a separator where none existed. A preserved gap before a block stays
visible and prevents merging. In particular both pre-line and
[non-wrapping preserved breaks](163-space-finish.md) collapse ordinary
spaces but retain LF. Test the break behavior independently of soft wrap. Keep the [trim cuts](156-space-trim.md)
over the original source. Other inline content, block images, breaks
and [flow roots](155-flow-root.md) stop descent. When the next box is
an ordinary block or block list item, follow its leading boxes, collecting
newly adjacent run-ins. Remember just the deepest destination.

Skip the original visits for a moved sequence and prepend its saved
visits once, after opening the receiving block and its marker. This
keeps source text, links and inheritance while measuring padding,
wrapping, images and anchors against the final line geometry.
Otherwise start a fresh anonymous group with following inline siblings.
The next run-in sequence, a block or the end of the box parent ends
that group. A line boundary suffices in the existing layout model since
the anonymous block has no independent decoration or margins.

## Markers and limits

[CSS Lists 3 §3.5](https://www.w3.org/TR/css-lists-3/#list-style-position-property)
treats outside as inside for an inline box. Use the existing bullet or
decimal label with one preserved space, the item's font, color and link
and no underline. Let the line builder measure and wrap it. Count
suppressed labels. Replaced images keep their own decoration and the
label precedes the replacement.

[Inlinification](https://www.w3.org/TR/css-display-3/#transformations)
makes nested plain run-ins inline through inline and boxless ancestors.
With [inline item support](164-inline-list.md), nested marked run-ins
compute to inline list items. Use the same separate inside marker span
for both kinds, with normal trimming barriers and source numbering.
Full inlinification of block children would need
inline flow roots. If any visible descendant is block-level, retain the
whole heading as a separate block with its children and any outside
marker. This is a fixture fallback. No general inlinification, generated
pseudo-elements, floats, positioning, bidi, CSSOM or general list support.

Each layout scans styles for run-ins. With none, allocate no fixup
storage. Otherwise walk the visible source once with an explicit stack,
then consume each prefix once. Expected constant-time map lookups and
storage bounded by document nodes avoid copying subtrees or repeatedly
moving a growing prefix down nested blocks. Existing counter scope
restoration, line fitting, decoration and trim costs still apply.
Guest memory, fuel, paint and hit limits are unchanged.

## Later extension

[ADR 171](171-atomic-flow.md) supersedes the exclusion of atomic
inline and run-in flow roots and the fallback for block children
of a flow run-in. The earlier scope above records the original slice.

[ADR 179](179-flow-cost.md) combines detection with trim and the
additional table and atomic roles that now require source order.

## Verification and rollback

[ADR 116](116-display-vectors.md) retains both controls and every
selected call. The [11 pairs](../../tests/wpt/README.md#display-selection)
are separate from [scene, frame, policy and replay checks](../verification/rendering.md#offline-display-vectors).
Repeat the [paint checkpoint](071-paint-checkpoint.md) on the combined
module. Rollback removes both variants and fixup together, restores the
22 known failures and rebuilds the guest. No data migration, dependency,
UI, privilege or gate change.
