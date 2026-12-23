# 141 · Bind one image and fork a fixed worker

**Isolated study · 2026-12-22 · M4 · A03, S01–S04**

**Yes for fixed work in a copy of a trusted image.** Use one constrained
executable launch and one fork. The kernel applies the launch requirement
to the owner. The worker continues in the copied image without a second
executable lookup. The owner can forcibly stop that worker and obtain its
status and usage together. **No direct replacement for either service**
follows. The worker has no independent launch check and the outer process
still depends on Foundation.

## Public interfaces reviewed

Checked the macOS 27.2 SDK on arm64. Apple's
[LightweightCodeRequirements overview](https://developer.apple.com/documentation/lightweightcoderequirements)
assigns enforcement to the kernel. The framework's macOS Swift interface
adds [launchRequirement](https://developer.apple.com/documentation/foundation/process/launchrequirement)
to Process from macOS 14.4. The SDK's Foundation/NSTask.h exposes a PID,
termination reason and status. Its terminate method sends SIGTERM.
The public spawn.h and sys/spawn.h supply no corresponding launch
requirement setter for a direct wait4 owner. No supported operation
found in these interfaces lets the parent both bind a new executable
and take exclusive forced termination and terminal usage for that
same Foundation child.

An EVFILT_PROC subscription in sys/event.h can report exit. It supplies
no operation to signal through the subscription. WNOWAIT in sys/wait.h
leaves a reported child waitable but does not exclude another waiter.
Neither closes the gap between observing a PID and signalling it after
Foundation may have reaped it. Keep the [broker restriction](131-bound-broker.md)
and [Raster accounting restriction](128-bound-raster.md).

## One executable boundary

The [driver](../../tests/atomic-owner/main.swift) uses
[BoundHelper](../../crates/platform-macos/Renderer/Launcher/BoundHelper.swift)
for strict offline validation and the identical role and CDHash at launch.
Require explicit static requirement failures for each wrong pin. The
[earlier substitution test](104-launch-binding.md#observed-launch-refusal-on-apple-silicon)
remains separate. Never credit a thrown error, unexpected signal, missing
byte or timeout as proof of kernel refusal in this run. There is no retry.

Darwin fork(2) specifies a copy of the parent, separate PID, copied
descriptors and reset resource use. The [C owner](../../tests/atomic-owner/owner.c)
forks once. No executable path is resolved after fork. Unlike
[checking a suspended process](133-owned-launch.md), this design needs
no window in which an outside sender must refrain from resuming the
worker. Its identity relies on the checked image, trusted startup and
fixed control flow. A pipe byte only reports progress.

The fork(2) caveat limits what this buys. Follow the async-signal-safe
list in sigaction(2). The [worker](../../tests/atomic-owner/worker.c)
uses only close, signal, alarm, write, pause and _exit. The
[build](../../tests/atomic-owner/run.sh) checks its object imports. That
check catches unexpected direct calls, including compiler additions.
It cannot establish safety of startup, library internals or arbitrary
indirect calls. The owner passes only a mode and pipe descriptors.
The worker closes the owner's three standard streams and the tile
reader before emitting rows. The fork still copies address space and
descriptor references. A fresh owner with no prior work limits exposure
at the cost of another process per operation.

## Two wait relationships

Foundation alone waits for the owner. The owner restores ordinary SIGCHLD
handling without SA_NOCLDWAIT and alone waits for the positive fork result.
Require wait4 with WNOHANG to report pending immediately before each
signal. Under these assumptions a racing exit retains the child's PID
until reap. A terminal wait, ECHILD or unexpected result disarms the
number. An interrupt never permits a signal. See sigaction(2), kill(2)
and wait4(2), which refers to wait(2) in this SDK.

Check a full eight-row tile or four rows followed by a live, empty
lease. For partial work the driver closes the lease on receiving the
checkpoint. Require SIGTERM within 250 ms or, for the resistant case,
a pending wait begun at or beyond 250 ms followed by successful SIGKILL
and terminal signal 9. This uses the [earlier grace period](133-owned-launch.md#what-exclusive-ownership-buys).
Keep [immediate broker Stop](134-broker-reap.md) unchanged. Require EOF
on the inner output and on the owner's receipt after normal owner exit.
Each terminal wait supplies user plus system CPU and maximum resident
bytes per getrusage(2). This worker has no children whose usage could
be folded into the wait.

The driver bounds acceptance to five seconds from before preflight.
The owner also limits local work to five seconds from entry. Nominal
1 ms sleeps trade a little latency for fewer nonblocking checks.
The child arms a five-second alarm in case the owner dies. Extra
one-second waits after failure only aid cleanup. Scheduling delays,
a stalled launch or a stopped process can defeat timely cleanup.
No signal or alarm guarantees a reap after owner loss.

## Why the services stay unchanged

An owner hang still leaves the driver without safe forced termination
of the owner. The receipt excludes owner costs and gives no live limit.
The ad hoc driver is trusted. No publisher, loaded-library integrity,
complete descriptor exclusion, sandbox denials, storage isolation or
resistance to compromised native code follows from the pin. A later
exec would reintroduce an uncontrolled image transition. The fixed
worker never does one.

The real workloads use allocation and runtime facilities outside the
reviewed safe calls. Executing a fresh tool to initialize those facilities
would need its own supported binding. Require an independent design for
that boundary, owner failure and live accounting across enabled OS
versions before adoption. No new authority or change to
[the gates](../gates.md#m4-and-m5--shared-isolation).
See [reproduction](../verification.md#single-use-owner-study) and
[observations](../progress.md#single-use-owner-study).
