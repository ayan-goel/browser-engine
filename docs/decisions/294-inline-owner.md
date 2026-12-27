# 294 · Stop the inline worker on owner loss

**Offline study · 2026-12-27 · M5 · J01–J03, S01–S03, V01–V04**

The [one-shot protocol](274-script-handoff.md) requires request EOF
before running any script. Watching that pipe for owner loss would
therefore stop every valid operation. The [measured owner](287-inline-usage.md)
can force termination while it lives, but cannot do so after it dies.

## Observation

Follow the [renderer watch](../../crates/isolator/src/resident.rs).
Record the original parent before readiness. Reject a missing or
already orphaned parent. While the worker is active, require the
same parent and an open reply reader. Use a nonblocking poll on the
existing output descriptor. A full pipe is still connected. Treat
a failed poll, hangup, error or invalid descriptor as loss.

Reuse the independent memory and deadline thread at its existing
nominal five-millisecond sampling interval. This adds a parent check
and a poll per sample without another thread. Before arming, refuse
a failed check as a launch failure. During the watch, exit directly
with status 19 on observed loss. Do not wait for the VM or a request
read to return. The existing wall deadline still applies. The picked
file reader keeps its original idle and operation behavior.

## Limits

A parent number checks continuity only. The study still needs an
authenticated sender on a reviewed launch path. Observations can
race with normal exit, an I/O error or the deadline. No termination
receipt or usage can reach a dead owner. This does not protect a
worker whose native code has been taken over.

The signed control closes only its reply reader after matching
identity and readiness. It holds the request writer open and sends
nothing. Require status 19 and silent diagnostics. An ordinary EOF
refusal, kill or deadline cannot satisfy the control. No public input,
new grant or change to the static trial.

See [verification](../verification/script.md#inline-worker-owner-loss)
and [evidence](../progress.md#inline-worker-owner-loss).

[ADR 295](295-inline-parent.md) proposes a separate worker copy constrained to its signed Rust test parent.
