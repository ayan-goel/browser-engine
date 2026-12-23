# 229 · A pinned OpenType shaper for complex runs

**Offline comparison · M6 · R05–R09, S03 · 2026-12-23**

[ADR 013](013-one-engine.md) reserves external shaping for complex text.
Use a separate offline process for a fixed unidirectional Hebrew run.
Select Liberation Serif Regular through the [bundled font rules](221-bundled-faces.md)
in the Rust consumer. A blocked style or unavailable source must leave
the mono fallback active. No Latin measurement or display path changes.

## Positioning

The [adapter](../../tests/pinned-shaper/shape.py) checks the exact
local HarfBuzz library and font digests. It copies the font bytes into
a blob, selects face zero, checks 2,048 units per em, requests OpenType
font functions and allows only the ot shaper. It never asks for a system
font. Restrict input to 1–4,096 Hebrew scalars or spaces. Specify RTL,
Hebrew and he. Read visual-order IDs, UTF-8 byte clusters, advances
and offsets before freeing any handle. The two hosts use different
library versions. Pin the expected output independently of the library
path and treat any version drift as a fresh review.

The [fixture driver](../../tests/pinned-shaper/check.py) compares each
record against literal design units. One vowel group yields multiple
glyphs with cluster zero, one word uses a vertical displacement, and
the spaced phrase has a cluster after an ASCII space. These are
regression references based on the installed implementations. They
do not prove general conformance.

## Replay

Pass a four-byte HBR1 header and one case number followed by one to
4,096 twenty-byte records. Each has little-endian u32 glyph and cluster
and signed i32 X offset, Y offset and horizontal advance. Reject any
vertical advance. The case selects immutable text in Rust. Send no paths
or pointers. The [test driver](../../tests/pinned-shaper/raster.rs)
requires exact record alignment and the [positioned-run checks](227-positioned-glyphs.md)
before replay at 24 and 48 CSS pixels. Compare signed left and top,
dimensions and complete alpha bytes in each mask between profiles.
Record the digests so another host can compare them. Do not publish a
partial first mask on failure of the second.

The trusted local process loads a native library with its own system
dependencies. Neither binary nor font data comes from the page. This
opt-in build supplies no browser or renderer linkage and grants no
loading authority. Mixed scripts, bidi segmentation, caret mapping,
fallback between fonts and scheduling in the reader remain separate.
Revert the comparison directory to remove the adapter. No state,
wire protocol or library installation needs rollback.
