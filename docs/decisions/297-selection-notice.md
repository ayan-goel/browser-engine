# 297 · Settle the selected tab's notice above its page

**M2 · 2026-12-27 · D01, B5, B13, N01–N02, S02, V01**

The [signed recovery check](057-host-recovery.md) found a lost notice
when a loading worker exited in the background. Closing the foreground
tab brought back the correct document and error. The notice held the
correct text, had no hidden ancestor and had an active 44 pt height
constraint. Its actual height was zero. Neither the notice nor its
parent requested layout. Asking the window to finish pending layout
left that geometry unchanged.

## Selection boundary

Selecting a tab attaches its page, sizes it, presents its snapshot
and restores focus. Sizing can itself present a frame. After selection
finishes, compare the notice height with its own active constraint.
Only on mismatch mark the notice and its parent for layout. Settle the
shared subtree once so the retained page starts below the notice.
Do not force layout from the resize callback or every scroll event.

Marking only the parent while setting the constraint failed during
repeated recovery. Waiting a fixed time would depend on scheduling.
Accept the cost of one conditional layout on tab selection. Keep
the visibility test, manual recovery and original geometry checks.

## Design and evidence

Retain the chosen [Galley direction](245-design-directions.md) and
its [trusted rows](246-galley.md#trusted-rows), including the failure
and stopped references. The compact view still uses the full width
below its address row. No new visual treatment, button or animation.
The [notice](../../crates/platform-macos/ReaderNotice.swift) owns the
layout check and the window's notice accessors.

See [reproduction](../verification/shell.md#signed-fixture-loss-and-recovery)
and [results](../progress.md#selected-tab-notice).

[Compact captures](../progress.md#recovery-notice-captures) show both signed recovery cases after selection.

[ADR 310](310-tab-resize-order.md) settles the previous notice layout
before the returning page can receive an autoresize event.
