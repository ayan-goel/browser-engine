# 142 · Release one synthetic page after child admission

**Isolated study · 2026-12-22 · M4 · A03, S01–S04**

[ADR 133](133-owned-launch.md) shows why a sole waiter cannot reserve
the right to resume a suspended tool. Test a narrower property. Let
our own cooperating helper enter immediately and measure exactly when
it first attempts a page read. The parent can keep data out of a pipe
even after the helper starts. This adds round trips and cannot satisfy
the [kernel launch requirement](104-launch-binding.md).

## Trust and inputs

The [runner](../../tests/owned-admission/run.sh) compiles one arm64
helper in a private app with a fresh signing identifier. Verify the
helper's identifier and 20-byte CodeDirectory hash, then compile both
pins and its path into the ad hoc signed parent. Check strict signatures,
App Sandbox alone on the parent and only inheritance added on the child.
Assume a trusted build, unchanged bundle and no descendants.

The [owner](../../tests/owned-admission/owner.c) starts only that tool.
It inherits the root working directory and receives fixed argv, an empty
environment, control on stdin, observations on stdout, write-only null
stderr and the page pipe on fd 3. Use close-by-default. Nothing is queued.
Each trial gets fresh pipes and one child. No caller supplies a PID,
role, deadline, operation, command or payload.

## Order of release

1. The [helper](../../tests/owned-admission/child.c) reports entry and
   a fresh 16-byte challenge from Darwin `arc4random_buf`. One control
   ends here with no validation or input. For every other case, the
   [parent](../../tests/owned-admission/exchange.c) uses the existing
   [dynamic verifier](../../tests/owned-launch/identity.c) on its own
   unreaped PID with offline Security framework checks. Require both
   pins together. Wrong role or wrong hash must independently produce
   `errSecCSReqFailed`. Lookup failure earns no receipt.
2. Only a match permits the parent to assign a rising operation and
   absolute monotonic cutoff. The [one-use grant](../../tests/owned-admission/gate.h)
   repeats both and the child challenge under a fixed version tag.
   Compare all 40 bytes in the same native ABI. A nonce distinguishes
   sessions. It conveys no signing identity, secrecy or proof of origin.
   Authority depends on trusted, exclusive pipe endpoints.
3. The child acknowledges one exact, timely grant. It still makes no
   page read. A final yes and immediate control EOF are required so
   a repeated grant cannot trail a valid prefix. Revocation, expiry or
   extra bytes end the trial without retry. The normal path checks the
   dynamic pins again before yes. The child spends approval once and
   reports its read count before calling the sole page read site.
4. Only that acknowledgement with zero calls lets the parent generate
   a one-byte synthetic payload with system randomness. Require one
   write, one read and an exact echo, all within budget. Never log the
   challenge or payload. Counting calls as well as bytes distinguishes
   a read attempt from a successful transfer. A blocked read before an
   expected event would fail the deadline.

Use five seconds from before spawn through output EOF and terminal wait.
Use 250 ms for the deliberately late grant and withheld final decision
to leave room for a refusal inside the outer budget. The late control
sends only expired metadata. Poll nominally every millisecond. Synchronous
spawn and Security calls can overrun and fail acceptance. They cannot
be preempted by these checks.

As in [ADR 134](134-broker-reap.md), disable automatic reap and use one
positive-PID waiter through terminal status, CPU and Darwin peak bytes.
Disarm on loss of wait rights. An overdue pending child permits SIGKILL
and one further second for failed-run cleanup only. Never advance on
uncertain cleanup. Post-exit ceilings supply no live watchdog.

## What remains open

Entry, loader work and initialization already preceded validation. A
point-in-time dynamic check cannot bind future execution or guarantee
which image continues to hold a pipe. Arbitrary code could ignore the
protocol or invent observations. A valid exchange cannot authenticate
arbitrary code, prove publisher identity or demonstrate what happened
before entry. No outside process participated. Revocation ends at final
approval and does not retract bytes already delivered.

Keep [Foundation Raster](128-bound-raster.md), the [broker study](131-bound-broker.md)
and both ordinary service owners unchanged. Keep atomic binding, caller
loss, descendant controls, live limits and cross-version service evidence
open. No activation or distribution change. See the
[procedure](../verification.md#cooperative-release-study) and
[observations](../progress.md#cooperative-release-study).
