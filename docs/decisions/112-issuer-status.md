# 112 · Synthetic issuer status

**2026-12-22 · M4 · F03, S03–S04 · Test only**

[ADR 103](103-certificate-status.md#fresh-status-remains-open) can exclude
a known certificate or key. To test positive status separately, use one
[generated chain](../../crates/tls/src/certificate/status/crls/fixtures.rs)
with two distinct issuing authorities. Keep the entire check under the
existing test-only CRL module. No handshake, trust source, dependency,
network authority or [activation condition](092-page-path.md#activation) changes.

## Decision

- The test owns the root and expects exactly one intermediate. Use webpki
  and ring for server usage, signatures, certificate validity, name and
  revocation. Apply the existing exclusion callback. Require a signed CRL
  from the root for the intermediate and one from the intermediate for
  the leaf. The anchor itself remains a trust input.
- The [review](../../crates/tls/src/certificate/status/crls/issuer.rs)
  fixes both complete CRLs in memory. Compare the supplied DER byte for
  byte in the reviewed order. Cap each at 4,096 bytes before comparison
  or parsing. Two small lists bound the scan to 8 KiB of input and exclude
  large real lists. Refuse duplicate issuer names, repeated issuer names
  along the path and issuing distribution points. This rules out even
  matching scoped lists instead of attempting to combine partitions.
- Use one [checked moment](093-live-broker.md#clock-and-trust-age) for
  certificate and list validity. Require each issue time at or before that
  Unix second and an age strictly below 24 hours. The fixture tests
  a freshness cutoff shorter than a signed two-day lifetime. It conveys
  no guarantee about real issuer update intervals. Enforce each signed
  nextUpdate independently, with equality expired.
- Remember the greatest observed second even after refusal. A return to
  an earlier second could otherwise revive expired status. A bad forward
  reading can keep the review unusable. Replacing any list, including
  with a still-current older signed list, fails the exact comparison.
  Replacing the review itself or restarting loses this protection.

[ADR 143](143-status-bundle.md#scope-of-an-offline-review) further
restricts each review to the exact three generated certificates.
Matching CA names and signing keys alone cannot transfer a review.

## Limits

The [controls](../../crates/tls/src/certificate/status/crls/issuer/tests/controls.rs)
show that rustls-webpki 0.103.17 accepts a future issue and selects the
first applicable list even with strict chain, unknown and expiry checks.
It [discards thisUpdate](103-certificate-status.md#fresh-status-remains-open).
Use the immutable rcgen parameters that produced the approved bytes.
This assumes the fixture generator and review are trusted. No independent
issue date or CRL number is recovered from DER. Rejecting all changes
avoids relying on unsigned timestamps or implementing a parser. It also
prevents automatic refresh.

The [offline checks](../verification/network.md#synthetic-issuer-status)
exercise a fixed path shape, including a replacement issuer under the
same root. Before any trial, require
authenticated current inputs with reviewed issue times, scopes and
rollback resistance across updates and restarts. Verify every candidate
and hop before a GET, including a changed issuer after redirection.
No status fetch, OCSP fallback, CT conclusion or public loading.
