# 021 · Replay an immutable scene into an opaque CPU frame

**Adopted 2026-12-21 · M3 · R07–R09, S03–S04 · Extends [013](013-one-engine.md) and [014](014-fonts.md)**

## Frame contract

[Paint](../../crates/engine/src/paint.rs) receives an ordered scene, its
document's image store and a physical viewport. The caller owns document
identity and must reject obsolete frames. Keep one painter per document
and drop it on replacement. Its memory contains exact strings from the page.

Apply CSS scroll before multiplying by zoom times backing scale. Intersect
explicit clips with the viewport. Use half-open pixel-center coverage, matching
the hit test at sample centers. Sample images by nearest neighbor in the
unclipped destination and combine straight alpha over opaque white in encoded
RGB. Filtering and linear light would improve some edges but require different
references and more work per pixel. Present the finished RGBA8 buffer without
another transform.

Use face metrics for the baseline and snap the run origin once. Preserve
fractional positions inside the run. A two-em margin plus one physical pixel
covers the pinned faces' global bounds and origin rounding for early culling.
Italic overhang can extend beyond a hit box. Clip the actual mask at ancestor
and viewport edges. Recheck this margin when replacing any face.

## Work and lifetime

Repainting visible items from scratch costs a full frame allocation and scan
of the list but avoids keeping stale tiles after edits. A checked 128 MiB
frame fits a 6016 × 3384 display. Cache uncolored run masks across frames to
avoid rescanning outlines during scrolling. A bounded FIFO with linear lookup
avoids allocating a key on hits. It can evict frequent runs and thrash on
large pages. [S03](../../SPEC.md#security) bounds slots and payload separately.
One new mask and raster scratch can coexist with the resident cache.

Reject invalid geometry, missing resources and font failures. A zero-size
font contributes no ink. Measurement returns positive infinity on failure so
layout can break a long candidate and retained invalid geometry fails paint.
Cancellation checks surround the frame, precede each item and run between
glyphs on a cache miss. A single large fill or image can delay cancellation.
Neither this check nor cache eviction replaces renderer isolation.

## Font provenance

Use the regular serif in [014](014-fonts.md) and seven unmodified siblings
from Ubuntu `fonts-liberation` version `1:2.1.5-3`, directory
`/usr/share/fonts/truetype/liberation/`. The package index SHA-256 is
`065c2ab1abc9108b17d401016dc594b79750904390f095845c93bb06e1153acc`.
Real bold, italic and bold italic serif plus all four mono faces cost
2,316,332 additional bytes. Synthetic slant or stroke expansion would change
ink without providing the corresponding advances.

Verify the [per-file digests](../../tests/fixtures/SHA256SUMS) on update.
The [shared notice](../../crates/engine/src/font/fixture/OFL.txt) preserves
both copyright notices and the [upstream OFL 1.1](https://github.com/liberationfonts/liberation-fonts/blob/2.1.5/LICENSE)
with trailing whitespace removed. Include it in every redistributed bundle.
