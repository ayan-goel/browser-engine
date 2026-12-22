# 111 · Check the broker ticket before reading either buffer

**Offline · 2026-12-22 · M4 · A03, N01–N02, S02–S03**

[ADR 109](109-isolation-matrix.md#what-still-blocks-activation) identified
two places that could copy a retired success. This change covers the Rust
[session entry point](../../crates/session/session.h) only. The [Swift owner](097-broker-service.md)
checks its own call before reading. Signed sender and ownership tests
remain separate from this C interface.

## Decision

Keep the [single owner and effect order](095-page-session.md#interface).
Validate the handles first. While effects wait, return SessionBusy even
for obsolete work, leaving the last effect available to copy. With an
empty queue, an accepted event ends that copy lifetime. A receipt outside
the current broker call then does nothing, even if its payload is malformed.
The caller still owes readable storage for every nonnull range.

Use the [load](../../crates/session/src/load.rs) as the single source of
ticket identity. An open takes operation one on that document. A fetch
must match [the pending resource](../../crates/session/src/gather.rs)
and its sequence. A scan or raster owns no broker call. Launcher numbers
can equal broker numbers, so matching the document and a numeric operation
alone would let a duplicate through during discovery.

Check this before URL parsing, body copying or any allocation. Check again
when the load applies the result, since Rust events can arrive without
going through C. The second check costs a stage match and integer comparisons.
A second ticket cache in the adapter would have to follow every refusal,
replacement and cancellation. Keep [policy validation](101-session-v4.md)
and normal failure handling for a current receipt. The final raster check
still guards publication of address, history and frame together.

## Evidence boundary

The [portable checks](../verification/shell.md#broker-receipt-freshness)
use valid synthetic buffers and count Rust allocations inside the call.
They exercise the coordinator without a privileged service. They cannot
measure earlier Swift copies, authenticate a sender or close S2.
