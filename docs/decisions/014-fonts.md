# 014 · Pin a TrueType face and share run positioning

**Adopted 2026-12-21 · M3 · R07, S03–S04 · Extends [013](013-one-engine.md)**

[ADR 316](316-public-type.md) later adds four sans-serif faces to the painter.
The original alias set is unchanged.

Host font versions and system fallback can change line breaks and pixels. Embed
one unmodified [Liberation Serif Regular](../../crates/engine/src/font/fixture)
for repeatable offline Latin tests and reader use. This costs 393,692 bytes and
only supplies one style. Subsetting would require maintaining a renamed
derivative. Keep the [OFL notice](../../crates/engine/src/font/fixture/OFL.txt)
with redistributed copies. The reader migration and packaging check remain open.

The borrowed face reads [OpenType tables](https://learn.microsoft.com/en-us/typography/opentype/spec/otff)
with checked slices. Limit directory scans to 256 records. Use one positioning
pass for width and for paint, preserving UTF-8 cluster offsets and scaling the
accumulated design-unit pen only at output. This avoids repeating rounding errors
and per-glyph allocations during wrapping. Use the first horizontal format 0
kern subtable and compose common Latin-1 accents when mapped. Other U+0300–036F
marks after a base share its cluster with zero advance and approximate placement.
Fallback tries U+FFFD, U+25A1, question mark and finally glyph zero. The pinned
face has an empty glyph zero. No complex shaping, bidirectionality, GPOS,
variable axis selection, CFF, font downloads or host calls.

[ADR 227](227-positioned-glyphs.md) adds a separate offline entry point
for already positioned RTL glyphs. The Latin path above remains unchanged.

## Run masks

Derive a conservative box from scaled control points. Carry fractional
positions through quadratic subdivision, stopping at a maximum chord error
of 1/16 px per axis. An analytic scan converter could give smoother coverage
at small sizes. A fixed 4×4 sample grid gives 17 coverage levels with simple
independent tests and a two-byte scratch mask per pixel. Sort crossings per
glyph and union covered samples across glyphs so overlapping text cannot
erase previous ink. Skip hinting to keep bytecode execution out of the parser.

Use deterministic operation ceilings from [S03](../../SPEC.md#security).
These bound repeated work independently of CPU speed. A caller may cancel
between glyphs, including via its own deadline. This provides no wall-clock
guarantee. Keep expensive work off the UI thread and account for multiple
live masks in the consumer. The caps apply separately to each call.

## Provenance and updates

The binary is the unchanged file at
`usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf` from Ubuntu
`fonts-liberation` version `1:2.1.5-3` in
`pool/main/f/fonts-liberation/fonts-liberation_2.1.5-3_all.deb` (package index
SHA-256 `065c2ab1abc9108b17d401016dc594b79750904390f095845c93bb06e1153acc`).
The [upstream 2.1.5 license](https://github.com/liberationfonts/liberation-fonts/blob/2.1.5/LICENSE)
includes both copyright notices. Only trailing whitespace was stripped.
On update, review license and coverage, compare geometry and ink, then update
the [checksums](../../tests/fixtures/SHA256SUMS) and record differences.
