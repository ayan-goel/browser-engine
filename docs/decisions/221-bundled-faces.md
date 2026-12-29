# 221 · Bundled font faces

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, F04, S03, V01–V02**

[ADR 316](316-public-type.md) later adds four sans-serif faces to the painter.
The original alias set is unchanged.

## Closed sources

The [Latin painter](021-cpu-paint.md) already contains eight reviewed
TrueType files. An author can bind a name to one of those files in an
eligible stylesheet. The [descriptor parser](../../crates/engine/src/css/typography/faces/descriptors.rs)
checks a literal prefix, family and complete suffix. No filesystem,
base URL, system family lookup, packet resource or byte loader participates.
The same spelling in a link or image has no special status. Keep
[the pinned assets](../../tests/fixtures/SHA256SUMS), license,
[Latin shaping](014-fonts.md), caching and raster limits unchanged.
A general font loader would need a separate policy and decoder review.
Recognizing a few extra family keywords alone could never select files
from author descriptors or apply style masks.

Use the [fixture grammar](../contracts/rendering.md#bundled-faces).
Reject a whole rule with an unknown, repeated or invalid descriptor.
Silently dropping a restriction such as unicode-range could make a face
apply to text that the author excluded. Reject source lists, even with a
known first file. Fall back through the declaration's family list.
These are local controls outside general web font conformance.

## Matching and costs

Collect aliases in the [sheet traversal](../../crates/engine/src/css/cascade/sheet.rs)
after existing eligibility checks, including media selection. Retain
borrowed rule bodies while collecting selectors, then parse declarations
against the finished table. A rule can use a family defined later without
a second lookup of a linked sheet. Temporary rule vectors can overlap
during this conversion. [ADR 226](226-font-cascade-cost.md) later
replaces this overlap with in-place conversion. Discard all aliases and requests after each
style pass, including when the next pass has a different viewport or
inline policy.

Stop before secondary tokenization above 1,024 bytes per body, including
comments and whitespace. A 128-byte name allows multiword aliases while
limiting key storage. Keep at most 64 distinct aliases per pass. Ignore
additional names and continue to update existing slots. This limits key
text to 8 KiB plus container and allocation overhead. The initial sheet
scan and rejected definitions still consume work under the original
input, fuel and time limits.

Use [four slots](../../crates/engine/src/css/typography/faces.rs) per alias
to match the weight threshold and style choices of the [shorthand](198-font-shorthand.md).
A later valid definition replaces just its slot. After the cascade, try
the requested style with the requested weight and then its alternative.
Repeat with the other style only on a miss. The chosen file need not
share its slot's attributes. Carry the request down the existing ancestor
stack, so changing one trait can select a different file without losing
the other. Keep only the physical face and size in computed style. This
uses temporary space for copied slots and avoids per-element string
ownership, repeated name matching and changes to scene storage. The
existing measurement and mask keys then agree without synthetic slant or
weight.

## Rollback

Remove registration and request inheritance together, restore built-in
family selection in both declaration paths, rebuild the guest and repeat
the [shorthand and paint controls](../verification/rendering.md#font-shorthand).
No persistent state, dependency, API, authority or gate change.
