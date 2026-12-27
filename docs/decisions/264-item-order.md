# 264 · Visual order and reading order

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, B04–B05, X1, S03, V01–V04**

Extends [flex placement](232-flex-layout.md#order) and
[grid placement](243-grid-tracks.md). See
[CSS Display 3](https://www.w3.org/TR/css-display-3/#order-property).

## Decision

Form items in document order first, across boxless wrappers. Assign
anonymous runs of text order zero. Then stably sort by the integer order
before flex line breaking or grid auto-placement. A grid with an ordered
child uses the track cursor because the streaming cursor has already
placed earlier items by the time it sees a later child. Fixed grid areas
can still overlap. Reverse directions move positions within the sorted
sequence. Paint and pointer hits follow the layers after sorting.

Reordering the underlying document would change selector matching,
counters, duplicate IDs, link traversal and script queries. Instead
retain the original child ranges and link owners. After the last height
pass, record each layer's range of text runs. Compute a permutation
from those ranges, update the text paint indices and move the runs in
place. A nested container has already restored its own text. The
[reader projection](219-reader-projection.md) still sees document order.

The bundled reader previously visited text in display order even when
Rust supplied a different run order. For an out-of-order frame the
[text projection](../../crates/platform-macos/TextMap.swift) orders text
slots by run index and retains the original fragment indices. Search,
selection and text labels follow those runs. Word and drag gestures
still prefer the topmost painted fragment. Non-text slots, including
image-only accessible entries, keep their existing positions. This
does not add a text channel to the separate raster-only trial app.

## Costs and limits

Sorted input needs only an order check. Genuinely reordered flex rows
use the same temporary layers as baseline alignment. Sorting costs
O(n log n) per reordered container with n items. The text permutation
uses one index per local run and moves strings without copying their
bytes. A nested reorder can revisit the runs in its subtree. Parsed
depth, node, track, fuel, memory and hit limits remain unchanged.

Like stack levels, the parser accepts finite unitless numbers with
integer values. The tokenizer does not distinguish 1 from 1.0. Clamp to
the signed 32-bit range to avoid wraparound. Positioned children retain
the separate stacking rules. This does not change the browser chrome,
introduce new keyboard commands or grant page, script or storage access.

Run the [ordering checks](../verification/rendering.md#item-order).
