# Process isolation · 2026-12-21

## M4 offline process boundary

The integrated `make verify` target now requires the signed worker checks.
All 16 protocol tests, formatting and strict all-feature protocol Clippy
passed on Linux after integration.

### Fixture sandbox

**2026-12-21 · 0.6-protocol.3 · A03, S01–S03 · Partial S1–S3**

The [standalone check](../verification/renderer.md#signed-fixture-worker) builds a
development-only variant of the same fixture worker. An initial signed
command-line binary trapped before serving requests. The background bundle
with a distinct identity launched successfully. Entitlement inspection
initially produced a human-readable dictionary. Explicit XML output allowed
strict comparison of the signed values. [ADR 019](../decisions/019-fixture-ipc.md)
records the test-only entry point and remaining isolation limits.

On arm64 macOS 27.2.1 with Rust 1.88.0, `make -f tests/protocol.mk sandbox-test`
passed on the temporary source copy. Strict signature verification, plist
checks and the exact App Sandbox entitlement passed. Only libSystem linked
directly. Positive controls opened both synthetic files and connected to the
harness listener. The worker returned six permission denials for document
and profile read/write opens, loopback connect and listen. The signed build
laid out the two 24 px lines, rejected a stopped result, preserved that frame
on excessive nesting and rendered a fresh replacement. No personal files,
public hosts or profile contents were used.

Protocol tests passed 16/16 on that Mac in debug, both with default features
before adding the probe and with all features afterward. Linux x86_64
Rust 1.88.0 release passed 16/16. Strict all-target, all-feature protocol
Clippy passed on both hosts. Linux protocol formatting, the single-engine
guard and shell syntax passed. The native target refused Linux as expected.
The Mac source, test and manifest hashes matched the worktree. No full
workspace, native reader, distribution or peak usage checks here.

M4 stays open. Next, verify a production launcher, broker and shell recovery,
container isolation across documents, resource budgets and independent
security review. The development sandbox results do not authorize public
documents, scripting or distribution.

### Fixture worker

**2026-12-21 · 0.6-protocol.2 · A03, N01–N02, S01–S03 · Partial S1–S3**

The [worker](../../crates/protocol/src/bin/fixture-worker.rs) runs engine HTML,
CSS and styled flow on synthetic bytes. Fixed 10 px advances and a lookup
that always misses isolate wrapping from external fonts and resources.
One process, supervisor and I/O thread per pending tab cost more than a pool
but allow termination even during blocked pipe I/O. The supervisor waits up
to 5 ms between exit checks and wakes on cancellation. The 5 s ceiling
bounds stalled workers with ample headroom for debug fixture builds. See
[ADR 019](../decisions/019-fixture-ipc.md) for the authority boundary.

On Linux x86_64 Rust 1.88.0, a regression first accepted a 16,385-byte
request that displaced pending work. The harness now shares the codec's
limit check before replacement. All 16 locked offline [protocol tests](../verification/renderer.md#offline-fixture-ipc),
strict all-target protocol Clippy, protocol formatting and the single-engine
guard passed. The same text wrapped into two lines at 60 px and one at
320 px. Cancellation, nonzero exit after valid output, stale work, deadline,
launch, parse and layout failures left no eligible failed frame.

The portable harness assumes a trusted executable with no descendants holding
pipes. It blocks on finish and teardown, so it must run off the UI thread.
OS restrictions, resource measurements, shell recovery and the broker remain
unverified. Next, run a signed fixture worker against synthetic denials.
No workspace-wide or native tests in this slice.

### Fixture IPC v1

**2026-12-21 · 0.6-protocol.1 · A03, S01–S03 · Partial S2–S3**

The new workspace crate checks direction, identity and structure before
decoding a single message. [ADR 019](../decisions/019-fixture-ipc.md) records
the bounded binary format. Fixed buffers cost stack space and keep allocation
independent of claimed lengths. The fixture limits leave room for wrapping
and per-run geometry while excluding large documents and extreme CSS bounds.
No dependency outside the workspace was added.

Linux x86_64 Rust 1.88.0, locked offline [wire tests](../verification/renderer.md#offline-fixture-ipc)
passed 7/7 after the initial missing API. An independent request vector,
truncation at each byte, trailing output, stale IDs, invalid lengths, geometry
and malformed text were exercised. Strict protocol Clippy flagged an unbuffered
iterator for the single EOF probe. A one-byte read resolved it. Protocol
formatting, strict all-target Clippy and the single-engine guard passed.
Next, bind the checks to a real worker and exercise cancellation. No target
OS, process, whole-workspace or live integration evidence in this slice.
