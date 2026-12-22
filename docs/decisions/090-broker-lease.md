# 090 · Signed broker Stop

**Test only · 2026-12-22 · M4 · A03, F03, N01–N02, S02–S03**

[ADR 086](086-production-launch.md#separate-reply-expiry-from-child-cleanup)
identified a lock held throughout the [signed exchange](058-broker-service.md).
Keep one serial Rust owner. Unlocking across the call would allow disposal
during a borrow, while a second XPC call can queue behind the first.
Use the [renderer signal](088-active-stop.md) in both broker builds.
The original tab, identity, serial, probe and payload checks still apply.

## One caller per exchange

Pass a new read-only FIFO with each admitted request. Only the client
holds the writer. Close it at completion or on Stop. A byte, error,
preclosed pipe, wrong mode or wrong type fails the control. This costs a
descriptor transfer and polling. FIFO type cannot prove who owns a pipe.
The test still assumes the pinned local peers and an unchanged bundle.

Use an absolute CLOCK_MONOTONIC deadline, strictly in the future and
at most five seconds ahead at admission. Share it with startup for the
first request and preserve the page driver's row deadlines. A synchronous
[callback](../../tests/broker-study/service/Lease.swift) reads the same
clock before Rust launch, during transfers and at reply acceptance.
This avoids translating Rust Instant to a different epoch. The existing
Rust cap remains an independent upper bound. Only the service has a
pointer to the callback context. Neither child nor XPC peer supplies code.
Recheck the lease before publishing and use the original deadline for
the response pipe, client comparison and wait. Expiry rules out a
successful Stop receipt too. Static validation, spawn and cleanup may
outlast the publication deadline.

## Evidence of active work

In the standalone study only, action 12 fetches a fixed image whose
synthetic child flushes the first two header bytes and cannot complete
the reply. Its five-second fallback exits unsuccessfully. The original
`stall.png` generates an immediate transport timeout and cannot show
concurrent cancellation. After a positive read and a subsequent
would-block, notify the pinned caller once with the generation and serial.
The [caller](../../tests/broker-study/client/StopProbe.swift) retires
that generation before closing the writer. Require observed EOF in Rust's
poll callback, `Cancelled` after [checked termination](087-broker-stop.md)
and an empty `stopped` receipt. Ordinary synthetic cancellation cannot
satisfy this check. Reject old deliveries and recover through an explicit
new generation on the original service. No child PID crosses XPC.

## Disposal

The [bridge](../../tests/broker-study/service/bridge.rs) preserves a
cleanup failure even when the failing wait consumed a terminal status.
Reject further work on that handle. Explicit close consumes ownership
exactly once and returns false on either prior or current cleanup
failure. Drop can retry but cannot report success. Require checked close
before [page accounting](069-page-resources.md) reads reaped totals.
A failed report returns five zeros. Never reopen the consumed session.
Stop without the partial-reply notice, expiry or a failed control pipe
also closes the session, even when cleanup succeeds. Only the held action
demonstrates recovery on the same service.

## Evidence

Both signed studies passed from a clean clone of `feb382b` on arm64
macOS 27.2.1. Serial 21 returned `stopped`, generation 5 stayed stale and
generation 6 loaded on the same service. The page study closed its broker
before reporting usage and kept its existing limits. The
[progress entry](../progress.md#signed-broker-stop) has the measurements.
The held action exists only in the standalone build, so the page run does
not exercise Stop during a broker reply. The pressure study was not rerun.

This verifies cooperative Stop during a partial reply. Abrupt signed
client exit, interrupted decoding, untrusted descriptor provenance,
production launch integrity and the [M4 gates](../gates.md#m4--static-browsing)
remain open. No network, permission, dependency or budget changes.
