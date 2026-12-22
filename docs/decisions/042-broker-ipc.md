# 042 · Private controlled broker pipes

**Offline M4 component · 2026-12-21 · A03, F01–F04, N01–N02, S01–S03**

[ADR 082](082-broker-stdio.md) extends the original launch rules with
descriptor exclusion and a controlled inheritance check.

[ADR 087](087-broker-stop.md) supersedes the Rust pipe thread and blocking
wait for controlled launches. [ADR 090](090-broker-lease.md)
covers cooperative signed broker Stop. Abrupt caller loss remains open.

## Trust and lifetime

Launch one [test example](../../crates/broker/examples/controlled-broker.rs)
per synthetic document. Its reference peer and fresh ephemeral root use
dev-dependencies alone. A feature could leak test trust into another binary
through Cargo feature unification. The browser never launches this example.
[ADR 036](036-broker-authority.md) still blocks public input. No URL can
choose an executable, anchor, filesystem path, resolver, method or headers.

The trusted harness chooses an absolute executable path and assigns a
fresh nonzero tab and increasing document generation. Only these IDs and
the child mode travel on the command line. Clear the environment, start
at the filesystem root and give the child private stdin and stdout pipes
with stderr discarded. The pipe endpoints identify the peer. Numbers bind
operations to that peer. This assumes the trusted child has no descendants
or other pipe holders. Filesystem and socket denial, inherited descriptor
review and signed containment on the target OS remain open.

Launching per GET would discard the final redirect base and cumulative
accounting. Sharing a broker across tabs would require multiplexing and
per-document revocation. Here the child owns one [scheduler](022-offline-broker.md)
and runs one [hop](037-controlled-connector.md) at a time. This serial
experiment forgoes parallelism and requires the harness to limit launches.
The host keeps no queue. A single I/O thread can block on a pipe while the
caller watches for stop or expiry. Closing or replacing the document kills
and reaps the child. Check the generation again before presenting results.

## Wire v1

[ADR 047](047-broker-receipts.md) supersedes this wire format. The v1
contract below records the original fixture experiment. Current peers
require v2 and reject mixed versions.

Use a separate magic from [renderer traffic](019-fixture-ipc.md). Each
32-byte header contains ASCII BR, byte 1, a tag byte, then little-endian
nonzero u64 tab, document and sequence numbers followed by a little-endian
u32 payload length. Both sides expect sequence one on launch and increment
once per exchange including refusals. Apply [S03](../../SPEC.md#security)
to the header before allocating or reading the body. Read exactly the
specified length. The next header belongs to the next exchange. A second
reply with an old ID fails that exchange. No pipelining or retry.

| Direction | Tags | Payload |
| --- | --- | --- |
| Host to broker | 1 | Nonempty UTF-8 absolute URL, sequence one only |
| Host to broker | 2, 3 | Nonempty UTF-8 stylesheet or image reference after successful navigation |
| Broker to host | 4, 5, 6, 7, 8 | Decoded HTTP body for HTML, CSS, PNG, JPEG or GIF matching the pending role |
| Broker to host | 9, 10, 11, 12, 13 | Empty denial, 404, load failure, limit or cancellation |

Only the scheduler resolves references against its accepted document.
Every redirect needs a fresh ticket, DNS pair and TLS session. Keep the
HTTP decoded budget even on failure. Separately charge delivered body bytes
at both pipe endpoints. A subresource denial, 404 or load failure consumes
one attempt and permits another reference. Stop, cancellation, timeout,
malformed frames and failed navigation retire the generation. A complete
reply carries bytes only. The renderer still checks its own packet budget
and decodes resources. No page parsing occurs in the broker.
