# 151 · Bound the ordinary v4 Raster wait

**Controlled M4 · 2026-12-22 · A03, B13, N01–N02, S01–S04**

**Superseded in part.** [ADR 236](236-worker-contract.md#as-built) replaces
the ordinary launch with a held and confirmed one. Its wait and cleanup
rules below still apply, now in [PageWait.h](../../crates/platform-macos/Renderer/Launcher/PageWait.h).

Keep [two owners](128-bound-raster.md). The ordinary service has
exclusive wait rights. The opt-in build has an OS launch requirement.
Neither provides all the properties required for public input.

## Supported interfaces

Rechecked the public arm64 macOS 27.2 SDK on 27.2.1. Foundation's
[launch requirement](https://developer.apple.com/documentation/foundation/process/launchrequirement)
can bind a direct launch to the sealed identifier and CodeDirectory hash.
Foundation/NSTask.h documents SIGTERM for terminate and SIGINT for
interrupt. Both can be ignored. The termination callback reports a
reason and status. It does not supply the wait's resource sample.
The serial [bound service](128-bound-raster.md#termination-and-accounting)
can reject a cumulative high-water violation but cannot identify a
smaller child's peak after a larger one.

The public spawn.h and sys/spawn.h attributes have no corresponding
launch constraint for a direct wait4 owner. The SDK's libproc.h lists
audit-token signalling but labels its interfaces private. Do not use
them. NSTask provides no supported transfer of exclusive wait rights.
A PID, a process exit notification or WNOWAIT observation cannot stop
Foundation from reaping before a separate signal. Keep all direct
signals and waits out of that build. No additional task rights or
private functions. These findings are limited to the interfaces reviewed.

[A suspended child](133-owned-launch.md) does not reserve resume rights.
[Withholding bytes](142-release-handshake.md) depends on cooperation.
The [fork study](141-atomic-owner.md) cannot run Rust and Wasmi within
its async-signal-safe call set. Require supported atomic launch binding
and exclusive forced termination with terminal per-child accounting for
the same image before replacing either owner.

## Ordinary service

The original owner, PageSpawn.c,
retains the existing strict preflight, trusted unchanged bundle assumption,
close-by-default spawn and one serial waiter. Keep the sealed service's
wait separate. Require SIG_DFL and no SA_NOCLDWAIT before launching and
again before signalling. The process must have no competing wait, no
other SIGCHLD writer and no descendants of Raster. The disposition check
alone cannot establish those conditions. Darwin sigaction(2) describes
automatic reap. Per wait4(2), a positive matching terminal result also
supplies usage including any descendants.

Poll wait4 with WNOHANG. Failure, expiry or loss of the lease starts
one 250 ms cleanup allowance, as in [the broker](134-broker-reap.md).
Only a zero result authorizes one SIGKILL of this positive spawn result.
An exit after that check retains the PID until this owner reaps it.
An interrupt or nonterminal notification grants no signal. A foreign
result or lost wait rights disarm the number permanently. Require
successful signalling, caller EOF and terminal SIGKILL for Stopped.
A racing normal exit cannot satisfy Stop. Check both time fields before
conversion, positive user plus system CPU up to three seconds and
positive Darwin peak RSS up to 256 MiB. Only a timely clean exit with
a complete reply and live lease can publish bytes.

On invalid readings, lost ownership or cleanup overrun, return Unconfirmed
without a frame and retire the service. Only a still-outstanding wait at
the cutoff passes to [deferred cleanup](../../crates/platform-macos/Renderer/Launcher/PageService/main.swift).
Continue nonblocking waits without signals at 50 ms intervals instead of
holding the caller or abandoning the child. Invalidation defers voluntary
exit during that wait. A late result never reopens admission. A child that
never terminates can retain a retired service. Neither the nominal 500 µs
synchronous polling interval nor the grace guarantees OS scheduling,
preempts synchronous launch or extends the original publication deadline.

## Paint control

Only the separate ad hoc test pair enables the [v4 checkpoint](../../crates/isolator/src/checkpoint.rs).
Use operation 32 on document 32, tab 1, mode 8 in the ordinary import-free
guest. Keep the [two partial fills](071-paint-checkpoint.md) on a white
320 × 240 surface, same offset, growing opaque prefix and complete white
suffix. The v4 guest uses a separate first fuel pause. No probe in the
ordinary embedded build, no altered guest, no new descriptor or XPC method.

The test renderer ignores SIGTERM after observing paint, checks peak RSS,
writes a fixed eight-byte tag and two little-endian counts to its reply
pipe and holds the suspended invocation for 1.5 s within the existing
watchdog. It cannot send a frame. Only the test launcher consumes this
prefix and delays its sole progress notice until both partial counts
pass. An ordinary input-delivery notice cannot prove paint. The signed
witness checks both explicit Stop and abrupt exit of the sole lease
writer. It stays connected to check the receipt. This isolates the EOF
path from XPC peer death. It does not prove behavior after a killed
launcher or the loss of the entire XPC client.

For ordinary ownership require confirmed Stop and exact recovery on a
fresh child under the same service. For Foundation require Unconfirmed
and refusal of the next call. No claim about uninterrupted paint,
decoder progress, loaded libraries, descendants or grant enforcement
beyond these fixtures. See [checks](../verification/renderer.md#raster-wait-ownership)
and [results](../progress.md#raster-wait-ownership).
