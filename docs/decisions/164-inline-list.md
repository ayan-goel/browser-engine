# 164 · Inline flow list items

**Offline fixtures · 2026-12-22 · M6 · X1, R04–R09, S03, V01–V04**

## Display and numbering

[CSS Display 3 §2.3](https://www.w3.org/TR/css-display-3/#list-items)
allows one outer role and optional flow alongside list-item in any
order. Extend [the block decision](145-list-flow.md) with
`Display::InlineListItem`. This preserves both line participation and
the marker across explicit inheritance. An inline alias loses numbering.
A block alias changes widths and splits the line. Blockify an inline list
item at the [document root](https://www.w3.org/TR/css-display-3/#root)
by changing only its outer role. A non-root inline cannot establish a
[block query width](115-line-sign.md). [Run-in flow](166-run-in.md) also uses the inline marker span after
fixup. Keep inline-block and inline flow roots unsupported. [Block flow roots](155-flow-root.md)
retain their independent formatting context.

Advance the same [counter](../../crates/engine/src/styled/marker.rs)
once before choosing block or inline layout. This keeps implicit scopes,
boxed list resets, signed attributes and counting with marker type none
independent of line breaks and image availability. Hidden and source
subtrees stay suppressed. No automatic change to the styled li defaults
or the separate reader.

## Marker placement

[CSS Lists 3 §3.5](https://www.w3.org/TR/css-lists-3/#list-style-position-property)
makes outside equivalent to inside for inline boxes. Use the marker
as the first child within the inline edges, including on an empty item.
Follow the [default marker rule](https://www.w3.org/TR/css-lists-3/#marker-pseudo)
for preformatted whitespace and the [predefined counter styles](https://www.w3.org/TR/css-counter-styles-3/#predefined-counters)
for U+2022 plus a space or decimal digits plus a full stop and a space.
The drafts leave details of marker whitespace under discussion.

Keep a separate measured span with the item's font, color, line height
and link, without the principal text underline. This costs one run and
one display item per visible marker. Combining the string with authored
text would lose the preserved suffix during collapse, allow shaping
across the boundary and give a first child control of the label.
Keep the suffix with the next adjacent word. Authored separators,
images and forced breaks retain their normal opportunities. Stop
[neighbor trimming](156-space-trim.md) at the visible marker in either
direction. Apply the item's own inner trim to document text.

Use the existing fragment painter for alignment, decorations, focus,
clipping, hit testing and wrapped targets. Only the first fragment
gets a marker. A replaced image is atomic, outside the definition of
a non-replaced inline box. In this fixture model place its marker
immediately before the reserved or decoded image box, in the same
unbreakable group. Undimensioned missing images use ordinary alt text.
This is a local replacement convention. It leaves intrinsic sizes
and the image border unchanged.

## Later extension

[ADR 171](171-atomic-flow.md) supersedes the exclusion of atomic
inline and run-in flow roots and the fallback for block children
of a flow run-in. The earlier scope above records the original slice.

## Verification and rollback

Keep [the two prior styles](116-display-vectors.md), all 275 display
calls and the [full selection](../../tests/wpt/README.md#combined-observations).
Only valid lines 97–104 and computed lines 99–106 change classification.
Check [native and guest evidence](../verification/rendering.md#offline-display-vectors)
separately. The node, font, paint, interpreter and reply limits still
apply. Repeat both [fixed paint observations](071-paint-checkpoint.md)
on integration. No CSSOM, general list-style-position, marker selectors,
custom counters, bidi or vertical layout claim.

Rollback removes this variant and span handling together, restores the
16 known failures and rebuilds the guest. No persisted state, UI,
permissions, dependencies or gate changes.
