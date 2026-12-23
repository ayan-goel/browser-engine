# 198 · Font shorthand

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, S03, V01–V04**

## Grammar

Extend the [fixture cascade](009-styles.md) with the common five-field
form of `font`. Allow up to two whitespace-separated prefixes before
the required size. Each explicit style or weight appears at most once.
A `normal` token fills either remaining slot, so `normal italic` and
`normal 600` both work. Preserve the existing weight threshold of
600 for bold throughout the supported 1–1000 range. Only italic and
normal styles are supported. Unitless zero starts the size because it
cannot be a weight.

Use the existing size and line-height parsers. Allow whitespace around
the slash and require whitespace before the family list. Keep a single
calculation token intact through [bounded line arithmetic](115-line-sign.md).
Reject a missing member, bad trailing fallback or mixed global keyword
even after a supported family. A quoted name is literal. Unknown names,
including multiword names, may precede a recognized family. With no
recognized family, reject the entire declaration. The same bundled
[face selection](021-cpu-paint.md) applies after cascade.

## Cascade and storage

Store the [five choices](../../crates/engine/src/css/typography/font_shorthand.rs)
as one parsed property. This keeps importance and ordering in one place.
Expanding five declarations would use more sheet storage and could leave
a partial update when a needed query width is unavailable. Check that
width before applying any choices. Later individual winners still take
effect, so a percentage line height uses the final size. Keep factors,
pixels and the normal keyword separate under [ADR 180](180-line-normal.md).
Omitted weight and style select the regular upright face. Omitted height
selects normal, even over inherited values or element defaults.

All five fields inherit on `inherit` or `unset`. Initial selects the
regular upright 16 px serif face with normal line height. With one
unlayered author origin, both rollback keywords restore the element's
UA choices. Using plain inheritance would lose heading size and weight
or the code face. Pass the borrowed tag name through declaration
application and reconstruct the defaults only on rollback. This costs
one extra argument along that path and keeps the style map free of
tag names or copies of the initial choices. Leave alignment, decoration,
colors, wrapping and whitespace independent.

## Limits and rollback

The [fixture subset](../contracts/rendering.md#rendering-and-fixture-formats)
excludes system fonts, downloads, arbitrary font lookup, oblique,
variants, stretch, relative weights, named or calculated sizes and
variable substitution in font values. Keep the existing longhand
grammar and resource limits. No new font, dependency, API, permission
or gate. The [local matrix](../../tests/compat/font_shorthand.md)
and masked guest checks are separate from upstream observations.
To roll back, remove the shorthand branch and tag argument, retain
the longhand parsers, rebuild the guest and repeat the original
[paint controls](071-paint-checkpoint.md).
