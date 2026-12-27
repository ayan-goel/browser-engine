# 287 · Account for the inline worker at exit

**Offline study · 2026-12-27 · M5 · J01–J03, S02–S03, V01–V04**

The [integrated driver](277-inline-pipeline.md) observes one worker per
document. The worker's own watchdog can miss a short-lived peak. Its
successful exit alone supplies no evidence of CPU or resident memory.
A cumulative reading for all children would also include the
[identity verifier](286-inline-identity.md).

## Terminal measurement

Reuse the broker's [wait boundary](../../crates/broker/src/ipc/launch/process/wait.rs)
in the Rust test driver. This couples the study to that source path,
but keeps one implementation of the platform units and checked time
conversion. It links no broker transport into the worker. Retain
exclusive wait rights and consult only the positive number of the
owned child. Require a terminal status on the same wait as the two
measurements. An interrupted wait still consumes wall time.

Retire the handle before checking the deadline or interpreting usage.
A consumed wait is final even if the counters are invalid. Losing
wait rights also disarms the handle. On other failures, signal only a
child whose wait still reports it running. Reap it before returning.

Count user and system microseconds together. Require positive CPU
and peak resident bytes within the worker's existing 60 CPU second
and 256 MiB bounds. Missing, zero or excess usage rejects the result.
The deadline remains five seconds for the whole exchange. The worker
still enforces its separate two-second limit. Require the original
status even for an expected refusal. The verifier has a separate
wait and must exit successfully. Its usage never substitutes for the
worker's.

## Limits

This is a terminal check in the integrated driver. It cannot stop an
allocation before it occurs, measure the whole process group or prove
cleanup after loss of the owner. The in-memory test and independent
Python driver remain separate controls. No browser launch, entitlement,
network path or change to the first trial.

See [verification](../verification/script.md#inline-worker-accounting)
and [results](../progress.md#inline-worker-accounting).

[ADR 291](291-inline-pipes.md) limits the Rust driver’s worker and verifier to separate standard pipes.

[ADR 294](294-inline-owner.md) adds a separate worker-side watch for loss of the parent or the reply reader.
