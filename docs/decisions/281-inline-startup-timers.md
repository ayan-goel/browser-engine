# 281 · Inline startup timers

**Offline study · 2026-12-27 · M5 · J01–J03, R03, R08–R09, S01–S04, V01–V04**

Extend the [first-frame worker](275-inline-worker.md) for a page
that defers an initial update with a zero-delay timeout. Keep the
single opening and single frame. No new input channel or clock source.

## Ordering

Complete every script from the original snapshot and its microtasks.
Then use the [existing timer queue](205-timer-turns.md) with a fixed
elapsed time of zero. Each callback completes its own microtask
checkpoint before the next eligible timer. This includes nested
callbacks, equal deadlines and intervals until cancellation. Clear
operations keep their usual shared handle space. Negative delays
already clamp to zero.

A positive delay never becomes eligible. The VM and its remaining
callbacks retire before style resolution. Apply the original style
mask to the final DOM. Stop without publishing edits on a failed
turn or unhandled rejection. The VM still refuses the 1,001st firing.
Retain the shared admission count, per-task deadline, worker watchdog
and single-owner deadline.

## Alternatives and limits

Discarding all timers skipped initial updates. Advancing a virtual
clock to every deadline would also fire unrelated future reminders
or repeating tasks. Fixing the clock permits immediate updates without
a real-time event loop. This deliberately differs from browser paint
scheduling and nested timer clamping. A zero-delay interval that never
stops can exhaust the turn budget and withhold the frame.

The original later-timer control now uses one millisecond, and a
separate zero-delay control requires the deferred edit to appear.
No change to compiled fixtures, the picked-file worker, launch grants,
the first trial or public execution.

See [checks](../verification/script.md#inline-startup-timers) and
[progress](../progress.md#inline-startup-timers).

[ADR 282](282-document-ready.md) adds document readiness events before the one-shot timer phase.
