# DNS, TLS and HTTP

## Content coding

### Controlled HTTP coding

**2026-12-21 · Revision 0.6-coding.3 · F01–F04, S03 · Partial M4**

The [broker](../decisions/028-content-coding.md) now accepts synthetic gzip
and zlib-wrapped deflate. Encoded size follows dechunked wire bytes.
Charging each emitted byte before storage adds a check per byte but keeps
partial work charged on cancellation or failure. Headers retain wire
values and the body is already decoded. GET still requests identity.
The old zero-length gzip rejection still runs because a valid empty
representation requires a complete stream. Added explicit unsupported
coding cases and retained the static rejection of duplicate identity fields.

The five new HTTP cases initially failed on the old identity-only parser.
On Linux x86_64 with Rust 1.88, locked offline debug and release runs each
passed 59 resources, eight inflate and 39 engine image tests. The
[limit cases](../verification/network.md#decoded-body-budgets) accepted 8 MiB encoded
and 16 MiB decoded, rejected one byte more and stopped mid-match at 64 MiB
cumulative. Cancelled, corrupt, redirected and policy-rejected output
remained charged. Compressed 404 preserved its status. Formatting, all-target
Clippy with warnings denied, fixture checksums and the 27-document check
passed. The resources dependency tree contained only local inflate.
No live traffic, Mac testing, asynchronous interruption or peak memory measurement.
Review aggregate cost, isolation and public gates separately.

### Gzip wrapper

**2026-12-21 · Revision 0.6-coding.2 · F03, R07, S03 · M4 component**

Added [gzip](../../crates/inflate/src/gzip.rs) to the same decoder. To avoid
retaining peer-controlled names or comments, consume optional fields in
order and discard their contents. Limit the controlled subset to one member
so a second stream is a terminal error. This excludes concatenated archives.
PNG and gzip share a CRC-32 table costing 1 KiB instead of separate bit loops.
No HTTP acceptance change yet.

The initial gzip test had no constructor. On Linux x86_64 with Rust 1.88,
all eight inflate cases and 39 engine image cases passed, including optional
fields, split input, every truncated prefix, bad checksums, size and surplus
data. Locked offline all-target Clippy passed with warnings denied on both
packages. The temporary 1,000-stream comparison below also matched with
gzip framing. No public or Mac checks. Next, exercise broker integration.

### Shared zlib

**2026-12-21 · Revision 0.6-coding.1 · R07, F03, S03 · M3 regression and M4 preparation**

Moved PNG's DEFLATE and zlib validation to [inflate](../../crates/inflate/src/lib.rs),
an I/O-free workspace crate. PNG still enforces the exact row count and
[image budgets](../decisions/010-image-decoding.md). Keeping a bit cursor and
partial dynamic trees across reads costs parser state but avoids replaying
compressed prefixes or storing a second body. A sink error stops even an
overlapping match. HTTP behavior is unchanged.

On Linux x86_64 with Rust 1.88 the baseline had 40 image tests. The new
API tests first failed to compile without the decoder. All 39 image tests
passed under Cargo and the [standalone build](../verification/rendering.md#m3-image-decoding).
The moved Huffman test and three new incremental cases passed in inflate.
Fixture hashes and locked offline all-target Clippy with warnings denied
passed for both packages. A temporary cross-check reproduced all original
bytes from 1,000 synthetic Python zlib streams (seed 20261221, levels 0–9,
five strategies, windows 9–15, varied flushes and input splits). No target
memory or Mac checks. Next, add gzip and connect HTTP accounting.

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

## Broker DNS lifecycle

**2026-12-21 · Revision 0.11b · F01–F03, N02 · Controlled input**

A ticket now holds the pending DNS pair. This costs one small copy of the
request but binds incoming answers to the active hop. Cancelling or timing
out retires the pair and a rejected address cannot be resubmitted with one
family omitted. TLS receives the validated pin and checks the original name.

The first regression lacked the ticket API. Linux Rust 1.88 then passed
three [resolution tests](../../crates/resources/tests/resolution.rs), strict
Clippy and the controlled pipeline with synthetic DNS bytes. Both child
renders matched 7,372,800 RGBA bytes. No DNS traffic or socket access.

## Offline DNS messages

**2026-12-21 · Revision 0.6-dns.1 · F02, S03 · Partial M4, N2**

[ADR 030](../decisions/030-offline-dns.md) binds paired A and AAAA messages to
one planned GET. Keeping both replies private until pinning costs a second
message but prevents early selection from hiding a denied answer. A small
owner map handles out-of-order aliases without trusting wire order. Reject
incomplete alias replies instead of issuing follow-up queries. Reuse the
existing address checks and leave the broker and live gates unchanged.

The [tests](../verification/network.md#offline-dns-messages) first failed to compile
without the DNS API. On Linux x86_64 Rust 1.88.0 locked offline debug and
release each passed 12 DNS, two budget and five GET tests. Both rejected
malformed, incomplete, divergent and mixed private answers and exercised
all DNS limits. Resource formatting, strict all-target Clippy and the
single-engine guard passed. The documentation check validated 33 documents.
The dependency tree still contains only local inflate. No live DNS, sockets,
Mac or whole-workspace checks. Next, bind
the [pair to a broker ticket](../implementation/network.md#offline-dns) and exercise
cancellation and deadlines through the controlled TLS exchange.

## Inert response metadata

**2026-12-21 · Revision 0.6-controls.1 · F02–F04, S03 · Partial M4 N2–N3**

The [static classifier](../../crates/resources/src/policy.rs) accepts nine
bounded fields on controlled 200 responses. It discards them after checking
the [grammar and assumptions](../decisions/041-inert-metadata.md). Keeping
redirects on the original list costs compatibility but avoids extending
authority for a subsequent hop. Tolerate legacy spaces and tabs around
the charset separators only. Stripping all whitespace could turn an invalid
encoding into an accepted one. No new dependency, cache or request fields.

Linux x86_64, Rust 1.88.0. Against the previous policy the new positive
fixtures failed with Policy or MediaType, including the broker document.
All 80 tests passed under `cargo test --locked --offline -p resources`
and again with `--release`. [Bytewise tests](../verification/network.md#static-response-policy)
covered the 256-byte boundary, dates, duplicates, framing conflicts and
policy refusals. After cancellation the fake transport recorded two fresh
identical stylesheet GETs without validators or Referer. The broker charged
all 13 bytes, including the cancelled body. Package formatting, strict
all-target Clippy, fixture checksums, the single-engine guard, validation
of 43 documents and staged whitespace checks passed.

No workspace or Mac run, sockets, live input, cache persistence audit or
claim of general HTTP compatibility. Review these assumptions again with
the [integrated loader](../gates.md#m4--static-browsing) before any public use.

## Offline TLS interoperability

### Discarded session tickets

**2026-12-21 · Revision 0.6-trust.3 · M4 component · F03, S03**

The [ticket parser](../../crates/tls/src/tickets.rs) accepts split and
coalesced NewSessionTicket messages and returns zero application bytes
for those records. The existing session result preserves the transport
API at the cost of hiding control progress. [ADR 040](../decisions/040-tls-interop.md)
records the limits, extension policy and decision to avoid caching.
The shared peer uses named settings so ticket issuance can vary without
changing the original controlled exchanges.

The independent rustls peer initially sent no tickets. Offering PSK-DHE
mode without a PSK triggered issuance and the original session rejected
the records. After implementation, seven and eight tickets preserved
the exact request, response and authenticated EOF. Nine retired the
session. Adjacent size, lifetime and extension limits, all splits of two
sample tickets, malformed inputs, interleaving and KeyUpdate passed.

On Linux x86_64 Rust 1.88 all 32 locked offline TLS tests passed in debug
and release. Eight offline transport tests also passed in debug. Strict
all-target TLS Clippy passed after removing a redundant test allocation.
TLS formatting, documentation and single-engine checks passed. No live
requests, macOS evidence, resumption support or change to public authority.
Review the remaining protocol and isolation requirements before integration
with any live transport.

### TLS signature choices

**2026-12-21 · Revision 0.6-trust.2 · M4 component · F03**

[ADR 040](../decisions/040-tls-interop.md) adds SHA-384 with the existing
primitives. Public RSA vectors keep signing keys out of the tree and avoid
a runtime key generator. They exercise the verifier separately from the
full P-384 and P-256 handshakes. Mark the fixtures as binary so Git never
normalizes line endings in raw signature bytes.

On Linux x86_64 Rust 1.88 the P-384 peer initially found no common scheme.
The SHA-384 RSA path and proof cases also failed before implementation.
All 25 locked offline TLS tests then passed, including both PSS proofs
and rejection of PKCS#1 proofs. All six fixture checksums, TLS formatting,
strict all-target TLS Clippy, documentation and single-engine checks passed.
No full RSA peer, public trust path or live I/O tested. Public access remains blocked.

### Offline root selection

**2026-12-21 · Revision 0.6-trust.1 · M4 component · F03, S04**

[ADR 040](../decisions/040-tls-interop.md) adds an opt-in static set without
changing the explicit DER constructor used by controlled transports.
Borrowing the pinned slice avoids cloning 112 anchors per flight. Unlike
platform trust, every update requires a reviewed dependency change.

Cargo fetched only the root package for this slice. On Linux x86_64 Rust
1.88 the new handshake case first failed to compile without the constructor.
All 22 locked offline TLS tests then passed. The private peer succeeded with
its anchor and failed under Mozilla trust. Invalid names failed before
ClientHello. The normal TLS tree added only webpki-roots 1.0.12 and kept
rustls and rcgen test-only. Formatting, strict all-target TLS Clippy, docs
and single-engine checks passed. No positive public chain, live I/O, Mac build
or release review. The isolation gate remains closed.
