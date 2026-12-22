# 025 · Single-use raster exchange

**Adopted for offline M4 · 2026-12-21 · A03, N01–N02, R05–R09, S01–S03**

Extend [019](019-fixture-ipc.md) with a separately selected v2 for synthetic
documents. The trusted driver chooses the version before launching a fresh
child. No negotiation, downgrade, unsolicited resource requests, ambient
loader or URL authority. Keep the same little-endian header, operation
binding and EOF rule. Reject unknown tags, invalid lengths and duplicates.
The [S03 limits](../../SPEC.md#security) apply on both ends.

## Request

Version 2 tag 1 carries u16 width, height and HTML byte length, raw HTML,
then records to the end. Each record has a role byte (1 for UTF-8 stylesheet,
2 for encoded image), u16 name length, u32 content length, name and content.
One name has exactly one role. Match decoded HTML attributes literally.
The driver supplies allowed bytes and must enforce policy independently.
Missing or mismatched entries behave like missing resources.

Names consist of nonempty slash-separated ASCII segments, optionally
preceded by one slash. Allow letters, digits, dots, underscores, tildes
and hyphens. Reject a segment equal to two dots. Only link targets may
append a hash and nonempty fragment from the same character set or use
a fragment alone. This excludes schemes, network paths, query strings,
escapes, controls and credentials. It also excludes many ordinary URLs.
No name is a filesystem path.

Borrow linked sheets for the duration of the [cascade](009-styles.md)
so the worker can drop them with the document. Repeated references must
keep their source order. Charge each match against the [CSS budget](../../SPEC.md#networking)
to limit rule expansion instead of dropping duplicates. Cache each reached
image result by name within the worker. Two aliases still cost two decodes.
The image store retains its existing [limits](010-image-decoding.md).

## Reply

Tag 2 carries u16 width and height followed by exactly four bytes per pixel
in [paint order](021-cpu-paint.md) from the top left, then hit regions in
display-list order. Reject a different viewport or any nonopaque pixel.
Each region carries u16 left, top, right, bottom and target byte length,
then target bytes. Half-open edges enclose at least one viewport pixel.
Keep zero-length targets as blockers. Scan backwards for the first hit,
including blockers. Unsupported references become blockers in the renderer.
The receiver rejects an invalid nonempty reference. Empty tags 3 and 4
report document and layout failures as in v1.

Even correct framing cannot prove the truth of pixels or links. Recheck
each navigation in trusted code. Copying pixels costs bandwidth but avoids
shared memory and platform handles. Integer edges omit subpixel input in
exchange for exact pixel-center hit tests without wire floats. A bounded
snapshot avoids a bidirectional resource protocol but cannot load on demand.
The [v1 restrictions](019-fixture-ipc.md#development-sandbox) still apply.
