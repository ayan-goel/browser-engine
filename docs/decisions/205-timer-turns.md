# 205 · Virtual timer turns

**Compiled fixtures only · 2026-12-23 · M5 · J01–J02, S03**

Extend the [offline worker](023-script.md) with repeating callbacks
and timer arguments. Keep the [existing queue](../../crates/script/src/tasks.js)
and the [two admission checks](034-job-admission.md). The only new
worker input is the fixed case name `timer-turns`. No session action,
real clock, OS timer, network access or reader integration is needed.

## One handle and one reservation

Both timer functions take a function, an optional safe integer delay
and trailing arguments. Pass the original values on every invocation
with the global object as receiver. Omitted or undefined delays default
to zero. Clamp negative delays to zero. Reject non-functions and other
delays with TypeError. If adding the delay to virtual time would lose
integer precision, throw RangeError before reserving a slot.

Assign increasing numeric handles in one VM. Both clear functions search
the live queue for an exact match. Clearing an unknown, spent or already
cancelled handle has no effect. Never transfer a handle between pages.
Repeated arguments can retain objects, including detached nodes, until
cancellation or VM disposal. The same heap ceiling applies.

## Dispatch

Advance virtual time to the earliest deadline. Release a timeout before
calling it as in [ADR 034](034-job-admission.md#timer-dispatch). Leave
a running interval at the head so cancellation can find it and both
guards still charge one slot. No new deadline can precede the current
instant. A callback that clears itself and registers another timer
therefore leaves a different entry at the head, even at delay zero.

On successful return, reinsert a surviving interval once at the current
instant plus its period, after existing ties. The callback can cancel at
the last representable instant. If the next deadline is unsafe, report
terminal timer failure before a checkpoint. Rounding or saturating could
turn a positive period into an accidental zero interval. A thrown
callback also ends the case without draining jobs.

Rearming before the callback would put the interval ahead of timers
registered by that callback. A chain of timeouts would free its slot
during the call and require a separate handle map for cancellation.
Keeping the same entry costs an ordered insertion for earlier deadlines.
A zero interval can delay future virtual instants, but each firing yields
to already queued peers at the same instant and to the job checkpoint.
The VM refuses turn 1,001 before invoking its callback.

The [portable checks](../verification/script.md#virtual-timer-turns) use
the unchanged task deadline and process watchdog. This decision does
not change the [internal job limitation](034-job-admission.md) or any
public gate. Reverting the queue and compiled case together requires
no wire or storage migration.
