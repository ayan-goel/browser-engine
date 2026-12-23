# 127 · DHL issuer archive

**2026-12-22 · M4 · F03, S04 · Offline evidence only**

[ADR 126](126-issuer-review.md#locating-the-certificates) left seven gaps.
[DHL's superseded certificates](https://keyserver.dhl.com/certificates)
supply line 1 of the [original list](../../crates/tls/tests/status/missing.sha256).
That brings the cumulative count to nine exact matches. Preserve all 15
denials, the [CCADB comparison](103-certificate-status.md#inputs-and-scope),
trust set, clock and [activation gate](../gates.md#before-adding-network-privilege).
Keep this [replay](../verification/network.md#dhl-issuer-archive) independent
of the eight earlier downloads. A successful run covers only its three inputs.

## Exact match

Mozilla's [supplement](126-issuer-review.md#source-pins) identifies
DPDHL TLS CA I3 by Trusted Root CA G2 and serial
`46c74e0b17a96571c4b3512bc0f7`. The adjacent SHA2 certificate in DHL's
archive has the same dates and a different serial. Require SHA-256 of the
whole decoded DER before using OpenSSL. The archive ID 8585944 is only
a local filename here. No crt.sh request was needed.

| DHL PEM | Response SHA-256 | DER bytes | DER SHA-256 |
| --- | --- | --- | --- |
| [DPDHL TLS CA I3](https://keyserver.dhl.com/pki/I3/dpdhl_tls_i3_old20151003.crt) | `90dd46b798d052baa0d6b9839bf528997df3aa2a526dc0d487d15a9f4c05d2ab` | 7,684 | `01f8971121f4103d30be4235cd7dc0eee6c6ae12fca7750848ea0e2e13fc2428` |
| [Trusted Root CA G2](https://keyserver.dhl.com/pki/X3/trusted_root_ca_g2.crt) | `6f496369af1535440c2d3d2705298e69c4eb24fa2b4b2144a58386aa1cdfab2b` | 1,121 | `6e32a35b599e9087bb1ab35ce73022ec2e26af34be388919419c95700cd8e7fb` |
| [GlobalSign Root CA](https://keyserver.dhl.com/pki/X3/globalsign_root_ca.crt) | `92029169d7986a6517a895aab9fe9a917b4aa2770bb78d9b63d6dd330c95186c` | 889 | `ebd41040e4bb3ec742c9e381d31ef2a41a48b6685c96e7cef3c1df6cd4331c99` |

DPDHL's validity ran from July 9, 2015 to July 9, 2020. Its path length
limit is zero. Name constraints permit 329 DNS entries and two directory
names and exclude two IP ranges. These counts describe the certificate.
No leaf, hostname, constraint enforcement, CT or current status was tested.

## Path evidence

OpenSSL 3.0.13 verified the CA at 1546300800 under the single historical
GlobalSign root with Trusted Root CA G2 supplied as an intermediate.
Without that intermediate the issuer was missing (20 at depth zero).
At 1798000000 the target had expired (10 at depth zero). Both non-anchors
use SHA-1 with RSA. At the historical instant, authentication level 1
refused each separately as too weak (68 at depth zero). Keep this refusal
even if local defaults change. No revocation checks or browser acceptance.

Neither the DER subject nor the exported public key of any of these three
matched one of the 112 [input roots](102-trial-review.md#trust-inputs).
This comparison covers only those names and keys. It does not repeat
the 10,480-certificate screen or rule out alternative paths.

## Remaining gaps

The [January 2025 CCADB archive](https://github.com/crtsh/ccadb_data/tree/8227f1a3ad0a385e4bc27637c61ec1a94b0a6fb9/cmd/ski_spki/data)
has yearly PEM exports. Recomputed all DER hashes and matched the reported
fingerprints. The 1998 and 2012 files matched the DHL root and intermediate
byte for byte. None of the seven targets appeared in these five files.

| NotBefore year | Rows | Distinct | CSV SHA-256 |
| --- | --- | --- | --- |
| 1998 | 28 | 28 | `c3d1c916285ad4ab72f3906e68adb1e34014854630af784d4419f09a23e30637` |
| 2012 | 322 | 322 | `8265a8ec5842eb35d3775f348b6fd3b891625c550ac9eeadf2c8aa166a9f609e` |
| 2014 | 957 | 955 | `9d863209af13a20665ad0d06f0abed34b9263f30c4ed892defeac8356b147649` |
| 2015 | 561 | 561 | `02e4f675e9f40a1604e83b43a065869625a8db6514d3390658afd2187a53ac94` |
| 2016 | 424 | 423 | `bc4e94c51c432b920fd5737af8b05323988adbacd96f9041ec9428abe77e4b34` |

[Cloudflare's 2016 bundle](https://github.com/cloudflare/cfssl_trust/blob/c39b92dd7ee42dffddd82ede4bba31af80ee2508/int-bundle.crt)
also yielded no match among 279 PEMs, 152 distinct DERs. It predates
some issuances. Mozilla's [Dell](https://bugzilla.mozilla.org/show_bug.cgi?id=1329981)
and [Bavarian](https://bugzilla.mozilla.org/show_bug.cgi?id=1798526)
revocation reports identify records without supplying the certificates.
[Dell's 2018 hierarchy](https://pki.dell.com/) and the
[Bavarian infrastructure list](https://www.pki.bayern.de/infrapki/allg/caz/index.html)
did not identify the needed files. Leave lines **5, 6, 7, 10, 11 and 13**
unresolved. Their [archive identifiers](126-issuer-review.md#locating-the-certificates)
and the original negative results stand. No inference about availability
elsewhere, key reuse or path validity.

## Further offline comparison

A second December 22 review compared 5,328 distinct DER fingerprints
across the four snapshots below. Decode original PEMs using Python
`ssl.PEM_cert_to_DER_cert` and compare SHA-256 with the exact six
outstanding entries. None matched. The counts before deduplication
overlap and do not measure coverage of the issuer population.

| Archive | Certificates | Response SHA-256 |
| --- | --- | --- |
| [Helme, 2017](https://github.com/ScottHelme/Fetch-CCADB-Intermediates/blob/59f55f34ac9e3fcdfe57935ef1d9e8b7b37fea3c/intermediate-bundle.crt) | 2,582 | `b05f06e34aa5d7889e3e98104adc67e498eed3c6208aec3f989366a75a379494` |
| [Compact TLS snapshot](https://github.com/dimisik/compact_pq_tls1.3/blob/e65693fd3306796b75ab0dddc8eaeb57a04452b1/data/ccadb_intermediate_certs.csv) | 2,567 | `580b17d59784f4e46c0e5f2c819bdb67b2d5112793d1690653d27a477f243d69` |
| [Microsoft store research snapshot, 2016](https://github.com/pki-xs-analysis/cross-signing-analysis/blob/130c2b5144f79d77bb969a7336b3a3d866b2043e/data-import/stores/ms-ca/2016-11-17/1.ca) | 314 | `f313adfdb7e856166b2e4c304e1412a37021024db733bb7c4ef60c83d2b69c7f` |
| [Mozilla CRLite enrollment example](https://github.com/mozilla/crlite/blob/eb3b488875466f47d57dce10bc7a5fe1cce297e3/moz_kinto_publisher/example_enrolled.json) | 1,707 | `aa105bbc4c75f75bec097fd8f41b5536805b07b4f150365a4df6f6dec9f12a24` |

[Fides](https://github.com/zzma/ca-transparency) listed the fingerprints
without DER in its CA table. Retain the prior 9 of 15 exact matches and
all 15 exclusions. The missing entries are reported expired and revoked.
These snapshots cannot establish current revocation status.

Retain [CCADB attribution and terms](https://www.ccadb.org/rootstores/usage#ccadb-data-usage-terms)
and [CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt).
Record hashes and observations only. No archive bodies are redistributed.
