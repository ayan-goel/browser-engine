# 054 · Keep the fixed root set offline

**M4 assessment · 2026-12-22 · F03, S04 · Reviewed `1e4ce8d`**

Keep [ADR 040](040-tls-interop.md) for controlled tests only. **Do not take
the unchanged root set into a first public read.** Three compiled anchors
have issuance cutoffs that the data cannot express. For a first candidate,
prefer excluding those anchors entirely pending verified cutoff support.
This can reject older valid chains but avoids adding a certificate parser.
A version bump alone cannot enforce the dates. Keep system trust excluded.
This assessment changes no anchors or permissions.
[ADR 056](056-trust-filter.md) implements the conservative exclusion for
offline tests. The maintenance requirements below still apply.

[ADR 093](093-live-broker.md#clock-and-trust-age) limits a public child to 90
days after the comparison below.

## Source comparison

The [exact pin](../../crates/tls/Cargo.toml) is webpki-roots 1.0.12,
published November 10. The packaged generator and root source matched
[its recorded commit](https://github.com/rustls/webpki-roots/tree/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-roots).
The [upstream snapshot](https://github.com/rustls/webpki-roots/blob/7c519524794b4dda37463b33d81faf64f573e1d1/webpki-roots/src/lib.rs)
still had byte-identical root source. The [CCADB report](https://ccadb.my.salesforce-sites.com/mozilla/IncludedCACertificateReportPEMCSV)
retrieved December 22 at 04:59 UTC had SHA-256
`4a6ec758ddea2f62186daa73e3d74ba32f136e1b5f6e66ea3731e94bbd74330c`.
Of 167 rows, all 112 with Websites trust matched the compiled list by
certificate fingerprint, subject, public key and applied name constraints.
Only TÜBİTAK had a constraint, the DNS subtree `.tr`.

The [generator filter](https://github.com/rustls/webpki-roots/blob/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-ccadb/src/lib.rs#L107-L126)
retains a Websites root while the generation date precedes its TLS distrust
date plus 398 days. This does not expire the compiled entry. Firefox checks
the leaf's `notBefore` against the [built-in root cutoff](https://github.com/mozilla-firefox/firefox/blob/58d2c916b7bc1944b9cf34f0d74ce909fbe73e65/security/certverifier/NSSCertDBTrustDomain.cpp#L1186-L1287).
The [NSS source](https://github.com/mozilla-firefox/firefox/blob/58d2c916b7bc1944b9cf34f0d74ce909fbe73e65/security/nss/lib/ckfw/builtins/certdata.txt)
had 113 server-auth trusted delegators. Use its precise timestamps, since
the report gives dates only. Fingerprint prefixes below are for display.

| Root | SHA-256 prefix | Distrust leaves starting after (UTC) | Compiled |
| --- | --- | --- | --- |
| Izenpe.com | `2530CC8E98321502` | 2026-04-15 23:59:59 | Yes |
| Firmaprofesional CIF A62634068 | `57DE0583EFD2B26E` | 2026-08-06 07:01:00 | Yes |
| DigiCert Trusted Root G4 | `552F7BDCF1A7AF9E` | 2026-09-14 23:59:59 | No, email only in CCADB |
| emSign Root CA - G1 | `40F6AF0346A99AA1` | 2026-11-16 23:59:59 | Yes |

[Server authentication](../../crates/tls/src/certificate.rs) uses webpki for
server usage, path, system time and DNS name. At this revision it supplied neither
revocation options nor a path callback. [ADR 103](103-certificate-status.md)
adds the latter. The verifier checks [eight fixed distrusted keys](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/verify_cert.rs#L930-L939).
That list cannot enforce issuance dates, provide fresh revocation status or
establish certificate transparency (CT). This comparison tested data only.

## Candidate dependency inventory

[Locked](../../Cargo.lock) external packages for the [target trees](../verification/network.md#trust-maintenance)
with manifest licenses. The app's Rust reader and Wasm guest have zero
external Cargo packages. The [broker](../../crates/broker/Cargo.toml) and
[interpreter](039-wasmi.md) are separate candidates. Neither tree includes
the rustls test server, rcgen or QuickJS. The [eight fonts](021-cpu-paint.md#font-provenance)
carry OFL 1.1. This is a source inventory, without signed binary inspection.

| Component | Packages and declared licenses |
| --- | --- |
| Broker | ring 0.17.14 (Apache-2.0 AND ISC), rustls-webpki 0.103.17 and untrusted 0.9.0 (ISC), webpki-roots 1.0.12 ([CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt)) |
| Broker, MIT OR Apache-2.0 | rustls-pki-types 1.16.0, zeroize 1.9.2, cfg-if 1.0.5, getrandom 0.2.17 |
| Broker build, MIT OR Apache-2.0 | cc 1.15.0, find-msvc-tools 0.1.18, shlex 2.0.1 for ring's native build |
| Shared, MIT OR Apache-2.0 | libc 0.2.192 |
| Interpreter, MIT OR Apache-2.0 | wasmi, wasmi_core, wasmi_ir and wasmi_collections 2.0.6, bitflags 2.13.2 |
| Interpreter | spin 0.9.9 and libm 0.2.16 (MIT), wasmparser 0.228.0 (Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT) |

All 20 cached registry archives matched the lock and [crates.io index](https://doc.rust-lang.org/cargo/reference/registry-index.html)
checksums and were unyanked on December 22. Only getrandom, spin and
wasmparser had higher stable versions (0.4.4, 0.12.3 and 0.264.0).
Those fall outside ring's or Wasmi's declared ranges. Review through
their parents. Currency and checksums establish neither audit coverage
nor native toolchain suitability.

## Maintenance and scope

- **Before each proposed static trial**, assign a reviewer to repeat the
  [comparison](../verification/network.md#trust-maintenance) against current
  [Mozilla policy](https://www.mozilla.org/en-US/about/governance/policies/security-group/certs/policy/#73-removals),
  NSS, CCADB and upstream releases. Reconcile changes by full fingerprint
  and key, including alternate paths. Keep disputed trust out. Review clock,
  revocation, CT, protocol state, advisories, audit scope and target builds.
  Require offline evidence for a valid public path, constrained names and
  rejected paths with no GET. Verify only `drive` is reachable on every hop
  in the signed broker. The other [M4 gates](../gates.md#before-adding-network-privilege) still apply.
- **On distrust or an unresolved update**, suspend trials and retire affected
  builds immediately. Rebuild from reviewed inputs with the affected trust
  removed, rerun checks and verify replacement before resuming. Roll back
  code only with current trust or stay offline. No in-app update fetch,
  extra certificate lookup or new privilege.
- **Before distribution**, demonstrate monitored updates, authenticated
  delivery, stale-build refusal and emergency replacement on installed copies.
  Package required notices including the data license and ring's bundled
  notices. Verify OS support, signing, notarization, rollback and security
  reporting under [S04](../../SPEC.md#security). Owner approval remains separate.
