# 231 · Text spacing and case

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, B04–B05, S03, V01–V04**

## Values and storage

Headings and labels in saved pages rely on `letter-spacing`,
`word-spacing`, `text-transform` and `text-indent`. Inherit all four.
Spacing accepts normal or a signed px, em or rem length. Transform
accepts none, uppercase, lowercase or capitalize. Indentation also
accepts a percentage, which stays relative until each block knows its
width. Reject any other value as a whole declaration, including
percentage spacing, calculations, `var()`, `hanging`, `each-line`
and `full-width`. Form controls reset all four by default. Their own
declarations still apply, and `revert` selects that reset.

Keep [one shared value](../../crates/engine/src/css/text_spacing.rs)
in the existing optional style extension. Descendants that inherit it
share the allocation. Ordinary styles retain their inline size. The
alternative of four inline fields would widen every map bucket for
pages that never use them.

## Source and rendering

A scene run always holds source characters. An optional
[effect](../../crates/engine/src/layout/effect.rs) derives the rendered
text and advance. Measurement, painting and the reader's prefix lookup
all call it. Case maps one source scalar at a time from left to right,
so the rendering of a source prefix is a prefix of the full rendering.
That property replaces an offset table, including for ß to SS. Copy,
Find and accessible text read the source field and need no reversal.
Storing the transformed text with an offset map would duplicate state
that every cut, join and collapse must update.

Use only the standard library's scalar mappings. For capitalize, raise
the first alphanumeric scalar of a word and lower the rest of its
expansion, giving Ss for ß. Apostrophes, full stops, underscores,
soft hyphens and combining marks do not end a word. A word continues
across inline edges and ruby columns. No language rules, contextual
final sigma, dedicated titlecase digraphs or full-width forms.

Never split one source letter's expansion between lines. Another
engine may break between the two letters of an expanded ß.

## Advances

Add spacing after shaping. CSS Text suppresses only optional ligatures
under tracking, so [kerning stays](../../crates/engine/src/font/spacing.rs).
The bundled shaper forms no ligatures. Keep combining marks with their
base and give zero-width format characters no letter spacing. Add word
spacing after U+0020 and U+00A0. Tabs keep their stops, measured with
the block's spaced space.

Add letter spacing after every cluster, including the last one on a
line. CSS Text asks for none at line edges, while shipping browsers
retain the trailing advance. The uniform rule makes adjacent runs,
backgrounds, underlines, hits and prefix widths additive without
knowing the next run. The cost is a visible trailing gap in end-aligned
or decorated text. This reading of the specification and of other
engines comes from memory because the slice had no network access.

Strong negative tracking can move the pen behind its origin. Clamp the
run's box at zero width and let its ink overflow. Extend the paint
visibility test by the largest possible retreat so ink is not lost.

## First lines

Insert one [leading advance](../../crates/engine/src/styled/lines/indent.rs)
before the first content of a block container. Fitting, alignment,
emergency breaks, float clearance and intrinsic widths then share
one number. It owns no display item or hit. Lines after a child block,
a forced break or a soft break get none. Treat a percentage as zero in
intrinsic passes. Outside markers, static positions of out-of-flow boxes,
image alternative text and text inside single-line controls stay unindented.

## Limits

Count rendered scalars against the existing 4,096 per run. Stop mapping
within one expansion of that limit. Key cached masks by rendered text
and physical spacing. Glyph work, mask area, fuel and geometry
[limits](014-fonts.md) are unchanged. Wide tracking on a long unbroken
line can exceed the mask area and refuse the page, as an oversized font
already does.

An ordinary run grows by one optional pointer. A one-based link index
pays for the new span field, preserving the span and suspended-line
budgets. No permission, resource, script or reader UI changes.

The [authored matrix](../../tests/compat/text_spacing.md) compares frames
with explicit margins and literal text. See the
[procedure](../verification/rendering.md#text-spacing). To roll back,
remove the four declarations, the style extension, the run effect and
the leading advance together, then rebuild the guest. No stored state
changes.
