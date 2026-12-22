# 060 · One receipt chain through the final frame

**M4 controlled host · 2026-12-22 · A03, B06–B09, F02, N01–N02, S02**

Extend [ADR 047](047-broker-receipts.md). The process test used to check
a redirect at the broker and then supply the packet to a raster comparison
under a different set of test IDs. That proved pixel parity but could not
detect a lost generation or address between the two processes.

Keep the [delivery type](../../crates/resources/src/lib.rs) with the shared
URL and media types. Re-export it from the broker to preserve the wire API.
The host can now check the receipt without pulling the broker driver or
TLS into the renderer. The type itself is data. Only the verified private
channel establishes its sender.

The [document load](../../crates/protocol/src/document.rs) accepts the
controlled HTTPS origin only. Derive current tab and document from the
trusted caller. Check them and the expected role and sequence on every
success. A matched missing response consumes its resource slot too.
The serial driver must abandon the entire load on terminal failures.
Hold the final document URL privately. A stylesheet or image redirect
cannot replace it. Broker serials and renderer request numbers are
separate within the same document. Scans use renderer requests one and
two, the final frame uses three.

One fresh raster worker returns a complete validated frame before the
prepared result exists. The owner must compare its current operation on
delivery. Consume address and frame together or discard both. This costs
a retained frame until delivery and does not preempt a running raster.
The driver still uses trusted paths and synthetic processes. No network
authority, general XPC transport, history mutation or shell input follows.

## Recoverable replies

The [serial process driver](../../crates/protocol/examples/isolated-check/delivery.rs)
previously omitted only a missing image. A bad stylesheet media type
could lose the entire document. For each discovered reference, compare
the expected tab, document and next sequence with the private channel
before dispatch. The reply validator also checks the role and identity.
This keeps even a bodyless failure bound to the correct reference without
adding a second wire format.

Only matched HTTP status, policy, certificate and transport failures
may omit that reference and advance to the next one. Never substitute
bytes or retry. A denial can come from the host before transmission.
It spends an attempt but need not advance the pipe. Abandon that assembly
on denial rather than guessing which name the next reply describes.
Timeout, cancellation, stale replies, protocol errors and resource limits
still prevent publication. The fixed signed XPC script retains its one
exact 404 control.

## External launcher

Revision 0.25 separates the pending operation from the supervised pipe
transport so the same receiver can validate a signed launcher reply.
Avoid re-encoding a frame on the native pipe path where the supervisor
has already validated it. This requires both callers to supply independent
evidence of sender identity and exit. Neither a byte slice nor a successful
decode proves those properties.
