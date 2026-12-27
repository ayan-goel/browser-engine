# 277 · Inline script pipeline

**Offline synthetic responses · 2026-12-27 · M5 · F02, J01–J03, S01–S04, R08–R09, V01–V04**

Connect [response admission](272-inline-script-policy.md),
[one-shot delivery](274-script-handoff.md) and the
[reserved worker](275-inline-worker.md) in a test driver. Reuse the
[signed study](276-signed-inline-study.md) on Apple Silicon. The driver
accepts no external address, document, executable or policy.

## Two observations

Supply a fixed HTTP response and address to the broker. Test a refusal
before an offer exists. In four other cases let the actual response
policy select the style mask. Use that binding throughout the exchange.
A promise changes a class and a later script verifies the new class
before setting an inline color. Compare all RGBA bytes against the
expected uniform color, independently of HTML layout geometry.

The in-memory test calls the actual worker render function with the
serialized request and uses a synthetic success status. This checks
the complete parser, script, promise and paint path on Linux. It cannot
establish process confinement or reaping. A separate test starts the
actual executable. Require Linux to return no readiness and exit with
its sandbox refusal status before any document write.

## Process owner

On the Mac use only the earlier study's private signed executable after
its independent signature and entitlement checks. Build the numeric
launch fields from the offer. Give the child dedicated standard streams
and an empty environment. The test owner uses one I/O thread so the
main thread retains the process handle and an independent five-second
deadline for a blocked read or write. Bound each read by the expected
header and device dimensions. On failure, kill and reap only the owned
child. Accept no diagnostics, surplus frame bytes or abnormal exit.

Check cancellation before the send by closing the document after
readiness. The body must be withheld and the worker must refuse EOF.
Then close another generation after its complete reply. Even successful
exit must not release the stale pixels. Require a fresh working child
after both cases.

## Remaining gates

An external driver using only hardcoded style masks could leave the
real broker and receiver inconsistent. Keeping that independent driver
alongside this integrated check costs extra launches. Both are test
programs. The worker and browser binaries gain no test launch owner.
The test directory is private, but path selection is not proof of
atomic identity or descriptor provenance on a production path. Keep
public loading and execution disabled.

See [verification](../verification/script.md#inline-script-pipeline)
and [evidence](../progress.md#inline-script-pipeline).

[ADR 281](281-inline-startup-timers.md) admits callbacks due at virtual time zero before painting. Later deadlines still retire.

[ADR 286](286-inline-identity.md) checks the running worker before synthetic delivery. Production launch remains open.

[ADR 287](287-inline-usage.md) requires a measured terminal wait in the integrated process owner.

[ADR 288](288-inline-stop.md) adds cancellation checks during writes and a signed partial-transfer stop case.

[ADR 290](290-inline-destination.md) binds each operation to one host view lifetime through frame release.

[ADR 291](291-inline-pipes.md) limits the Rust driver’s worker and verifier to separate standard pipes.
