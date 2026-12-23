# 133 · Validate a suspended child under one wait owner

**Isolated study · 2026-12-22 · M4 · A03, S01–S04**

Keep both service owners unchanged. Dynamic validation, forced termination
and final per-child accounting worked together on one sandboxed arm64 Mac.
The owner can withhold its own resume and input. It cannot reserve the
right to resume. This leaves a gap against the launch requirement in
[ADR 104](104-launch-binding.md#a-check-by-the-launching-process).

## Which identity was checked

The [runner](../../tests/owned-launch/run.sh) signs two native tools
inside a private app. Both have the same new signing identifier and
different marker bytes. Verify each static signature against its exact
identifier and 20-byte CDHash. Compile both expectations into the parent
before signing it. This assumes a trusted build and parent. No path,
requirement or PID comes from a caller. Ad hoc signatures identify no
publisher. Verify the existing App Sandbox grants on the signed objects,
with inheritance added only on the tools.

Darwin's `posix_spawnattr_setflags(3)` describes
`POSIX_SPAWN_START_SUSPENDED` as stopping before user-space execution,
even before early dyld work. The [spawn](../../tests/owned-launch/spawn.c)
sets it with close-by-default, two private pipes, null stderr, an empty
environment and an empty signal mask. No input is queued. One operation
owns exactly one positive PID from successful spawn.

The [validator](../../tests/owned-launch/identity.c) asks the system host
for that PID with [SecCodeCopyGuestWithAttributes](https://developer.apple.com/documentation/security/seccodecopyguestwithattributes(_:_:_:_:)).
Use [SecCodeCheckValidity](https://developer.apple.com/documentation/security/seccodecheckvalidity(_:_:_:))
directly on this guest with both pins in one requirement. The public
SDK's Security/SecCode.h describes host-reported dynamic validity,
signature components needed for identity and protection against changes
to the source on disk. Converting the guest back to a static path loses
that assurance. This check covers neither arbitrary resources nor all
loaded libraries. Security/CSCommon.h documents `kSecCSNoNetworkAccess`
on dynamic code since macOS 11.3. It excludes online revocation and
notarization checks. The test targets macOS 14.0, matching the app.
Only 27.2.1 ran. A deployment target supplies no evidence of sandbox
behavior on other releases.

Require an empty, still-open output pipe after validation. Only success
on a positive control permits SIGCONT. The [child](../../tests/owned-launch/child.c)
writes its marker before reading the command and acknowledges after
installing its termination disposition. For B under A's pin and A under
a different role with the correct hash, require `errSecCSReqFailed`
from dynamic validation, no resume or input, owner SIGKILL, terminal
signal 9 and empty output through EOF. A lookup error, unexplained
signal or missing marker alone fails. These are fixed choices among
signed tools. No file replacement or adversarial interruption was tested.

## What exclusive ownership buys

The [parent](../../tests/owned-launch/owner.c) clears automatic reaping,
uses no other waiter and never signals after terminal wait or ECHILD.
Under ordinary Darwin child semantics the PID remains allocated until
reap even if the child dies. See `sigaction(2)` and `wait4(2)`. Each
terminal wait provides user plus system CPU and peak resident bytes for
that child, which has no descendants. No cumulative peak subtraction.
The [receipt checks](../../tests/owned-launch/receipts.py) enforce the
fixture ceilings after exit. This gives no live watchdog.

Unlike [Foundation Raster](128-bound-raster.md) and the
[broker experiment](131-bound-broker.md), this owner can safely request
SIGKILL for its pending child under those assumptions. Reuse their
250 ms SIGTERM allowance. A cooperative stop requires signal 15 within
it. A resistant stop needs a nonblocking wait still pending at or after
the cutoff, successful SIGKILL and signal 9. One five-second monotonic
acceptance budget covers spawn through EOF. Nominal 1 ms pauses limit
busy waiting at the cost of scheduling delay. Synchronous spawn and
Security calls cannot be preempted by the deadline. Allow one additional
second only for failed-test cleanup. Unconfirmed cleanup fails the run.
There is no guarantee of reap if the owner dies or the OS refuses cleanup.

## Why adoption stays blocked

Darwin `kill(2)` permits SIGCONT from other authorized senders under
its credential and ancestry rules, subject to additional policy.
Exclusive waiting gives no exclusive resume right. A permitted third
party could resume or interrupt the child during validation. No marker
can rule out earlier work in dyld or an initializer. Even a stable PID
survives an image change by `execve(2)`. The dynamic check concerns
one observation. It cannot enforce which code enters or stays attached
to a pipe. No third-party signals or unrelated processes were studied.

Retain the separate kernel-enforced [launch requirement](104-launch-binding.md)
on supported opt-in builds and the ordinary owners' existing constraints.
Do not add this study as a fallback. Require a supported atomic binding
together with exclusive termination, caller-loss handling, per-child
limits, descendant controls and real service evidence across enabled
OS versions before reconsidering adoption. The [gates](../gates.md#m4-and-m5--shared-isolation)
remain open. See [reproduction](../verification.md#suspended-child-study)
and [results](../progress.md#suspended-child-study).
