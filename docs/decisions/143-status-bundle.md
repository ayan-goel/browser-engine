# 143 · Revocation evidence for fixed paths

**2026-12-22 · M4 · F03, S03–S04 · Test only, public use blocked**

Keep the [public veto](135-status-veto.md) unchanged. No issuer-signed
CRL accompanies either [retained server path](../verification/network.md#retained-root-paths).
The [CCADB table](103-certificate-status.md) can only exclude certificates.
The [Amazon root](121-ct-reference.md) is a trust input for a separate
reference test. Neither supplies revocation coverage.

## Evidence on the retained paths

The [offline control](../../crates/tls/src/certificate/status/crls/historical.rs)
uses the production server verifier, 109 retained roots and the original
exclusions. Both paths pass usage, signature, validity and DNS checks at
the upstream Unix seconds. Repeat with the [strict CRL options](../../crates/tls/src/certificate/admission.rs)
and a single in-memory negative control. The existing test generator signs
an empty list with an ephemeral key under the
[Amazon Root CA 3 name](https://github.com/rustls/webpki-roots/blob/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-roots/src/lib.rs#L317-L338).
Its February 23–24, 2025 dates cover the Amazon verification instant.
No new root enters the verifier.

| Path | Historical second | Strict result | Leaf notAfter |
| --- | --- | --- | --- |
| Amazon M03 | 1740304936 | Invalid CRL signature for the actual root key | 1746057599 |
| TÜBİTAK | 1493668479 | Unknown status, no applicable list | 1583473447 |

[webpki checks the intermediate first](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/verify_cert.rs#L162-L195).
These errors establish no leaf status. Neither historical instant passes
the public clock check. With the actual empty issuer source, both paths
fail on leaf expiry at the first allowed second, 1797915540. Even a
genuine historical CRL pair could only support an offline reference.
Keep the clock and trust snapshot fixed.

## Scope of an offline review

Extend [ADR 112](112-issuer-status.md) for the generated path only.
A full CRL can legitimately cover many certificates. A fixture review
covers exactly one path. The [control](../../crates/tls/src/certificate/status/crls/issuer/tests/controls.rs)
replaces each certificate separately, keeping the same CA keys. In
each case the original signed lists still pass strict webpki checks.

The [review](../../crates/tls/src/certificate/status/crls/issuer.rs) now
copies all three approved DER inputs when created. After verification,
compare the leaf, intermediate and root byte for byte. This works here
because only one anchor and one intermediate are supplied and the
verified path must use that intermediate. It costs three small fixture
copies and rejects reissuance even with the same subject and key. A
general implementation would have to inspect the
[verified candidate](https://docs.rs/rustls-webpki/0.103.17/webpki/struct.EndEntityCert.html#method.verify_for_usage)
instead of assuming that all supplied certificates participated.

Keep both ordered CRL pins, size and scope restrictions, generator issue
times, age limit and signed expiry. Retain the greatest observed second
even on a path mismatch. Replacing the review or restarting still loses
that history. No generated list enters the handshake.

## Decision before public use

Require a separately approved offline issuer source covering the selected
non-anchors, with [personal review](149-personal-audit.md) of the exact signed bytes, scope,
issue time and expiry, plus rollback protection across updates and
restarts. The [locked parser](103-certificate-status.md#fresh-status-remains-open)
discards thisUpdate. A retrieval date, a locally generated list or a
caller assertion cannot fill the gap. Keep the public proof uninhabited.
No status fetch or custom parser. Approval for the separate test-only
[platform evaluation](103-certificate-status.md#proposed-owner-decision)
does not authorize an update feed or production verifier. Both still
require owner direction. [Authenticated CT](113-ct-model.md#authenticated-integration)
and the other [activation gates](../gates.md#before-adding-network-privilege)
remain independent.
