# 087 · Controlled broker stop and cleanup

**Offline M4 · 2026-12-22 · A03, F03, N01–N02, S02–S03**

Implement the Rust portion of [ADR 086](086-production-launch.md#separate-reply-expiry-from-child-cleanup).
Replace the scoped I/O thread from [ADR 042](042-broker-ipc.md) and the
blocking wait in [ADR 082](082-broker-stdio.md). Retain the launch actions,
exclusive wait rights, no descendants assumption and [v2 wire](047-broker-receipts.md).
No new control channel, child argument, package or privilege.

## Reply lifetime

A failed kill could leave the scope waiting for a blocked thread. Even a
successful kill cannot close an unrelated holder's pipe. Detaching that
thread would lose control of the streams. Instead the same off-main
[owner](../../crates/broker/src/ipc/worker.rs) performs every transfer.
Set nonblocking mode only on the parent ends before spawn. Use public
poll on would-block, checking Stop on each pass and after decoding.
The nominal five-millisecond polling interval trades periodic wakes
for a bounded interval between checks without a third descriptor.

Start one five-second monotonic budget at Rust navigation or fetch entry,
including pool admission and launch for navigation. An observed Stop wins
over expiry. Expiry includes equality. Neither permits a buffered reply.
The budget limits acceptance. It cannot preempt a synchronous spawn,
guarantee scheduling latency or include earlier XPC work. Check the
foreground generation again before committing a delivery.

## Wait ownership

[ADR 134](134-broker-reap.md) replaces the status-only wait below with
a matching wait4 and checked usage. It retains the same wait owner.

Remove the worker and base before cleanup. Keep both streams until the
first termination attempt returns to avoid provoking a broken pipe on a
normal close. Release both even on failure. The [process owner](../../crates/broker/src/ipc/launch/process.rs)
checks waitpid with WNOHANG before signalling. Only a matching terminal
wait confirms cleanup. Accept zero exit or SIGKILL after our successful
signal. Report a different terminal status even though capacity is now
safe to release. An interrupted wait can resume. ECHILD permanently
disarms the PID because its identity is no longer assured.

Allow each cleanup attempt 250 ms of polling with nominal 1 ms pauses.
This separate, local grace period accommodates delayed exit without
granting another reply window or blocking indefinitely. It is a design
choice for synthetic children, with no real-time guarantee. Preserve the
triggering error inside a local cleanup failure. Never send this error
to the child or omit it as a missing resource.

A failed wait or signal keeps the retired owner and reservation. Close
or explicit replacement may finish cleanup before another launch.
Repeated failure on client drop transfers ownership to the
[pool](../../crates/broker/src/pool.rs) until pool destruction. This can
exhaust capacity. Returning an unverified slot would defeat both limits.
At standalone tab or pool destruction the process guard makes a final
bounded attempt and reports failure to stderr without input or PID.
A persistent OS failure can therefore outlast the final owner. Require
explicit close for checked results. No claim of eventual reap on OS failure.

## Remaining work

The original [service](058-broker-service.md) serialized invalidation
with exchange and created a call-local flag. [ADR 090](090-broker-lease.md)
adds the shared client deadline, independent Stop signal, checked close
and same-service recovery. Abrupt signed caller loss remains unverified.
Production identity, launch integrity, descendant restrictions and [M4](../gates.md#m4--static-browsing)
remain open. No live transport or change to [ADR 036](036-broker-authority.md).
