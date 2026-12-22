# 102 · Independent pre-trial review

**2026-12-22 · M4 · F02–F03, S04 · Public use blocked**

Reviewed `05836287470b498d5f7b0f3fab00fba18f00ef02`. Keep the
[existing clock](093-live-broker.md#clock-and-trust-age), exclusions and
[activation gate](092-page-path.md#activation). No entitlement, trial,
distribution or change to trust. Repeat on the trial date. Extending the
clock now would give stale builds more time without verifying their paths.
See [commands](../verification/network.md#independent-pre-trial-checks)
and [results](../progress.md#independent-pre-trial-review).

## Address evidence

The [two IANA XML sources](052-special-addresses.md#registry-evidence)
retrieved at 20:55 UTC matched **both SHA-256 values** and update dates
there. Comparing every address in order, including terminated rows and
splitting the IPv4 NAT64 discovery pair, gave 26 IPv4 and 25 IPv6 prefixes
from 25 rows each. Global reachability was true for 14, false for 33,
N/A for two and blank for two. Neither protocol exceptions for loopback
nor more specific allocations, transition mechanisms or ULA routing notes
authorize HTTPS. All 51 remain excluded.

Compared the [test table](../../crates/resources/src/dns/tests/special.rs)
with the registry union, multicast and the IPv6 outer range using Python
`ipaddress`. All representable neighbors agreed, including overlaps. With four outer edges the table exercises 237 positions with
repeats (191 denials, 46 candidates). The literal, paired DNS and numeric
connector checks agree. A denied answer after a good one spoils both
families. The public scheduler separately refuses **all** literal hosts.

The [request](../../crates/resources/src/request.rs) checks every supplied
answer before selecting the first. [Sockets](../../crates/broker/src/sockets.rs)
recheck it and [transfer](../../crates/broker/src/driver.rs) checks the
reported peer before writing. The [macOS lookup](../../crates/broker/src/live/lookup/service.rs)
ends each family after a 10 ms quiet interval. A later answer can be missed.
No proof of complete DNS results, actual peer binding, VPN or encrypted DNS
behavior, network-specific translation or private routes in public space.

## Trust inputs

Public records retrieved at 20:55 UTC unless noted. Hashes below are SHA-256
of response bodies. Firefox source at `a7e2219c438f305ad65f3a031d2b8b63f5e55a9c`
is a source snapshot, without a claim about installed versions.

| Source | SHA-256 |
| --- | --- |
| [Mozilla policy 3.1](https://www.mozilla.org/en-US/about/governance/policies/security-group/certs/policy/#73-removals), effective July 1 | `954dc7a0e24d9aef79e0cf9ec9aae806a87812485c20a9d057244818133d16c4` |
| [CCADB Mozilla included PEM CSV](https://ccadb.my.salesforce-sites.com/mozilla/IncludedCACertificateReportPEMCSV) | `43be94ffafaf9546df3d1a43eb98787aa6ce2835d422e71a4b9c71c29eeff538` |
| [NSS certdata](https://github.com/mozilla-firefox/firefox/blob/a7e2219c438f305ad65f3a031d2b8b63f5e55a9c/security/nss/lib/ckfw/builtins/certdata.txt) | `6d177e33ab54b338edfee24dc3868585833636716a320a725137ab4a15927292` |
| [Firefox trust domain](https://github.com/mozilla-firefox/firefox/blob/a7e2219c438f305ad65f3a031d2b8b63f5e55a9c/security/certverifier/NSSCertDBTrustDomain.cpp#L1186-L1287) | `f4298e133030297b3bfe66be01c8d6d5953646c6754ed39a03a00ce5009402e3` |
| [webpki-roots source](https://github.com/rustls/webpki-roots/blob/7c519524794b4dda37463b33d81faf64f573e1d1/webpki-roots/src/lib.rs), also the [1.0.12 pin](https://github.com/rustls/webpki-roots/blob/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-roots/src/lib.rs) at 20:57 | `450571c348b121e61b516aaaaf3f3754354faabaf67f24b6bb3f18ca007b360b` |

The earlier CSV hash in [ADR 054](054-broker-trust.md#source-comparison)
differs. Recomputed DER fingerprints for all 167 rows. The same 112
Websites certificates match the compiled PEMs and generated subject and
SPKI contents byte for byte. All keys are distinct. Only TÜBİTAK has an
applied constraint (`*.tr` becomes the DNS subtree `.tr`). The [generator](https://github.com/rustls/webpki-roots/blob/7c519524794b4dda37463b33d81faf64f573e1d1/webpki-ccadb/src/lib.rs#L107-L126)
still has the 398-day inclusion grace period. The newer time type leaves
that rule unchanged. No conclusion about other CSV fields.

All 112 appear in the 113 NSS server-auth delegators. Only DigiCert Trusted
Root G4 (`552f7bdcf1a7af9e6ce672017f4f12abf77240c78e761ac203d1d9d20ac89988`)
is additional, with email-only CCADB trust. All four exact UTC cutoffs
match ADR 054. Firefox compares leaf issuance. The [filter](056-trust-filter.md#reviewed-inputs)
instead omits the other three keys entirely, including older issuances.
Their six certificate and key pins and the full 112-anchor snapshot matched.
Repeating that encoding on the remaining 109 gave
`426f75f36477a7dd48557b780ca31415e65cc9a9c7dd7c374fffc2a1b89b0745`.
Both public and ordinary identities matched this digest. The two
[historical paths](../verification/network.md#retained-root-paths)
terminate at Amazon Root CA 3
(`18ce6cfe7bf14e60b2e347b8dfe868cb31d02ebb3ada271569f50343b46db3a4`)
and TÜBİTAK
(`46edc3689046d53a453fb3104ab80dcaec658b2660ea1629dd7e867990648716`).
OpenSSL checked each against its single corresponding root. The separate
webpki cases also checked the externally applied constraint.

[Mozilla's transition schedule](https://wiki.mozilla.org/index.php?title=CA/Root_CA_Lifecycles&oldid=1257316)
(20:58 UTC, revision 1257316) lists 14 removals in 2026. None remain in
the 109. Izenpe still appears in the input but is filtered. **18 of 19**
fingerprints scheduled for April 15, 2027 remain. The other is a different
Firmaprofesional certificate using the excluded key. The clock closes
March 22, 2027 at 04:59 UTC. Reconcile scheduled removals before a renewal
would cross them. Immediate distrust overrides any schedule or local window.

## Alternate certificates

Compared [CCADB V5](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificateRecordsCSVFormatV5)
with the [public decade exports](https://www.ccadb.org/resources).
Recomputed the DER fingerprints and compared raw SPKI contents across
10,472 distinct certificates. Of the four dated keys, Izenpe and
Firmaprofesional each have another self-issued certificate, emSign G1
has no other match and DigiCert G4 has five cross-certificates. The
constrained TÜBİTAK key occurs only once.

For each of those 11 dated-key certificates, followed **every** exact DER
issuer-to-subject match recursively, stopping at repeated fingerprints.
No route reached a retained anchor, even ignoring signature, validity and
usage. This screens for possible connections under exact name matching.
It cannot validate a path or rule out undisclosed certificates, other name
or key encodings, or missing records. The filter governs anchors only.

| CCADB report | SHA-256 |
| --- | --- |
| V5, 10,499 rows, 10,487 distinct fingerprints | `95e803e8d023d6fde29065c24e1475b750683caa6d3197ab2baaeb521d7dcf35` |
| [1990s](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificatePEMsCSVFormat?NotBeforeDecade=1990) | `a1d2bbd5163b8eba74abe779246323fb266645fad65633fde8fcf05ff5570f14` |
| [2000s](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificatePEMsCSVFormat?NotBeforeDecade=2000) | `e1bf4395fa670e77ecc3b81b0baec437bbf624304c0b08c0b3d7a1e2cdeb849b` |
| [2010s](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificatePEMsCSVFormat?NotBeforeDecade=2010) | `561ecf4b23265ecbb54f7c8382f575c709884a4c40edc04f9927d03eafc11d3c` |
| [2020s](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificatePEMsCSVFormat?NotBeforeDecade=2020) | `aa3a336407c1caca76078ca08f811a2e7b9bea9cf8e99c0f5ba52d7c75932bdf` |

**15 V5 fingerprints lack exported DER.** All 15 are marked revoked.
Fourteen have expired. Bayerische SSL-CA-2017-01
(`3bf1e41503c7f023d0d4caffbe8e51262c2c7310bc6d96e8cc8d143a600aee80`)
has a listed expiry of May 15, 2027. The [2017 report](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificatePEMsCSVFormat?NotBeforeYear=2017)
also omitted it. No evidence it chains to a retained root. Resolve missing
records and current revocation policy before relying on the comparison.
[ADR 126](126-issuer-review.md) later matched eight exact certificates
from a separate archive and repeated this screen on 10,480 DERs.

## Dependency review

Repeated the [target inventory](054-broker-trust.md#candidate-dependency-inventory).
All 20 declared licenses agree. Every cached archive matched its lock
and live [sparse index](https://index.crates.io/config.json) checksum at
20:57 UTC, with no yanks. Unpacked files matched archive members. The
bundled roots license matched. Newer stable getrandom 0.4.4, spin 0.12.3
and wasmparser 0.264.0 are outside ring's 0.2.10 and Wasmi's 0.9 and 0.228.0
requirements respectively. No version or notice change.

Checked the 15 named-package records for these 20 crates in the
[RustSec database](https://github.com/RustSec/advisory-db/tree/29d9e4e844651b31bd6068413007e75158cdb6e4/crates)
(December 22, 13:01 UTC, [archive](https://codeload.github.com/RustSec/advisory-db/tar.gz/29d9e4e844651b31bd6068413007e75158cdb6e4)
SHA-256 `3fa73ef05412c69e3ecd42d4c508cca00f3a8538f33861f2ea34187bb86a17e2`).
No unresolved match by published ranges in this scope.

| Locked package | RustSec records and disposition |
| --- | --- |
| webpki-roots 1.0.12 | [2026-0381](https://rustsec.org/advisories/RUSTSEC-2026-0381.html), patched at 1.0.10. emSign ECC G3 is absent, separate from G1 above. |
| rustls-webpki 0.103.17 | [2026-0382](https://rustsec.org/advisories/RUSTSEC-2026-0382.html) patched in 0.103.16. [Eight key exclusions](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/verify_cert.rs#L930-L939). Also past fixes for 2023-0053 and 2026-0049, 0098, 0099 and 0104 covering path work, revocation and name constraints. |
| ring 0.17.14 | 2025-0009 fixed in 0.17.12, 0010 excludes 0.17+, 0007 withdrawn. |
| spin 0.9.9 | 2019-0013 and 2023-0031 fixed by 0.9.8, 2019-0031 withdrawn. |
| shlex 2.0.1 and untrusted 0.9.0 | 2024-0006 fixed in 1.3.0 and 2018-0001 in 0.6.2 respectively. |

[ring 0.17.14](https://static.crates.io/crates/ring/ring-0.17.14.crate)
(SHA-256 `a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7`)
alone reported a dirty packaging tree. Compared the
[recorded source](https://github.com/briansmith/ring/tree/2723abbca9e83347d82b056d5b239c6604f786df)
([archive](https://codeload.github.com/briansmith/ring/tar.gz/2723abbca9e83347d82b056d5b239c6604f786df)
SHA-256 `53b06a7b7af16bcf4111715a60ea7af4d37c158fbfb90b60309215b864cee7de`,
21:01–21:02 UTC) with all 391 packaged files. Of 282 shared paths, only Cargo.toml differed,
and Cargo.toml.orig matched upstream. Other additions were the lock, VCS
metadata and 106 pregenerated files. Regenerated all 11 Apple arm64
`ios64` assembly sources byte-identically on Linux. No proof of the exact
packaging environment, native objects or target binary. The [Wasmi README](https://github.com/wasmi-labs/wasmi/blob/73043945031ca07ab283bcad9d0d45c0c01cb4c7/README.md#security-audits)
lists audits for 0.31 and 0.36–0.38. It does not establish coverage of 2.0.6.
[ADR 105](105-audit-scope.md#original-reports) qualifies this README
range against the reports and adds release, advisory and signing evidence.

## Still blocking a trial

- Establish applicable audit coverage for the exact primitive and verifier
  versions and native build, interpreter, OS and signed artifacts. RustSec
  scope excludes other feeds, dev tools, toolchain and OS advisories.
- Review TLS state, key lifecycle and the compatibility limits in
  [ADR 040](040-tls-interop.md). The [verifier](../../crates/tls/src/certificate.rs)
  at this revision supplied no revocation options or path callback and
  checked no CT proofs. [ADR 103](103-certificate-status.md) adds a
  path callback and revisits the missing certificates.
  Resolve revocation, CT, alternate paths, emergency updates and in-window
  clock error. The two retained historical paths cover neither a current
  handshake nor public proof of possession.
- The [child loop](../../crates/broker/src/ipc/child.rs) redispatches
  redirects through its caller. The [dormant caller](../../crates/broker/src/live.rs)
  invokes `live::drive` with a fresh wall reading and public trust each
  time. The generic pipe can also accept synthetic drivers. Establish
  exclusive launch and that same call path in the signed target, including
  cancellation, real resolver, peer, TLS and response handling. Keep M2,
  N2–N3, S1–S3, B6 and the [other reviews](../gates.md#before-adding-network-privilege)
  open. No public use while evidence is missing.
