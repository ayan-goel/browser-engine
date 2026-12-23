# 084 · Delegated clicks in the compiled worker

**Test only · 2026-12-22 · M5, J01–J02, R03, R05, R08, S04**

Extend [ADR 080](080-offline-page.md) to exactly one more unchanged page
under [ADR 023](023-script.md). Compile it into the same development worker
with a fixed case name and silent status. Keep the reader disconnected.
No external input, asset loader, entitlement or runtime budget change.

## Source review

The MDN Learning Area contributors published
[Useful event target example](https://github.com/mdn/learning-area/blob/37f678711bf392b73884f9d383a3f3d22417c0c5/javascript/building-blocks/events/useful-eventtarget.html)
under [CC0 1.0 Universal](https://github.com/mdn/learning-area/blob/37f678711bf392b73884f9d383a3f3d22417c0c5/LICENSE).
Use revision `37f678711bf392b73884f9d383a3f3d22417c0c5` because the
later revision used for the form no longer contains this page.
The [1,257-byte HTML](../../crates/script/fixtures/mdn/useful-eventtarget.html)
and [shared license](../../crates/script/fixtures/mdn/LICENSE) match Git
blobs `7aaa604b50384337307bf72b89dd23c0dec4b5b8` and
`670154e3538863b2d9891fd5483160fbdfc89164`. Verify the
[SHA-256 pins](../../crates/script/fixtures/SHA256SUMS) before use. Updates
require fresh source and license review, new pins and both
[worker suites](../verification/script.md#mdn-event-delegation).

Lines 1–14 set metadata and tile dimensions with a float. Lines 15–34
wrap sixteen empty divs in one container. Lines 35–49 generate a random
RGB string and assign it to the click target from a single listener on
the container. No external references, asynchronous work or form actions.
The video example would require media loading and playback.

## Scope and tradeoffs

Keep the upstream listener and color calculation intact. A compiled
driver controls only the random samples for the clicks in this VM and
observes propagation before and after the page listener. A stop skips
subsequent invocations along the path, including outer ancestors.
Other listeners in the current invocation still run. Clear the stop flag
on dispatch exit so a later dispatch can reuse the event.

Limit selectors to one tag or ID made of ASCII letters. Permit one RGB
background on an otherwise empty inline style. Refuse unsupported
edits before replacing any other declarations. This avoids implementing
a general CSS declaration editor. The expected pixel rectangles follow
the existing block layout. Floats and general CSSOM support remain open.

## Horizontal floats

[ADR 183](183-float-flow.md) supersedes the original stacked tile
geometry. Four 76 px tiles fit exactly in the 304 px content box.
Keep the entire 320×1616 frame check and the unchanged event trace.
[Inert replay](../../crates/engine/src/styled/tests/floats/replay.rs)
can verify the geometry independently of the worker.

[ADR 208](208-dom-lists.md) supersedes the selector limit for compiled
fixtures. The original driver and pinned page remain unchanged.
