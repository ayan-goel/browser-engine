# 037 · Single-hop broker I/O

**Offline M4 component · 2026-12-21 · F01–F04, N02, S01–S03**

Keep the [driver](../../crates/broker/src/driver.rs) in a separate Rust
library. Inject trusted in-memory I/O for controlled tickets. A single
blocking call per hop makes channel ownership explicit. It also serializes
the caller and cannot drive concurrent loads or run on the UI thread.
Do not link it to the shell or give it an entitlement. [ADR 036](036-broker-authority.md)
still blocks real requests.

Use a connected UDP channel to a numeric fixture resolver. Send A and
AAAA serially to avoid matching out-of-order replies in another parser.
Check the source address and port, and read one byte beyond the parser
limit to detect oversized packets. Reject a short send or missing answer.
The [DNS parser](030-offline-dns.md) checks the complete pair. No fallback,
cache, retransmit or shared channel. This costs a round trip. Synthetic
IDs and endpoint checks do not authenticate DNS.

Use the [exchange](../../crates/transport/src/lib.rs) for peer selection,
TLS and HTTP delivery. Connect once by numeric address and port and check
the connected endpoint before writing. The original single DER root
from [ADR 020](020-tls.md) is now limited to the fixture driver under
[ADR 040](040-tls-interop.md#broker-integration). Drain outbound records in order across short
writes. Drop both channel and exchange on failure. Authenticated shutdown
and stream EOF must precede [broker completion](022-offline-broker.md).

Charge each wait against the shared monotonic clock before and after the
operation. A separate one-second maximum limits time between cancellation
checks during a stall. A slow peer can fail early. No background retry or
timer thread. Cancellation is cooperative and cannot interrupt an individual
protocol call or recall bytes already written. A trusted adapter must
honor the supplied timeout. The driver rejects late success independently.
Return other expired requests to the caller so a busy hop cannot hide
a sibling's failure. Validate the ticket before advancing shared time.

## Inactive socket boundary

[ADR 093](093-live-broker.md#socket-authority) replaces the empty receiver
below. The adapter is constructible there but stays out of ordinary builds.

The [adapter](../../crates/broker/src/sockets.rs) uses standard Rust sockets
for the Apple Silicon target. Keep it private to unit-test compilation and
require an empty enum as the receiver for each open. A Cargo feature would
risk activation through feature unification. An uninhabited receiver costs
a future source change and prevents construction even in safe test code.
The only unit case computes numeric local addresses. Never call a socket
operation. Compilation does not verify Darwin timeout behavior or isolation.
