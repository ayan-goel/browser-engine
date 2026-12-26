# 249 · Sharp web pages and a background without an end

**2026-12-25 · M4, M5, M7 · D01, B01–B05, R03–R05, S02–S03, V01 · Offline**

The reviewed picture of the [trial app](244-live-path-app.md) showed two faults. Pages were drawn at one
pixel per point and stretched, so they looked soft on a 2× display. White
began where the page's content ended. [Now](../design/galley/trial-light.png) both are corrected without raising any
limit and without a new permission.

## Density

A frame now counts device pixels. One extra byte says how many of them make a
CSS pixel, in tenths from 5 to 60. That covers zoom from 0.5 to 3 on a 2×
display, so zoomed text is sharp too.

| Part | Change |
| --- | --- |
| [Packet](../contracts/isolation.md#dense-frames) | A new request tag 9 holds the scale and then an ordinary raster request. Tags 1 to 8 and their bytes stay the same |
| [Renderer](../../crates/protocol/src/page/scale.rs) | Lays out at the whole CSS width inside the frame and paints, clips and reports links in frame pixels |
| Both scans | Carry that same CSS width, so a media query cannot ask for an image that the frame hides |
| [Launcher](../../crates/platform-macos/Renderer/Launcher/PagePacket.h) | One more fixed mode. Checks, limits, deadline and reply size are those of a plain raster |
| [Session](../../crates/session/src/surface.rs) | Keeps the place and every history position when the density changes |
| [Window](../../crates/platform-macos/LivePath/LiveView.swift) | Asks for its real backing scale times the zoom, again after a move to another display |

Every ceiling counts frame pixels and stayed where it was: 2,048 pixels per
axis, 16 MiB of pixels, a 1 MiB request, 500 million fuel units, 192 MiB of
guest memory, 3 CPU seconds, 256 MiB for the process and 5 s.

## When a page does not fit

- **A wide or tall window.** At 2× one frame reaches 1,024 points on each
  axis. Beyond that the window asks for less density, evenly on both axes,
  and keeps the page's full width.
- **A costly page.** If the renderer fails a dense frame, the session asks
  once more at one pixel per CSS pixel. That page then stays there, so it
  cannot go back and forth. A page that crashes its renderer therefore starts
  two workers instead of one. A timeout is not repeated.

In both cases the window says so in the quiet place at the end of the address
row, "Lower detail at this size" or "Lower detail for this page". VoiceOver
reads it. A sharp page says nothing.

At the largest document, 64 KiB, the largest frame of 2,048 × 2,048 used at
most 334.7 million fuel units and 75.4 MB of guest memory at 2×. A box of
2,048 × 512 frame pixels with a translucent horizontal gradient ran out of fuel, while
its 1× frame used 137.6 million. The trial checks load such a page.
On 2026-12-26 a rebuilt guest painted that box just inside the ceiling, with
the cutoff near 2,048 × 580. The test now uses the 400 px box of the trial
checks, well past it. The ceiling and the refusal did not change.

## Background

[CSS Backgrounds 3 §2.11](https://www.w3.org/TR/css-backgrounds-3/#root-background)
gives the canvas the background of the root element, or of the first body
when the root has none. The [engine](../../crates/engine/src/styled/canvas.rs)
now does this for color and gradients, so bundled pages, web pages, the local
file window, scripted pages and tab pictures share one rule. It reaches every
pixel of a frame, including rows past the end.

A box whose background moved to the canvas no longer paints its own when that
could show, as with a translucent color, a gradient or round corners. A
gradient is sized by the page and repeats below it. While a window grows, the
gap shows the last color at the page's left edge instead of white.

This changes older results on purpose. The [offset test](../../crates/protocol/tests/page_window.rs)
expected white past the end of the color page, whose root is colored. It now
expects that color and has a page without one beside it.

## Find, selection and VoiceOver text

Still missing for web pages, and not built here. A frame carries pixels, a
title and link boxes. All three need the same addition first.

| Need | Find | Selection and copying | VoiceOver |
| --- | --- | --- | --- |
| Text of each run | Yes | Yes | Yes |
| Box of each run in the page | To mark results | To paint and hit test | For each element's frame |
| Position of each character in a run | To mark part of a run | Yes | For reading by word |
| Order | Any fixed order | Document order | Document order |
| Roles and names: headings, lists, tables, links, image text | No | Line and cell breaks | Yes |
| Whole page, not one band | Yes | For Select All | Yes |

- **A text message of its own.** One more scan with its own mode, sent once
  after the first frame, would keep frames unchanged. It needs its own limits
  for runs, bytes and depth, checked in Rust before the shell sees anything.
  A 64 KiB page also repeats shared text and generated marks, so its text can
  be larger than its source.
- **Layout has to match.** The text must come from the same CSS width and
  resources as the frame. Any change of either makes it stale.
- **Order.** The bundled reader builds its text in paint order. That is right
  for ordinary pages and wrong once `z-index` or positioning paints a box
  early or late. Web pages do both often, so runs should carry their place in
  the document. The bundled reader should then use the same order.
- **Text from a page is untrusted.** Strip control and bidirectional
  formatting characters for VoiceOver labels, as titles do. Copying should
  put plain text on the clipboard and only on a person's command.
- **Private pages.** The text stays in memory with its tab, is never written
  and goes when the page is replaced or the tab closes.
- **Link focus from the keyboard** also needs links in document order. The
  boxes exist today, but not which of them belong together.

Selection depends on all rows of the table, find on the first three, and
VoiceOver on the roles. Text and order come first.

## Alternatives

- **Add the scale to the window record.** It would change every packet and
  its offsets for the sake of one message.
- **Spare bits of the policy byte.** Unknown bits there must be refused, and
  that check is worth more than one byte.
- **Several frames side by side for wide windows.** Each frame repeats the
  whole layout in a new process. It would keep a wide window sharp at twice
  the work or more. This is the likely next step if 1,024 points prove tight.
- **A higher pixel limit.** Ruled out. The limits bound what a hostile page
  can use.

## Limits

- Images are enlarged by repeating pixels, so a 1× picture looks blocky at 2×
  where it used to look soft.
- An odd frame width leaves less than one CSS pixel at the right edge, which
  shows the background.
- A gradient is sized by the layout width and the page's height, even if the
  root has its own margins or size.
- Copying a frame of up to 16 MiB still happens on the main thread, and full
  density makes such frames common.
