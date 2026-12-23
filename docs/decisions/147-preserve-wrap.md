# 147 · Wrap preserved spaces in styled flow

**Offline · 2026-12-22 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

## Inherited mode

Extend [ADR 130](130-text-breaks.md) with `WhiteSpace::PreWrap`.
[CSS Text 4 §3](https://www.w3.org/TR/css-text-4/#propdef-white-space)
makes `preserve`, `preserve wrap` and `wrap preserve` equivalent to
`pre-wrap`. Omitted wrapping defaults to wrap. Keep `preserve nowrap`
equivalent to pre. Reject unsupported combinations as a unit. A caller
matching the public enum exhaustively must handle the new variant.

## Line fitting

In [Phase I](https://www.w3.org/TR/css-text-4/#white-space-phase-1),
a maximal sequence of preserved spaces and tabs gives one opportunity
at its end. Retain the sequence with the preceding word, including at
the start of a line where there may be no word. Defer the decision until
the next text or image arrives. A style or link boundary can change
paint or add an edge inside the sequence without permitting a break.
Keep normalized LF and visible br as forced breaks. A terminal break
does not open an occupied line.

[Phase II](https://www.w3.org/TR/css-text-4/#white-space-phase-2)
hangs preserved whitespace at soft breaks and conditionally at forced
breaks. Both exclude the trailing whitespace from the fit test. In this
start-aligned subset, keep the full advance on the preceding line,
including overflow, for decoration, focus and hits. No other alignment
is implemented. For an overflowing candidate, walk its trailing spans
backwards, retain edge widths and measure any joined prefix without its
final spaces. The following content must fit after the full advance.
Using a collapsed separator would lose both width and ownership.
Measuring a candidate after every space would create extra opportunities
and repeatedly scan long runs. Keep the existing joined measurement
for kerning between words. A wide line with many short words can still
require repeated prefix measurements.

## Tab stops

In pre and pre-wrap, use the [initial tab size](https://www.w3.org/TR/css-text-4/#propdef-tab-size)
of eight space advances in the enclosing block font. Measure from its
content edge and skip a stop less than half a ch away. Recompute the
shift at the candidate position and at the fresh-line origin. Carry
the parent style on the existing close visit so inline font changes
cannot move the grid. The local alternative-text formatter uses the
image style and reserves the furthest run edge.

Keep the tab in the DOM. Emit one blank per tab in a separate scene
run with the measured shift as its width. This keeps the underline,
background and hit area without rasterizing a fallback glyph. It costs
a run for each tab group and does not round-trip literal tab characters
through scene text. Apply the ordinary font budget to the blanks before
positioning, even for a run that would be culled. No custom tab-size,
Unicode line breaking, bidi, CSSOM, trim or longhand support. Defer
break-spaces, which needs a break after each separator and forbids hanging.

## Review and rollback

Keep the [72 selected calls](122-white-space-vectors.md), now from five
prior states. Only valid line 17, computed line 18 and shorthand lines
27–29 gain matches. Check [geometry, replay and limits](../verification/rendering.md#offline-white-space-vectors)
separately. Roll back the mode, tab runs, fitting and expectations
together, restore the four controls and rebuild the guest. Repeat the
[fixed checkpoint](071-paint-checkpoint.md) after integration.
No new dependency, storage, permission, UI or gate change.

[ADR 156](156-space-trim.md) subsequently separates non-inherited trim
flags from the inherited mode and replaces the field with accessors.

[ADR 163](163-space-finish.md) adds break-spaces and preserve-breaks
with nowrap and checks the same selection from eight prior states.

[ADR 189](189-text-align.md) adds horizontal alignment and distinguishes
soft breaks from fitting final and forced lines for pre-wrap.
