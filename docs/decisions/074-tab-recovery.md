# 074 · Signed tab recovery

**Test only · 2026-12-22 · M2 · B5, B13, A01–A03, N01–N02**

[ADR 057](057-host-recovery.md) observes helper exits separately from
[ADR 063](063-controlled-page.md)'s isolated pixels. Join the two lifecycle
events on a real offscreen reader. Leave the measured second tab and its
broker receipts intact. Run a separate third fixture identity after the
[paint controls](071-paint-checkpoint.md). No broker request, public
document or application profile is involved in the extra operations.

## Reader ownership

Use the bundled color page at a fixed 1,024 point width and unit zoom.
The same fixture bytes supply the signed request. The reader owns the
actual fixture address, scene, scroll and two history stacks. Only in
`PAGE_STUDY`, attach one [reload](../../tests/page-study/TabReload.swift)
to its dispatched Rust job. Hold that job outside the ordinary queue.
Prepare the trusted local document off-main only after successful signed
rendering. Require the exact reply including IDs, hits and every pixel.
Present the worker's RGBA in the same reader view on main-actor delivery.
Do not substitute the reference or a locally painted frame after loss.

This costs a second layout of trusted bytes. It avoids inventing a second
history implementation or giving the ordinary bridge an external document
API. A fixed raster cannot demonstrate dynamic viewport reflow, live
navigation or interactive remote content. [Native queue](051-native-navigation.md)
and unclean-exit checks remain separate.

## Stable comparison viewport

The loading line temporarily shortens the page. Focusing the last link
can reach that shorter viewport's scroll limit. Once the line disappears,
the reader clamps the offset to the new bottom. Exercise layout while
loading, then lay out again and require the original content height before
taking each baseline. This preserves exact comparisons without a timing
delay or scroll tolerance. See the [observed transition](../progress.md#signed-scene-stability).

## Exit and interruption

Use only scalar operation numbers on the signed connection. Derive each
[request and reference](../../tests/page-study/TabRaster.swift) independently
from sealed resources with fresh document and request IDs on tab 3.
Apply the existing pins, per-spawn verification, limits, denial checks
and bounded reply pipes. Require a new PID each time.

- Stop 34 after preparation and hold its signed result. Deliver 35 before
  attempting the late success. Require unchanged generation and image.
- At 36 the tool finishes the fixed render and access checks, then exits
  73 before writing. Only that
  status at wait4, empty stdout through EOF and valid usage can report this
  loss. Deliver the unprepared job through Rust's ticket check.
- Explicit Reload requests 37. Its child exits normally after painting.
  No renderer stays alive during idle. Retire the signed launcher that
  supplied those pixels and require its XPC interruption before reporting
  idle loss against the exact committed job. No PID comes from a caller.
- Only the next explicit Reload opens a separately pinned copy of the
  launcher. That identity accepts only 38 after handshake. Reusing the
  interrupted service name risks the [observed relaunch delay](049-launch-study.md).
  A second signed bundle costs space but preserves the five-second cold
  deadline. This does not test restarting the same launchd identity.

The harness trusts the immutable local signed build. These operations
do not count toward [page accounting](069-page-resources.md) and establish
no production crash handling, authority expansion or public isolation.

[ADR 306](306-signed-restart.md) exercises a fresh launch of the same
offline app and services after child loss and two unclean host exits.

[ADR 310](310-tab-resize-order.md) settles the previous notice layout
before the returning page can receive an autoresize event.
