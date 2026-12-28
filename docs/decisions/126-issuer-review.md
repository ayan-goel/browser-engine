# 126 · Recovered issuer certificates

**2026-12-22 · M4 · F03, S04 · Offline evidence only, public use blocked**

Eight of the [15 gaps](102-trial-review.md#alternate-certificates) now have
exact DER evidence from this review. [ADR 127](127-issuer-seven.md)
later resolved line 1 from DHL's archive. Preserve the original gap
list so the [CCADB export comparison](103-certificate-status.md#inputs-and-scope)
remains reproducible. Keep [all denials](../../crates/tls/src/certificate/status.rs),
the clock, trust set and [activation conditions](../gates.md#before-adding-network-privilege).
Use the [standalone replay](../verification/network.md#recovered-issuer-certificates)
on local copies. Retain hashes and observations only. Without the archive
bodies a later run may be unable to repeat the checks.

## Locating the certificates

The [CCADB revoked intermediate report](https://ccadb.my.salesforce-sites.com/mozilla/PublicIntermediateCertsRevokedWithPEMCSV)
has 3,140 rows and 3,138 distinct fingerprints, exactly the sorted
binary exclusions. All 3,125 nonempty PEMs matched their reported DER
hashes. The 15 empty fields coincide with the V5 gaps. Use the report's
serial together with the V5 parent's DER subject to locate a unique
issuer and serial pair in [Mozilla's supplement](https://github.com/mozilla/OneCRL-Tools/blob/cb60c50e40f4320d631b4cc36c12e7c4e0e2a41b/ccadb2OneCRL/prune/supplemental.json).
All 15 pairs matched. A numeric crt.sh archive ID locates a candidate.
Require SHA-256 of the entire decoded certificate to match the corresponding
[original line](../../crates/tls/tests/status/missing.sha256) before
checking any key or path. Names, serials and reported key identifiers
cannot substitute for the bytes.

| Line | Fingerprint prefix | crt.sh ID | DER bytes or failed response | Reported parent prefix |
| --- | --- | --- | --- | --- |
| 1 | 01f89711 | 8585944 | HTTP 404 | 6e32a35b |
| 2 | 0ab115de | 271418958 | 17,966 | 8fe4fb0a |
| 3 | 0f751035 | 507425109 | 19,894 | 8fe4fb0a |
| 4 | 3bf1e415 | 159384842 | 16,420 | b6f6559b |
| 5 | 43db658d | 7714552 | HTTP 404 | 18f1fc7f |
| 6 | 4874758d | 24491545 | HTTP 502 | 18f1fc7f |
| 7 | 7160a0d8 | 12625621 | HTTP 502 | 16af57a9 |
| 8 | 805a7b80 | 91478106 | 21,963 | 16af57a9 |
| 9 | 806a2aa7 | 87718153 | 11,968 | 18f1fc7f |
| 10 | 8e6930d7 | 10700546 | HTTP 404 | 18f1fc7f |
| 11 | 9c009ca2 | 12620974 | HTTP 502 | 16af57a9 |
| 12 | a90f97d6 | 91478107 | 22,349 | 16af57a9 |
| 13 | d852de5d | 72490942 | HTTP 429 | 18f1fc7f |
| 14 | f878b3df | 5674244 | 11,087 | 18f1fc7f |
| 15 | ff1dd21f | 73136199 | 14,364 | 18f1fc7f |

These responses describe this retrieval only. The seven gaps at this stage
are all reported expired and revoked. No conclusion about their signatures,
keys, actual constraints, alternative issuers or archive availability.

## Bayerische SSL-CA-2017-01

Line 4 is the only gap still within its listed dates. Serial
`15722c4538cde50e6cbf4f48f521c25bec9b5a5e` and the exact issuer name
also occur in [OneCRL](https://firefox.settings.services.mozilla.com/v1/buckets/security-state/collections/onecrl/records).
CCADB reports cessation of operation on December 30, 2019.
The certificate expires May 15, 2027 at 15:22:40 UTC. Its complete
SPKI hash matches the [fifth key exclusion](103-certificate-status.md#bayerische-ssl-ca-2017-01).
Its CA path length is zero. Its critical name constraints permit 681 DNS
entries, 34 IP entries and one directory name. The May 19 and June 14
siblings have 115 and 284 DNS entries respectively. The shared key
would have been insufficient to reconstruct these constraints.

Both QuoVadis Enterprise Trust CA 2 G3 intermediates have SPKI SHA-256
`53f97da3e2e0d8d3a007eecc2c95336736d5aea6ad23f962908138e0289a87a3`.
Under retained QuoVadis Root CA 2 G3, OpenSSL verified the CA at
1798000000 through each separately. Omitting the intermediate failed.
Only the 2016 intermediate (`174e1de7`, itself denied) verified at
1546300800. V5 names the 2020 replacement (`b6f6559b`), which was not
yet valid then and postdates the reported revocation. The two paths
demonstrate why the target certificate's own denial matters even when
a different intermediate can carry its signature.

## Scope of the path checks

At 1546300800 (January 1, 2019 UTC), OpenSSL also verified lines 2–3
directly under that retained root, 9, 14 and 15 under QuoVadis Root CA 3
and 8 and 12 under Baltimore CyberTrust Root. The latter two roots are
absent from the 112 input PEMs and were explicit historical references
only. At 1798000000 all seven failed with target expiry. These checks
omit revocation and CT, even for certificates already revoked in 2019.
They exercise CA paths without a TLS leaf, hostname or proof of possession.

Repeating the [exact-name screen](102-trial-review.md#alternate-certificates)
on 10,480 distinct DERs found no route to a retained root for the 11
dated-key certificates. Of the eight additions, only lines 2–4 reached
one by that test. Seven gaps, undisclosed issuers and other encodings
limit this result. No evidence here establishes fresh status, CT
inclusion, browser acceptance or readiness for a trial.

## Source pins

December 22 UTC response SHA-256 values. [CCADB terms](https://www.ccadb.org/rootstores/usage#ccadb-data-usage-terms)
and [CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt)
apply to CCADB data. No archive certificates are distributed here.

| Source | SHA-256 |
| --- | --- |
| [V5](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificateRecordsCSVFormatV5) | `cfe8d3ce23548ba6e9df497f5d7320fef659702c8cb8f7e73a4d457d265ad1d0` |
| CCADB revoked intermediates | `852672094ab90ca92c0dd952814871201a87446023ba85d4eb4a98e4eeb427cb` |
| Mozilla supplement, 166 entries | `048ec932d9ff975d40855b05abc0079e09c838e1b5d282995a3db048a798c4be` |
| OneCRL, 947 entries | `ae5cc2daa6e12e16932037df922501ea64c5d3c60d40715b1e8cf1ffe2295e01` |

All four [decade pins](102-trial-review.md#alternate-certificates) matched.
V5 changed again. Recomputing the two denial classes independently still
gave the [same binary digest](103-certificate-status.md#inputs-and-scope).
Keep the original comparison pinned. A OneCRL record match says nothing
about client enforcement or current status.

[ADR 303](303-ccadb-december.md) retains that snapshot as the baseline for three additional certificate denials.
