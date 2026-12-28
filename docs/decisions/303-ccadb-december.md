# 303 · Add three revoked intermediate certificates

**2026-12-28 · M4 · F03, S04, V01–V04 · Offline review**

Item 25 of the [first-load checklist](../first-load.md) stopped on a
difference between the Common CA Database and the table at `99d565a1`.
Keep the [ADR 103 selection rule](103-certificate-status.md#inputs-and-scope)
and all existing certificate and key exclusions.

## Inputs

The [CCADB V5 export](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificateRecordsCSVFormatV5)
retrieved at 08:04 UTC has SHA-256
`83bf517ac839f32de670229c3cd362788985c368f959bd90d8c51e0022953915`.
It contains 10,502 rows with 10,490 distinct fingerprints. Take the
union across duplicate records. The 3,143 rows with a denial yield
2,604 distinct revoked certificates and 537 distinct certificates
whose parents were revoked.

Each [addition](../../crates/tls/tests/status/december-28.sha256) has
one revoked intermediate record. Each listed parent has a record.
Other rows sharing their subject key identifiers are also revoked.
A key identifier alone does not establish equality of public keys.
Keep these as certificate denials. Neither a new trust anchor nor a
new key-wide rule follows from this export. No denial matches any
of the 112 website roots or the three reviewed candidate fingerprints.

## Verification

The [compiled table](../../crates/tls/src/certificate/status/ccadb.bin)
is 100,512 bytes, SHA-256
`c0c75f779b0bb6e1ee5bf2ddd9e34e47071d696fa4ceda4e54d998028a965342`.
The [offline comparison](../../crates/tls/tests/status/compare.py)
requires the exact V5 input and compares the entire sorted result.
The Rust regression independently looks up each addition and hashes
the table with only those entries removed. It must recover the earlier
3,138-entry snapshot byte for byte. A count check alone would miss
substitutions.

The existing signature, path, time, revocation and transparency checks
still apply. A missing fingerprint never proves a certificate valid.
The table remains attributed to CCADB under
[CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt).
No publisher files or private trial material enter this change.

See [checks](../verification/network.md#certificate-exclusions) and
[results](../progress.md#certificate-exclusion-refresh). Review new
exports separately. Do not infer reinstatement from a missing record.
