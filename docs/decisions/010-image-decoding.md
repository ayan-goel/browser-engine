# 010 · Decode fixture images in safe Rust

**Adopted for M3 · 2026-12-21 · [R07](../../SPEC.md#rendering) and [S03](../../SPEC.md#security)**

## Context and decision

The owner requested in-repository PNG, GIF and JPEG decoders.
For this slice this means implementing the PNG and DEFLATE
algorithms directly with the Rust standard library. The reader supplies
bounded bytes. Decoding has no URL, file, socket or platform interface.
Keep in-process use limited to controlled fixtures under
[ADR 013](013-one-engine.md).

One document owns one append-only image store. Its borrowed RGBA8 frames
stay in source order with straight alpha. This keeps the pixel reference
independent of host compositing and makes a failed decode discardable. A
numeric index is meaningful only with that store. The presenter must check
document identity before resolving one.

Validate dimensions against the available output budget before decoding.
Join consecutive image chunks within the encoded limit and send inflated
bytes directly to the row filters. Keep only two scanlines and the advertised
history window, at most 32 KiB, in addition to the compressed stream,
tables and final pixels. Validate the PNG CRCs and zlib Adler-32 before
publishing a frame. Ignore ancillary text and color profiles without
decompressing them. The supported subset is in [R07](../../SPEC.md#rendering).
[ADR 216](216-packed-png.md) extends the scanline format to packed samples.

## Alternatives and costs

Maintained codecs would have provided broader format support and external
security maintenance. The dependency constraint puts that review burden
on the project. A full inflated copy would simplify indexing but duplicate
most of a large RGBA frame. Streaming requires separate history because
DEFLATE references filtered bytes, while PNG predictors use reconstructed
samples. The encoded join costs one copy and avoids a separate allocation
per chunk.

Revisit the supported formats against concrete fixture needs. Before any
untrusted navigation, require isolation, cancellation, decoder review,
adversarial tests and measured memory including host copies. Passing the
[fixture checks](../verification/rendering.md#m3-image-decoding) grants no public access.

For [reader traversal](217-reader-restore.md) only, transfer the whole
store and its bindings to a fresh parse of the same compiled fixture.
Ownership stays exclusive throughout the transfer.
