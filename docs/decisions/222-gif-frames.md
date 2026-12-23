# 222 · Select one composited GIF screen

**Offline fixtures · M6 · X1, R07, S03, V01–V02 · 2026-12-23**

The [document store](010-image-decoding.md) needs only the first image.
Scanning every frame there would make unrelated later damage affect a
valid first frame and change [interpreted admission](068-image-admission.md).
Keep that entry point and its one estimate. The separate native
[selector](../../crates/engine/src/image/gif/sequence.rs) accepts fixture
bytes and a position. It has no page, clock, worker or I/O interface.

## Bound a request before expansion

Check the existing 8 MiB input, 16,384 per axis and 16 million screen
pixels. Walk the blocks to an exact trailer, borrowing palettes and
compressed streams. Keep up to 256 descriptors. Even a tiny frame
initializes the [LZW tables](065-image-costs.md), so the area limit
alone would allow excessive setup. Debit every rectangle against one
16 million index allowance, including covered, transparent, discarded
and later pixels. These fixture limits allow a single maximum frame
or many small ones. They may reject otherwise valid animations.

After preflight, expand each stream once using the same rectangle,
palette, interlace and exact output checks as the static decoder.
Require every stream to validate before returning anything. This costs
a structural pass and full validation even for an early selection.
A bad tail cannot make success depend on which instant was requested.

## Reconstruct the selected display

Use the [fixture timing rules](../contracts/rendering.md#gif-selection)
to choose the frame before decoding. Reconstruct one pass from transparent
black. Keep writes for retained frames and the selected frame. For a
prior restore-background frame validate the pixels and fill its full
rectangle with the disposal color. For restore-previous validate without
writing, which leaves the pre-frame state intact even on consecutive
restores. Discard later writes. This also avoids a backup copy of the
whole screen for a tiny rectangle.

One call owns at most one 64,000,000-byte RGBA canvas plus descriptor
storage and bounded decoder scratch. It retains no decoded history.
Repeated calls redo the work. The bounds apply per call, exclude caller
retention and allocator overhead, and establish no elapsed time limit.
There is no mid-decode cancellation, playback, document integration or
change to [public loading gates](../gates.md). See the
[offline checks](../verification/rendering.md#gif-selection).
