# 056 · Exclude dated root keys

**Offline M4 component · 2026-12-22 · F03, S04**

This narrows [ADR 040](040-tls-interop.md) for both Mozilla entry points.
The compiled anchors omit the three issuance cutoffs in [ADR 054](054-broker-trust.md#source-comparison).
Drop these keys from anchor selection even for older valid chains. The
compatibility cost avoids interpreting certificate dates ourselves or
altering webpki. Keep fixture trust separate and require the ordinary
driver to fail without fallback.

## Reviewed inputs

The [test certificates](../../crates/tls/tests/dated-roots.pem) come from
the PEM comments of [webpki-roots 1.0.12](https://github.com/rustls/webpki-roots/blob/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-roots/src/lib.rs)
under [CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt).
Match each certificate by its complete DER fingerprint and compare the
anchor derived by webpki with the compiled entry. The [filter](../../crates/tls/src/certificate/roots.rs)
uses ring SHA-256 over the exact `TrustAnchor.subject_public_key_info`
contents. These bytes omit the outer DER sequence tag and length, so
hashing an entire exported SPKI would give a different value. Neither
a subject spelling nor a list position identifies a key.

| Root | Certificate SHA-256 | Anchor key field SHA-256 |
| --- | --- | --- |
| Izenpe.com | `2530cc8e98321502bad96f9b1fba1b099e2d299e0f4548bb914f363bc0d4531f` | `1e22a05d7a346acc13439d2b806301589261cecc21a1d80df033ef3d37588133` |
| emSign Root CA - G1 | `40f6af0346a99aa1cd1d555a4e9cce62c7f9634603ee406615833dc8c8d00367` | `cab0f2c8bbee0c4808d7842ca2a84b9c4c61d564f3b3db2d34c9b82b7d38530d` |
| Firmaprofesional CIF A62634068 | `57de0583efd2b26e0361da99da9df4648def7ee8441c3b728afa9bcde0f9b26a` | `4e6e6d519e9d6ae9d90019855f4cb87aaa55d83d757652a0451b797229abc9b0` |

## Snapshot check

A count alone misses substitutions and removed constraints. Check the 112
input anchors together, including the excluded three. Sort references by
the raw key field in ascending byte order. All 112 keys are distinct.
For each anchor append its subject, key field, one presence byte (0 or 1)
and any present name constraints. Prefix each variable field with its
byte length as a big-endian u64. SHA-256 of the concatenation must equal
`bfbb0d74df2cdd02c1442ec5ba436ff0bb51d46aa6c8b85b293be4f7bbef7023`.
Reordering changes no membership. A renamed anchor still matches the
key rule and invalidates the snapshot as a whole.

On first use, keep the 109 remaining anchors in input order with original
constraints. Share this immutable result across handshakes to avoid
repeating the sort and allocation. Cache failure too. A mismatch returns
a certificate error before ClientHello. Changing the compiled data needs
a new [review and build](../verification/network.md#trust-maintenance).

This selects anchors only. [ADR 103](103-certificate-status.md) subsequently
added key exclusions on verified paths. A cross-signed intermediate might still chain to
another retained anchor. Review alternate paths, positive and constrained
chains, clock, revocation, CT, protocol and dependencies under
[ADR 054](054-broker-trust.md#maintenance-and-scope). The [public gate](../gates.md#before-adding-network-privilege)
remains closed.

[Offline path evidence](../progress/2026-12-22-trust.md#retained-root-paths) now covers
two retained anchors, including the constrained one, at historical times.
