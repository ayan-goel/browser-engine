# 225 · WebP and AVIF fixture decoder

**Offline Apple Silicon study · 2026-12-23 · M6 · R07–R09, S03**

[ADR 013](013-one-engine.md) permits external decoding for these two
formats. Keep [PNG, GIF and JPEG](010-image-decoding.md) in Rust.
The interpreted renderer has no native imports. A library in the
browser would expand its trusted code and read document data directly.
Instead, run a fresh [decoder](../../tests/local-codecs/decode.c) for
each synthetic image. Only the test harness launches it.

## Build

Use the [pinned inputs](../../tests/local-codecs/inputs.txt) already
available on the development Mac. The [builder](../../tests/local-codecs/bundle.py)
copies the exact bytes after digest checks. Link libwebpdecoder 1.6.0
statically. For libavif 1.4.1 select dav1d 1.5.3 and one thread.
The installed library also imports aom 3.13.3 and thereby libvmaf
3.1.0. Rebind these copies within the test bundle, check direct imports
and sign each copy locally. Require a verified signature and App Sandbox
alone on the executable. Never modify the installed libraries or
redistribute the copies. A future build needs a new provenance,
license, safety and dependency review. These tools do not ship with
the browser and the workspace lock is unchanged.

## Data contract

The parent supplies one complete encoded input on stdin and closes it.
Reject more than 1 MiB and any axis outside 1–2,048 before output
allocation. Require the RIFF length and a still WebP. Use strict AVIF
checks with one image, no sequence track, eight-bit samples, no gain
map or transform. Check the dimensions before and after decode.
Discard metadata. Send only RGBA, little-endian u16 width and height
and exactly four straight-alpha bytes per pixel, top row first.
Any refusal must exit 2 silently. No retries or fallback decoder.

The [consumer](../../tests/local-codecs/paint.rs) caps its input, checks
the header and passes the borrowed frame to the [image store](../../crates/engine/src/image.rs).
Recheck exact length, slot and remaining document limits before copying.
This adds one copy and avoids trusting a foreign allocator or capacity.
Use normal layout and CPU paint for intrinsic ratio, clipped bands and
hits. Keep the parent and reference images synthetic. The five-second
test timeout and dimensions do not establish a memory or CPU limit
inside either native codec. Neither arbitrary input nor native decoder
authority is granted to any shipping path.

See [controls](../verification/rendering.md#local-image-codecs).
Revert the test directory and RGBA entry point together. No persistent
state, user profile, entitlements or renderer protocol to migrate.
