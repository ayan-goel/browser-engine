# 130 · Preserve line breaks in collapsed text

**Offline · 2026-12-22 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

## Computed mode

[CSS Text 4 §3](https://www.w3.org/TR/css-text-4/#propdef-white-space)
maps `pre-line` to `preserve-breaks` with wrapping and no trimming keyword.
The omitted wrap component defaults to `wrap`. Accept the bare component
and both orders of the pair. Extend the inherited [ADR 124](124-nowrap.md)
enum with `WhiteSpace::PreLine`. Both `collapses()` and `wraps()` return
true, as for normal text. Exhaustive matches must also consider the mode
to distinguish how newlines behave. Reject unsupported combinations as
a whole, including either order of `preserve-breaks nowrap`.
Keep the default on HTML pre elements and the M1 reader unchanged.

## Breaking lines

[CSS Text 4 §4.1](https://www.w3.org/TR/css-text-4/#propdef-white-space-collapse)
requires forced breaks for preserved segment breaks. The
[HTML decoder](../../crates/engine/src/html/decode.rs) already folds CRLF
and CR to LF. Use each LF in pre-line text to finish the current line,
including empty lines. A terminal LF ends the line without starting a
new occupied line. Continue using the normal soft wrap and image rules.

[Phase I](https://www.w3.org/TR/css-text-4/#white-space-phase-1) removes
collapsible spaces and tabs around the break across inline boundaries.
Finishing a line discards pending space before the break. Track trimming
after it until text, an image or the end of the line. Closing padding
can give a line width without contributing text. Using width to decide
when to stop trimming would insert a space inside the closing fragment.
A pre child can still supply real preserved spaces. A padded pre-line
inline with only collapsible space can also close just before a break.
Keep the first separator pending across such edges. At a forced break
drop the separator and attach the edges without a soft wrap.

Reusing the [collapsed text scan](../../crates/engine/src/styled/lines/content.rs)
adds a mode check and one flag per formatter. A separate normalized
string would need storage and still require carrying inline context.
Do not split long words at a font budget, flatten styles or rewrite the
DOM. Keep block storage, cancellation, font and guest limits unchanged.

## Verification and rollback

Extend [ADR 122](122-white-space-vectors.md) with a fourth prior mode.
Review only valid line 19, computed line 20 and shorthand lines 35–37
as new matches. Keep all 72 calls. Check [independent geometry and
paint](../verification/rendering.md#offline-white-space-vectors) separately.
This covers the existing ASCII fixture subset. Longhands, CSSOM, trim
keywords, general Unicode segmentation and other modes remain open.

Rollback removes the new mode, parser arms and trimming state together
and restores three controls and the original five failures. No data,
dependency, permission or gate change.

[ADR 147](147-preserve-wrap.md) adds pre-wrap as a fifth inherited mode
and prior state, with five new matches in the same selection.

[ADR 163](163-space-finish.md) adds break-spaces and preserve-breaks
with nowrap and checks the same selection from eight prior states.
