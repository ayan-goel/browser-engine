# 103 · Offline certificate exclusions

**2026-12-22 · M4 · F03, S04 · Public use blocked**

Follow-up to [ADR 102](102-trial-review.md#alternate-certificates).
Keep [anchor selection](056-trust-filter.md), the [original 90 days](093-live-broker.md#clock-and-trust-age),
all chain, usage, name, time and proof checks, and the [activation gate](092-page-path.md#activation).
This change adds denials only. No platform trust, online lookups, telemetry,
log submissions, extra library or entitlement.

## Decision

Bind one immutable [policy](../../crates/tls/src/certificate/status.rs)
to each identity before ClientHello. Check the certificate table digest
and strict ordering on first use. Cache failure as well as success.
For every trust source, give webpki's [path verifier](https://docs.rs/rustls-webpki/0.103.17/webpki/struct.EndEntityCert.html#method.verify_for_usage)
a callback. Compare the verified leaf and **every** intermediate by
SHA-256 of certificate DER and by SHA-256 of complete DER SubjectPublicKeyInfo
(SPKI). Use ring for both. Return a certificate failure if no candidate
survives. This permits another independently verified path, without retrying
the connection or letting an unrelated extra certificate veto a good path.
No peer certificate becomes an anchor. The reviewed root set stays at 109.

### Inputs and scope

Common CA Database (CCADB) [data terms](https://www.ccadb.org/rootstores/usage#ccadb-data-usage-terms)
apply to the derived table and [fixtures](../../crates/tls/tests/status).
Retain this attribution and [CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt).
No redistribution authorized here.

- [V5](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificateRecordsCSVFormatV5)
  at 21:23 UTC had SHA-256
  `b567857059775966f6a70dc0db366fc9e0f1c520d75872a0785d3f755fc59af4`.
  The response changed since ADR 102. Again 10,499 rows, 10,487 distinct
  fingerprints. Select 2,601 distinct fingerprints marked `Revoked`
  and 537 marked `Parent Cert Revoked`. Keep any denial across duplicates.
  Blocking the latter even with a replacement parent costs compatibility
  but avoids relying on disputed paths. No overlap with the 112 compiled
  root certificates. This is a local exclusion policy. It lacks a CA signature.
- The [table](../../crates/tls/src/certificate/status/ccadb.bin) is 3,138 sorted
  32-byte fingerprints (100,416 bytes), SHA-256
  `84dc1968da34f60de79bd1c58283766f4bcc895ce938bf88dea9c3bfbaada7d4`.
  Binary search avoids parsing text or allocating the table per connection.
  The [four decade exports](102-trial-review.md#alternate-certificates)
  matched all four earlier hashes. Recomputed 10,472 DER hashes.
  All [15 missing fingerprints](../../crates/tls/tests/status/missing.sha256)
  are denied, including the 14 reported expired.
- Check the three dated keys of ADR 056 and DigiCert Trusted Root G4
  on paths even for older certificates. Full SPKI includes the sequence
  header omitted by the anchor field. The [tests](../../crates/tls/src/certificate/status/tests.rs)
  derive all five pins independently from the three earlier PEMs and
  the [three new DER files](../../crates/tls/tests/status/SHA256SUMS).
  Key-wide exclusion can also deny otherwise valid reissuance.

### Bayerische SSL-CA-2017-01

V5 lists missing certificate `3bf1e41503c7f023d0d4caffbe8e51262c2c7310bc6d96e8cc8d143a600aee80`
as revoked with expiry May 15, 2027. It names QuoVadis Enterprise Trust CA 2 G3
(`b6f6559bbce0a2cc91e507b5d7319e32487edae28a063bc73b6405e6c44665b6`)
under retained QuoVadis Root CA 2 G3
(`8fe4fb0af93a4d0d67db0bebb23e37c71bf325dcbcdd240ea04daf58b47e1840`).
Treat this as a possible route. The two other revoked certificates with
the same reported subject and authority key identifiers expire May 17 and
June 12. Both available CA paths verified under that root with OpenSSL
at Unix second 1798000000 without revocation checking. Both share SPKI
SHA-256 `9d36f523c9054b46b475eecbd9b32e600c1670b81cab11f55b21b26c5e79442d`.
Exclude that fifth key as a precaution. Matching identifiers alone cannot
prove the missing certificate's key or path. Obtain and match its exact DER
and resolve the other 14 at the next review. An exact certificate denial
does not cover different DER, and an SPKI denial covers only that encoding.

[ADR 126](126-issuer-review.md#bayerische-ssl-ca-2017-01) subsequently
confirmed this exact DER, the key and two CA paths. After the
[DHL match](127-issuer-seven.md), six of the 15 original gaps still
lack DER. The snapshot and key exclusions stand.

## Fresh status remains open

A negative lookup cannot establish status for a leaf, undisclosed issuer
or later revocation. Repeat the [comparison](../verification/network.md#certificate-exclusions)
on the trial date, suspend on new distrust and rebuild under
[ADR 054](054-broker-trust.md#maintenance-and-scope). A valid root clock
cannot extend a CRL or log list's lifetime.

The [synthetic probe](../../crates/tls/src/certificate/status/crls.rs)
uses webpki's signed CRL verification with chain depth, unknown status
denied and expiration explicitly enforced. The default ignores expiration.
The [parser](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/crl/types.rs#L374-L385)
reads and discards thisUpdate. The [checker](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/crl/mod.rs#L131-L165)
selects the first applicable CRL. Do not install partial lists with unknown
status allowed. The handshake supplies no CRLs. A restricted trial would
need authenticated offline issuer coverage for each non-anchor, bounded
size, unambiguous scope, reviewed issue and expiry times, rollback protection,
and refusal on any gap, including replacement chains on redirects.
No approved OCSP verifier or stapling support here.
[ADR 112](112-issuer-status.md) tests two generated lists with exact
byte matching and a local clock history. Public status remains open.

## Certificate transparency

Reviewed December 22. A deliberate local trial still authenticates a publicly
trusted server. Local signing of the app creates no server exception.
The client rejects certificate entry extensions and offers neither TLS SCTs
nor stapled OCSP. Only embedded signed certificate timestamps (SCTs) could
help without changing [ADR 020](020-tls.md).

- [Apple policy 1.1](https://github.com/apple/apple-root-program/blob/main/ct/ct-policy.md)
  (November 5, SHA-256 `c39c8bfbc957a4b6d786bb26922d082c336155e5d3d8fb97f6c0bbcfcf97f31e`)
  requires two distinct logs through 180 days, one SCT per operator.
  Count both validity endpoints and round partial days up.
  For 181–398 days it requires three, at most two per operator. At least
  one must be currently approved. [Retired logs](https://github.com/apple/apple-root-program/blob/main/ct/ct-log-program.md)
  count only before retirement. Reject unsupported lifetimes. The alternative
  requires two current SCTs with one delivered via TLS or stapled OCSP.
- [Mozilla](https://wiki.mozilla.org/index.php?title=SecurityEngineering/Certificate_Transparency&oldid=1255947)
  and [Chrome](https://googlechrome.github.io/CertificateTransparency/ct_policy.html)
  also require two or three embedded logs across that 180-day threshold,
  at least two operators and one currently admissible log. Chrome accounts
  for operator history and retirement timing. The two browsers' ten-week
  freshness limits are shorter than this project's root window. Keep a
  trial closed on stale evidence rather than disabling enforcement.
- [webpki 0.103.17](https://docs.rs/rustls-webpki/0.103.17/webpki/struct.EndEntityCert.html#method.sct_log_timestamps)
  exposes only unauthenticated IDs and times. Its [parser](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/sct.rs#L62-L85)
  discards signature fields. Counting entries cannot establish the signed
  precertificate binding, accepted log state, operator diversity or policy
  compliance. The historical paths expose zero and three IDs respectively.
  Keep this observation test-only. No custom signature or certificate code.

[ADR 113](113-ct-model.md) exercises these counts on synthetic inputs.
[ADR 121](121-ct-reference.md) verifies three historical signatures
with a separate Linux test. [ADR 239](239-sct-verifier.md) adds an offline
verifier in Rust. Using it for a live load still needs a separate decision.

### Proposed owner decision

[ADR 149](149-personal-audit.md) records permission for this offline
experiment only. The production verifier remains undecided.

Under that proposal, evaluate macOS Security.framework offline
as an additional veto only, or keep the trial blocked pending an approved
CT verifier. No such change is included. Require webpki success first, the
same hostname, checked instant, exact supplied path and only the matching
reviewed root DER. The compiled anchors alone lack complete DER.
Compare the returned chain byte for byte. Refuse exceptions, errors and
missing or false [kSecTrustCertificateTransparency](https://developer.apple.com/documentation/security/ksectrustcertificatetransparency).
Do not infer CT from generic trust success, especially with custom anchors.

Review [SecTrust](https://github.com/apple-oss-distributions/Security/blob/main/trust/headers/SecTrust.h)
with network fetch disabled and explicit anchors only, plus a
[revocation policy](https://github.com/apple-oss-distributions/Security/blob/main/trust/headers/SecPolicy.h)
requiring positive status and disabling network access. Test known good,
absent, malformed, duplicate, same-operator, retired and bad-signature SCTs,
and stale or missing status on the signed target. Prove log freshness,
no ambient exceptions, no issuer or status traffic even via system services,
no new persistent browsing metadata, bounded cancellation and no GET on
failure. If these cannot be demonstrated, stay offline. Other
[M4 gates](../gates.md#before-adding-network-privilege) remain independent.

[ADR 148](148-offline-trust.md) records subsequent approval for the
offline experiment only. Production use and all public loads remain blocked.

[ADR 303](303-ccadb-december.md) retains that snapshot as the baseline for three additional certificate denials.
