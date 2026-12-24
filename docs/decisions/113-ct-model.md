# 113 · Embedded certificate transparency counts

**2026-12-22 · M4 · F03, S04 · Test only, public use blocked**

Keep [ADR 103](103-certificate-status.md#certificate-transparency) in force.
Use a [separate integration test](../../crates/tls/tests/transparency/main.rs)
to exercise the counting rules a future verifier would need to satisfy.
The [model](../../crates/tls/tests/transparency/model.rs) has no trust
result. Its strongest finding, `CountsOnly`, applies to a hypothetical
set of embedded signed certificate timestamps (SCTs). None are authenticated.

## Inputs and interpretation

Reviewed both November 5 v1.1 sources on December 22.

- Apple [CT policy](https://github.com/apple/apple-root-program/blob/4843bf0cb66df49ead24068577682147f56bc997/ct/ct-policy.md),
  SHA-256 `c39c8bfbc957a4b6d786bb26922d082c336155e5d3d8fb97f6c0bbcfcf97f31e`.
- Apple [log program](https://github.com/apple/apple-root-program/blob/4843bf0cb66df49ead24068577682147f56bc997/ct/ct-log-program.md),
  SHA-256 `c08cdb91607b1eff4e6cec5136f317d3ed1ae8b0434dc18c6c2c2dc081f77f52`.

Use only the embedded route. [ADR 020](020-tls.md) excludes TLS SCT
delivery and stapled OCSP. Count whole validity seconds including both
endpoints. Round up by 86,400 seconds per day. Through 180 days require
two distinct logs with at most one per operator. From 181 through 398 days
require three with at most two per operator. Reject longer, reversed or
overflowing intervals in this model. This computes a tier only, independent
of webpki's validity checks.

Qualified, usable and readonly logs count as current at evaluation.
A retired log counts only as formerly approved and only for its own SCTs
strictly before retirement. Preserve [SCT millisecond precision](https://www.rfc-editor.org/rfc/rfc6962#section-3.2)
at this boundary. Pending, rejected and unknown logs contribute
nothing. Require one current log in the counted set. Ignore future SCTs
and logs without a known stable operator. These last two exclusions are
conservative local choices. The synthetic list binds a single operator and
state to each slot. It cannot represent operator transfers, expiry shards
or conflicting records. Review `previous_operators` and `temporal_interval`
in [Apple’s list schema](https://valid.apple.com/ct/log_list/current_log_list_schema.json)
and resolve these against authenticated data before use.

For either tier a sufficient subset exists exactly when there are enough
distinct eligible logs, at least two operators and a current log. Choose
a current log and a log from a different operator. Any third distinct log
still meets the longer tier's cap. Counting this way avoids rejecting an
eligible set when a retired log precedes a current one from the same operator.

Use a separate synthetic list timestamp. [Chrome's enforcement timeout](https://googlechrome.github.io/CertificateTransparency/ct_policy.html)
uses 70 days. Locally reject absent, future or at least 70-day-old lists
instead of switching off enforcement. Apple specifies no such threshold
in the two sources above. Never infer freshness from the [90-day root
window](093-live-broker.md#clock-and-trust-age) or time of download.
This model supplies no real log list, update mechanism or rollback check.

[ADR 121](121-ct-reference.md) separately verifies the historical Amazon
signatures on Linux. It provides no input to this model or the broker.

## Authenticated integration

[ADR 239](239-sct-verifier.md) later added an offline verifier and replaces
the instruction below not to write one. Approval for live use and an
authenticated log set are still missing.

Keep trials blocked pending a separately approved verifier. The locked
[webpki accessor](https://docs.rs/rustls-webpki/0.103.17/webpki/struct.EndEntityCert.html#method.sct_log_timestamps)
exposes IDs and times only. Its [parser](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/sct.rs#L62-L85)
discards the signature. Even three distinct observations from the historical
Amazon leaf provide no credit. Do not implement certificate reconstruction
or SCT signature validation here. A signed timestamp itself is a promise
to log, distinct from a [proof of inclusion](https://www.rfc-editor.org/rfc/rfc6962#section-2.1.1).

Require an audited verifier to bind the embedded evidence to the exact
leaf and issuer on the webpki-selected path and authenticate the log keys,
operator attribution, eligibility and freshness at the checked instant.
Apply this as an additional veto on every hop before a GET. Require
independent good and bad signature fixtures, wrong issuer and path controls,
authenticated list updates with rollback refusal, and proof of zero GETs
on missing evidence, errors or cancellation. Preserve the independent
revocation and [activation gates](../gates.md#before-adding-network-privilege).
The [platform option](103-certificate-status.md#proposed-owner-decision)
has [test-only approval](149-personal-audit.md). Production use still
needs owner approval and proof of those properties, including no
lookup, persistence or ambient trust. No change to the handshake, clocks,
trust sources, dependencies or grants.
