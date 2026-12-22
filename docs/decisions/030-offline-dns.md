# 030 · Paired offline DNS messages

**Adopted for M4 component tests · 2026-12-21 · F02, S03**

Extend the [supplied-answer boundary](016-resource-boundary.md#request-plans)
with an optional pair of synthetic messages. Keep all parsing in safe Rust
using the standard library. A system resolver would add ambient I/O and
hide message validation. [The existing policy](../../crates/resources/src/request.rs)
still decides whether the complete set can produce a numeric peer.

[ADR 093](093-live-broker.md#resolver) uses the system service for public
lookups. This parser remains the path for controlled peers.

## Identity and completeness

Derive both absolute questions from a single HTTPS GET plan. Keep the plan
and distinct caller-supplied IDs together until success, failure or drop.
Accept [RFC 1035 section 4](https://www.rfc-editor.org/rfc/rfc1035#section-4)
messages without transport framing. Require a standard successful response
with RD and RA set, AA optional and every other flag clear apart from QR.
Check one matching IN question per reply, comparing ASCII names without
regard to case. Reject authority and additional sections including SOA and
OPT, unsupported types and classes, incomplete messages and trailing bytes.

Allow only a direct empty NOERROR reply as a synthetic no-data result
([RFC 2308 section 2.2](https://www.rfc-editor.org/rfc/rfc2308#section-2.2),
type 3 without an alias). A missing reply never qualifies. Both families
empty fail pinning. A CNAME without terminal addresses might need another
query, so reject it. Accept records in arbitrary order but require one unique
path consuming every alias and ending at every address owner. Check each
target against the same host restrictions as the question. Both families
must traverse the identical path. This excludes some valid one-family
aliases and changing responses. It avoids combining inconsistent answers
or treating an unfinished chain as a completed family.

Keep A before AAAA and preserve address order within each family. This
gives deterministic fixture selection and forgoes address racing. Retain
the original HTTPS name and port across aliases. No cache or TTL reuse.

## Cost and limitations

The [limits](../../SPEC.md#security) bound work on complete supplied slices.
A 4 KiB packet accommodates small synthetic replies. This is a parser
ceiling without EDNS negotiation. Limit answers independently because a
two-byte pointer can expand to a full 255-byte name. Track known name
boundaries with 4 KiB of scratch per parser and allow pointers only into
previously completed names. This excludes offsets into opaque data. Walk
iteratively and charge each jump and expanded label. Eight aliases bound
stored paths and sixteen jumps allow nested suffix reuse. These local
limits can reject longer legal chains.

No recursive resolver, search suffixes, ID generation, DNSSEC validation,
source authentication, retries, transport, broker ticket handling or new
capability. A supplied ID alone gives no freshness or authenticity. Review
those concerns, address exclusions, cancellation, costs and actual peer
binding separately before any public use. See the [integration boundary](../implementation/network.md#offline-dns).
