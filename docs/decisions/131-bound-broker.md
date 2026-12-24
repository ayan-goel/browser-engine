# 131 · Broker launch binding and forced termination

**Isolated study · 2026-12-22 · M4 · A03, S01–S04**

Retain the [packaged owner](097-broker-service.md#packaged-service).
[ADR 104](104-launch-binding.md) supplies an OS launch requirement for
Foundation on macOS 14.4+. It leaves a separate problem for the broker.
The [Rust guard](087-broker-stop.md#wait-ownership) owns the right to
both signal and reap. Under normal wait semantics, an exited child keeps
its PID until that guard reaps it. Foundation reaps independently.

The public macOS 27.2 SDK's Foundation/NSTask.h and Apple's
[terminate documentation](https://developer.apple.com/documentation/foundation/process/terminate())
specify SIGTERM, which a child may ignore. The API has no corresponding
SIGKILL method. Checking `isRunning` then calling `kill` leaves a race
with Foundation's reap. Locking a callback cannot prevent that reap.
A second wait owner would also race. The SDK's `libproc.h` describes
its process interfaces as private. Do not use them or an undocumented
spawn attribute. A watchdog in the tool cannot force a suspended tool
to run. Do not install a Process-to-Rust bridge on these assumptions.

## Signed experiment

Compile the packaged [listener](../../crates/platform-macos/Broker/Service/BrokerService.swift),
[lease](../../crates/platform-macos/Broker/Service/Lease.swift), XPC channel
and pipes with a [single-slot owner](../../tests/broker-binding/service/Owner.swift)
in place of the Rust ABI. Retain the client UUID and identifier check,
service pin and child role. Use [BoundHelper](../../crates/platform-macos/Renderer/Launcher/BoundHelper.swift)
for strict offline validation and a launch requirement combining
the identifier and the same parent-sealed CDHash. A failed check has no
other launch path. This costs a separate test build and a fixed reference
packet. Only one tab, three numbered opens and one fixed stalled image
are eligible. No general URL, reply decoder or policy choice exists here.

The [study owner](../../tests/broker-binding/service/Tool.swift) gives
Foundation the only wait right. Check an inheritable marker before sending
a request. Compare every byte with a fixed wire 3 response. Use a private
pipe for each direction, nonblocking parent I/O and the caller's original
deadline. Normal close requires exit zero and EOF. After an incomplete
reply and Stop, call `terminate()` only on the Process object. The
cooperative control requires confirmed SIGTERM and EOF within the
250 ms cleanup allowance. Only the study accepts this disposition.
After Stop, keep the request pipe open until the child is gone.

The [second build](../../tests/broker-binding/resistant.c) ignores SIGTERM.
Require a pending wait and a running task at 250 ms. Keep the slot and
observe the fixture's own five-second failure separately, allowing at
most six additional seconds for the callback. Require exit 1 and EOF.
Even this known terminal result must fail release and prevent replacement.
A service crash, missing reply or timed-out XPC call fails the experiment.
The extra observation is specific to this self-limiting fixture and would
be unsuitable for a real release path.

## Remaining boundary

The [Mac run](../progress.md#bound-broker-study) shows why a successful
cooperative Stop cannot qualify this owner. Preserve the existing
[descriptor and launch rules](082-broker-stdio.md). The ordinary path
still assumes a trusted unchanged bundle. A supported launch constraint
and a sole owner that can force termination without risking PID reuse
must coexist across the enabled OS range. Repeat on that design with
the real pool, blocked writes, expiry, caller loss, access denials and
accounting. Ad hoc seals establish no publisher. No [activation](092-page-path.md#activation),
network privilege or distribution change.

## After the worker contract

[ADR 236](236-worker-contract.md) chose the parent's check over this launch
requirement for the product. This study stays because it tests the other
option. It shows that Foundation refuses a wrong image but cannot force a
stop, which is why that option was not chosen. Reopen the choice if Apple
adds a forced stop.

The broker child now leaves when its request pipe closes, since only the loss
of its parent should close it. The study used to close that pipe at the same
moment as it asked for SIGTERM, which hid whether the child had ignored the
signal. It now holds the pipe like the Rust owner. Its assertions did not change.

| Case here | Cover on the product's launch |
| --- | --- |
| Wrong role and wrong hash refused | [Verified launch study](../verification.md#verified-launch-study), wrong identifier and wrong hash |
| Exact page and clean release | [Broker owner suite](../verification/network.md#signed-rust-broker-owner) |
| Stop during a partial reply, then recovery | Broker owner suite, and `resist` in the study |
| Child that ignores SIGTERM | `resist` ends it with SIGKILL and frees the slot. Here it can only block replacement. |
| Failed release blocks a replacement | Broker owner suite, failed exit |
| No inherited writer, empty environment and null stderr | [Rust child checks](../verification/network.md#controlled-broker-descriptors) |
| Kernel launch requirement, Foundation as sole waiter | None. The product does not use them. |
