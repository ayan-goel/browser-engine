# 312 · Wide pages

**2026-12-28 · M4 · R03–R05, B01, S02–S03**

The right side of the live certificate page ran past the viewport.
Horizontal scrolling keeps the requested zoom and CSS width. Shrinking
every page to fit could make text unreadable or change which images
the page needs.

After horizontal input, the session sends the desired left column with
each raster. The renderer clamps to visible, non-fixed content, moves ink,
clips and hit regions together, and keeps viewport-fixed controls in place.
The [v4 reply](../contracts/isolation.md#dense-frames) echoes the request
and reports the limit. Reject a different limit at the same size. An old
frame cannot set it. Keep the original byte and work ceilings.

This costs a fresh bounded raster when the column changes. Coalesce
gestures while one is running. Preserve the last frame until a replacement
arrives. Reflow starts at the left edge. No horizontal position persists
across navigation and no pan fetches another document.
