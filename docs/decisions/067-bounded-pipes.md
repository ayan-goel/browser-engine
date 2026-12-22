# 067 · Keep renderer payloads out of XPC archives

**Test build · 2026-12-22 · A03, S01–S03**

[ADR 062](062-renderer-requests.md) accepts only three signed packets
but the original method asked Foundation to allocate their Data before
the receiver could decide how many bytes to admit. Use a scalar length
and a single read end instead. Keep the signed connection, operation
number, expected mode and comparison bytes independent of the pipe.

The sender owns the only writer. Queue its work before handing over the
read end to avoid blocking on a full kernel buffer before XPC dispatch.
Keep at most two outstanding writes per process. Reject when full.
Nonblocking I/O lets either side abandon a stalled peer under a deadline.
Only a zero-length reply can omit a descriptor. Check length, read mode
and pipe type before allocating the receive buffer. Read through EOF
including one surplus-byte check. A valid prefix cannot authorize another
message. In the signed study a request must also match the sealed reference
length and content. Keep the original end-to-end deadlines.

This adds descriptors, scheduling and copies. A FIFO type check alone
cannot prove who created it. Authentication still depends on the signed
build and [peer checks](050-launch-identity.md). XPC still processes
control metadata. This choice establishes no general protection against
compromised native peers and adds no production or network authority.

## Broker transfer

Revision 0.30 applies the same transfer to the broker reply. Require
the serial, tab, document and sender to match before reading the pipe.
Check the URL and body counts separately before adding them and reading
the two fields from a single pipe. This keeps only one writer per
exchange. Errors require zero lengths and no descriptor. The original
broker child protocol and the no-network sandbox stay unchanged.
