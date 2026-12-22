# Project progress

**Current stage** · M1 passed on the development Mac. M2 and M3 are in progress.
M4 components run on controlled input. Public access, scripts and distribution
remain disabled in the app.

See [milestones](../SPEC.md#milestones), [decisions](decisions/README.md) and
[earlier evidence](progress/2026-12-21.md). Newest entries come first.

## Stream assembly

**2026-12-21 · Revision 0.9b · F03, S03 · Controlled transport**

TLS previously required each caller to supply exact records. One incremental
buffer now accepts fragmented or coalesced bytes after checking the fixed
header. A malformed length, timeout, incomplete EOF, early response or data
after shutdown retires the hop. This keeps record state with the authenticated
session and costs one bounded copy. The first tests found no byte stream API.

Rust 1.88 on Linux, locked transport tests and strict Clippy passed. The
synthetic guide body matched at six read strides including one byte and
coalesced records. No live network or privileged access. Next, verify the
controlled response through document isolation.

## Evidence index

**2026-12-21 · Revision 0.9a · D0, G4**

The log now links to dated component records. This preserves the original
measurements and limitations without mixing them into current status.
A new documentation check reproduced two misplaced revision tables.
Restored the rows to the revision history and removed an unrelated source
line that split the table. The check validates links, anchors, table shape,
revision placement and decision coverage on each `make check`. It requires
Python 3 and does not fetch external links. It passed all 26 documents after
the repair and `make check` passed 241 tests on Linux with Rust 1.88.

## Controlled HTTPS

**2026-12-21 · Revision 0.9 · F01–F04, N02–N03, S01–S03 · Partial M4**

[Exchange](../crates/transport/src/lib.rs) binds a broker ticket to one
pinned peer and TLS identity. No handshake may release a GET after timeout.
Complete TLS shutdown and HTTP framing are both required. One connection per
hop avoids stale state across redirects at the cost of another handshake.
The reader itself does not link the transport. See [TLS](decisions/020-tls.md)
and [broker policy](decisions/022-offline-broker.md).

The first integration test had no exchange implementation. After wiring,
the synthetic peer saw an exact GET with the query but no fragment, and
the complete color study body returned byte-for-byte. Wrong identity and
trust anchor, timeout, cancellation, premature EOF and data after closure
were rejected. The Linux x86_64 `make check` and arm64 macOS 27.2.1
`make verify` passed 241 tests with Rust 1.88. Both native builds passed
reader, shell, text and shortcuts. The signed fixture worker passed its
positive controls and all six denials. The license copy matched.

No live DNS, sockets, ambient trust, application traffic or public rendering.
Next, exercise the complete controlled path into isolated pixels, bound
aggregate work and review the public security gate separately.
