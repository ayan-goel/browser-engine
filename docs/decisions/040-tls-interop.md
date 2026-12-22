# 040 · Offline TLS interoperability

**M4 component only · 2026-12-21 · F03, S03–S04**

This amends [ADR 020](020-tls.md). Keep the client byte-only, webpki
validation mandatory and [outbound access blocked](036-broker-authority.md).
The controlled reference peer requires one explicit DER anchor.

## Broker integration

Revision 0.17 amends [ADR 037](037-controlled-connector.md). The ordinary
broker entry point always selects the compiled Mozilla roots. Keep the
fixture anchor on a separate function argument. Making the anchor an
optional field of common hop controls could let test configuration leak
into each redirect or future public calls. Both paths share the same
DNS, TLS and cancellation code. No page, resolver reply or IPC message
can choose an anchor. An executable still has to call the right function.
Check that any network adapter calls only `drive` before activation.
The controlled example continues to use `drive_fixture` exclusively.

## Root policy

Use a separate constructor for the compiled Mozilla TLS server anchors.
The choice is made by the trusted caller before ClientHello. Both constructors
use the same DNS, time, server usage, path and handshake checks. Never add a
peer root or merge private and public trust. A platform store would introduce
ambient trust and OS dependencies. A fixed snapshot avoids both at the cost
of needing a rebuild for every trust change.

Pin [webpki-roots 1.0.12](https://docs.rs/webpki-roots/1.0.12/webpki_roots/)
in the TLS manifest and [lockfile](../../Cargo.lock). The crate generates
112 anchors from Mozilla's IncludedCACertificateReportPEMCSV via CCADB.
It requires Rust 1.71 and only rustls-pki-types at runtime. It supplies
data only. Its [CDLA-Permissive-2.0 license](../../crates/tls/CDLA-Permissive-2.0.txt)
must accompany redistributed data. No distribution is authorized.

Before public use, review the current root list, constraints, distrust and
revocation policy, CT, update cadence and emergency removal process. For
updates compare upstream changes, review additions and removals, advance
the exact version and checksum, check the license and rerun offline cases.
This snapshot alone does not implement a browser root program.
[ADR 054](054-broker-trust.md) records the source comparison, three missing
issuance cutoffs and the remaining work before a first static read.
[ADR 056](056-trust-filter.md) narrows both ordinary broker and standalone
Mozilla trust to 109 of these anchors for offline tests.

## Certificate signatures

[Section 4.2.3 of RFC 8446](https://www.rfc-editor.org/rfc/rfc8446#section-4.2.3)
lets one signature_algorithms list describe both server proofs and paths.
Add the SHA-384 counterparts of the original SHA-256 schemes through the
same webpki ring backend. Keep the proof allowlist separate so certificate
support for RSA PKCS#1 v1.5 cannot enable it in CertificateVerify. RSA-PSS
is restricted to RSAE public keys. ECDSA requires the matching curve and
hash. No SHA-1, deprecated curve/hash pairings, SHA-512 or EdDSA here.
A broader verifier list would accept more paths but exceed the reviewed
profile. The suite still hashes the transcript with SHA-256 and exchanges
P-256 shares, independently of the signing key.

## Session tickets

[Sections 4.2.9 and 4.6.1 of RFC 8446](https://www.rfc-editor.org/rfc/rfc8446#section-4.2.9)
allow a client to signal PSK-DHE mode without offering any PSK. This lets
the independent server send tickets after client Finished. Without that
signal a conforming peer cannot issue them. Never offer identities, accept
a PSK selection, send early data or derive a resumption key. Discarding
tickets costs a full handshake on the next connection and avoids reusable
identifiers or a cache shared across documents.

Count every protected ticket fragment against the read record budget.
Limit each message to one maximum plaintext fragment in size even if split
across records. Eight tickets accommodate a multi-ticket flight and bound
total ticket input at 128 KiB. Check at most 16 extension types per ticket
to bound duplicate comparisons. These local limits exclude some legal peers.
Validate lengths, nonempty ticket data and the seven-day lifetime limit.
Check early_data as a four-byte hint, reject known misplaced extensions
and ignore well-framed unknown ones. Reject other handshake messages,
including KeyUpdate. Never interleave a fragmented ticket with another
content type. A partial ticket at EOF cannot qualify as clean closure.

The existing session interface returns an empty byte vector for each
accepted control fragment. That is indistinguishable from empty application
data and requires no broker changes. Only authenticated close_notify returns
`None`. Drop completed buffers rather than retaining a ticket pool. This is
a lifetime policy, with no guarantee of memory zeroization.
