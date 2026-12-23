# 227 · Rasterize one supplied RTL run

**Offline · 2026-12-23 · M6 · R07, S03, V01–V02**

## Ownership

Extend [ADR 014](014-fonts.md) with a separate safe Rust entry point
for a trusted complex-script shaper. A Hebrew vowel can share its
base's cluster and move in both axes without advancing the pen.
Feeding the glyphs back through Latin positioning would lose that
placement and could apply kerning twice. Accept positions only.
Keep the font parser, outline decoder and coverage rasterizer in
[the engine](013-one-engine.md). This decision adds no external
library or ABI.

The caller binds the original UTF-8 run and pinned font bytes to the
shaper, sets the scale to the face's units per em and rejects vertical
advances. For the Hebrew study use Liberation Serif Regular at 2,048
units per em. The engine checks the [supplied fields](../contracts/rendering.md#supplied-rtl-runs)
but cannot prove the face identity or the linguistic correctness of
a substitution from IDs alone. No page, CSS or worker path supplies
these values. Paragraph direction, line breaking, selection, script
detection and production shaping remain outside this study.

## Bounds and sampling

Check the entire sequence before reading any outline. Independent
source and glyph caps accommodate substitutions while bounding the
temporary placement vector. Keep the pen in integer units and scale
each absolute origin and the final advance once. Four em per component
allows marks displaced beyond the base box. The separate pen and origin
cap allows one em per glyph on average across a full forward run.
These fixture limits can reject valid fonts with extreme spacing.
At 512 px per em even the largest displaced origin is within 2,097,152
pixels. The ordinary mask area and work limits still apply.

The [Latin cache](../../crates/engine/src/font/shapes.rs) holds spans
on fixed sample rows. Translating them after scan conversion would
quantize vertical placement. Instead translate decoded points in
design units before deriving bounds and crossings. Decode each supplied
glyph afresh to avoid retaining a cache entry per mark offset. This
costs repeated decoding on a long run. Both paths place horizontal
spans fractionally and share one budget per call through the
[mask builder](../../crates/engine/src/font/raster.rs). Union coverage
at sample resolution so coincident ink contributes only once.
Cancellation between glyphs discards all work. A single outline,
sort or mask conversion remains uninterrupted.

## Rollback

Remove the offline method and input type together with their callers.
Restore the original cached raster loop and repeat the
[font and paint checks](../verification/rendering.md#positioned-rtl-glyphs)
with the unchanged checkpoints. No stored data or protocol migration.
