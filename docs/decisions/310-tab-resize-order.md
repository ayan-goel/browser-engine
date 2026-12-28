# 310 · Finish outgoing layout before attaching a retained tab

**2026-12-28 · M2 · B01–B03, B5, B13, D01, V01**

During [signed recovery](074-tab-recovery.md), the foreground tab
finished loading just before closing. Its 28-point loading notice
had disappeared logically, but AppKit still owed the viewport that
height. The returning page retained a 596-point frame. Attaching it
before the pending layout let the autoresizing mask add 28 points
to that frame. At 624 points, the reader clamped the bottom scroll
from 618.63147 to 590.63147. Setting the correct frame afterward
could not recover the position.

## Order

After selecting the incoming tab, resolve the existing chrome and
viewport constraints while the viewport has no page attached. Then
attach its page and text, set its frame to those bounds and present
the snapshot. Keep the [selected notice check](297-selection-notice.md)
for the incoming tab. There is no delay, saved-offset override or
change to how the reader handles a genuine window resize.

Restoring the old offset afterward would add a second scroll event
and could undo a legitimate clamp. Waiting in the test would leave
the same issue when a person closed the foreground tab quickly.
Changing the order costs no additional layout pass. Keep the
[Galley design](246-galley.md) and existing dimensions.

The [signed check](../../tests/page-study/TabRecovery.swift) now lays
out the sibling's pending state explicitly. The host still compares
the exact scroll, frame, geometry, focus and displayed pixels for
both failures and both manual recoveries. See
[verification](../verification/shell.md#signed-tab-recovery) and
[progress](../progress.md#tab-switch-scroll-stability).
