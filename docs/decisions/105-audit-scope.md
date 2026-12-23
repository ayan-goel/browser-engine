# 105 · Audit coverage for a first static read

**2026-12-22 · M4 · A03, F03, S04 · Public use blocked**

At `258b29d` the public reports below establish **historical review only**.
None identifies the exact candidate libraries and Apple Silicon build.
This extends [ADR 102](102-trial-review.md#dependency-review) and narrows
its Wasmi summary. No claim that a private review does or does not exist.

[Owner direction](013-one-engine.md) requires audited primitives and
certificate validation while this project owns TLS. Evaluating ring and
webpki does not certify either. [Wasmi approval](039-wasmi.md) covers only
isolation of the project's renderer. Its assurance belongs to the trusted
worker review, separate from F03. [Local signing](100-local-identity.md)
covers offline sandbox tests. None of these decisions clears
[activation](092-page-path.md#activation) or distribution.

## Original reports

- [Cure53 TLS-01](https://cure53.de/pentest-report_rustls.pdf), June 15,
  2020, pp. 3, 5–7. WP1 names rustls 0.16.0 or newer. WP2 names
  briansmith/ring and briansmith/webpki **without versions or commits**.
  The report describes hostname review and selected work including AES-GCM,
  HKDF, RSA and ECDSA. Its explicit curve agreement example is X25519.
  It does not establish coverage of this P-256 exchange, every selected
  primitive or Apple arm64 implementation. The [Rustls fork](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/README.md)
  starts at 0.100.0. The rustls protocol review does not transfer to our
  client. Here rustls is a test peer.
- [SRLabs v1.3](https://github.com/wasmi-labs/wasmi/blob/73043945031ca07ab283bcad9d0d45c0c01cb4c7/resources/audit-2023-12-20.pdf),
  December 20, 2023, p. 2. Manual and differential execution and gas checks
  under Substrate contracts pallet restrictions. The report names
  [v0.31.0](https://github.com/wasmi-labs/wasmi/releases/tag/v0.31.0).
  The tag resolved to `983ef37b3e2acf38a898e191c9bbbd2bc2c05da7`
  on this review date. The PDF gives no commit.
- [Runtime Verification](https://github.com/wasmi-labs/wasmi/blob/73043945031ca07ab283bcad9d0d45c0c01cb4c7/resources/audit-2024-11-27.pdf),
  November 27, 2024, pp. 10 and 44. Stellar's target was v0.36.0
  at `02621ad7a7f769dc97524075a693cc96e2049cb5` (tag matched),
  focused on translation and execution. Includes review of fixes in
  0.36.1–5 and execution fuzzing on 0.37.x. The two named fuzz hosts
  were AMD Ryzen machines. The [maintainer table](https://github.com/wasmi-labs/wasmi#security-audits)
  spans 0.36.0–0.38.0. Do not infer full 0.38 coverage from that range
  or extend it to 2.0.6, the Rust host, compiled guest or Darwin sandbox.

SHA-256 of the three reports retrieved December 22 UTC follows.

```text
efcdebb14b46dfb369345e8860968a11d1ee0e3f48b9ae825c0aafe827bc6c5c  Cure53
f96f2e8ee314399cf5f4ef48f3f1e028ac84606dde880d2e56e3a2fdaf3d5f93  SRLabs
23bd0701fd732d987fdf7e6083d5d9025ccaffa267dda195de85b2c4b41807d1  Runtime Verification
```

## Candidate sources

The [offline inventory](../../tests/audit-scope/reviewed.txt) pins roles,
features and archive SHA-256. Six cached archives matched the crates.io
index, each the highest unyanked stable version for its name on December 22.
Compared regular files within the corresponding upstream source directories.
All six original manifests matched. Cargo normalizes the packaged manifests.

| Package and publication | Recorded revision and source comparison | Target scope |
| --- | --- | --- |
| [ring 0.17.14](https://index.crates.io/ri/ng/ring), 2025-03-11 | [2723abbca9e83347d82b056d5b239c6604f786df](https://github.com/briansmith/ring/commit/2723abbca9e83347d82b056d5b239c6604f786df), **dirty**. Repeated ADR 102's comparison of 391 files. Only the manifest differed among 282 shared paths. | Broker, default, alloc and dev_urandom_fallback. ADR 102 reproduced 11 ios64 assembly inputs. Neither check identifies native objects, target compiler output or the executing image. |
| [rustls-webpki 0.103.17](https://index.crates.io/ru/st/rustls-webpki), 2026-11-12 | [7d4f8d83cc13d3f4169ef774aebb6319a376e000](https://github.com/rustls/webpki/releases/tag/v/0.103.17), tag matched. All 31 packaged src files matched. | Broker, default, alloc, ring and std. [Validation](../../crates/tls/src/certificate.rs) checks server usage, time, DNS name and proof. The release adds SCT accessors. We still have no CT checks, revocation options or path callback. |
| [Wasmi 2.0.6](https://index.crates.io/wa/sm/wasmi), 2026-12-11 | [73043945031ca07ab283bcad9d0d45c0c01cb4c7](https://github.com/wasmi-labs/wasmi/releases/tag/v2.0.6), tag matched. All 163 packaged src files across wasmi, core, ir and collections matched. Each README matched the root copy. | Native [isolator](../../crates/isolator/src/lib.rs), embedded, stable, std, validate, extra-checks, portable-dispatch and prefer-btree-collections. No SIMD, memory64, WASI or imports. Guest target wasm32-unknown-unknown. |

Compared the [ring archive from ADR 102](102-trial-review.md#dependency-review)
and these tag archives. Each archive's commit metadata matched the recorded
revision. The [crates.io VCS file](https://doc.rust-lang.org/cargo/commands/cargo-package.html#cargo_vcs_infojson-format)
is a packaging claim, with no cryptographic binding to the source repository.

| Upstream archive | SHA-256 |
| --- | --- |
| [rustls-webpki](https://codeload.github.com/rustls/webpki/tar.gz/refs/tags/v/0.103.17) | `97a0be2b1260e3ef079940adad9bb49877d251d0e05db51291e857cb180d88b3` |
| [Wasmi](https://codeload.github.com/wasmi-labs/wasmi/tar.gz/refs/tags/v2.0.6) | `109f473e5411b9dba7448009a0ffb3368ac12a313d56bf243c2e4d224d405945` |

The [broker manifest](../../crates/broker/Cargo.toml) adds no dependencies
through its dormant executable feature. The inventory excludes dev edges.
The [signed fixture](../../crates/platform-macos/Broker/package.sh) actually
uses the public-broker **example** with synthetic trust and a reference
[peer](../../crates/tls/tests/support/mod.rs). Including dev edges adds
rustls 0.23.49 and rcgen 0.13.2. Do not substitute its graph
or successful exchanges for evidence of the dormant binary.

[ADR 114](114-audit-evidence.md) adds a repeatable comparison of all
unpacked registry files and records Linux compiler inputs separately.
[ADR 139](139-apple-inputs.md) adds Apple release observations and
individual native object identities for a separate library replay.
The [later path callback](103-certificate-status.md) changes the local
verifier integration described above. These changes do not extend report coverage.

## Maintenance and advisory gaps

Checked the three maintainer policies, releases, repository advisories,
GitHub's global Rust advisory records and [RustSec](https://github.com/RustSec/advisory-db/tree/29d9e4e844651b31bd6068413007e75158cdb6e4/crates)
at 21:24–21:27 UTC. No outstanding match by the published ranges checked.
These sources overlap and differ. A clean result cannot establish audit scope.

- [ring](https://github.com/briansmith/ring/security/policy) supports the
  latest release. [0.17.15 is TBD](https://github.com/briansmith/ring/blob/main/RELEASES.md).
  The [maintainer](https://github.com/briansmith/ring#toolchains--targets)
  cautions about compiler and target differences. RustSec's three entries
  agree with [ADR 102](102-trial-review.md#dependency-review). GitHub lists
  [one withdrawal](https://github.com/advisories/GHSA-c86p-w88r-qvqr)
  and [a fix at 0.17.12](https://github.com/advisories/GHSA-4p46-pwfr-66x6).
- [rustls-webpki policy](https://github.com/rustls/webpki/security/policy)
  backports only while the **original compatible release** is under two
  years old. The index dates 0.103.0 to February 24, 2025, 13:58:32 UTC.
  Reassess **before February 24, 2027**, even though the [root window](093-live-broker.md#clock-and-trust-age)
  extends to March 22. The runtime clock does not enforce the
  backport policy. The five globally reviewed GitHub entries are covered by
  the earlier fixes in ADR 102. RustSec also has [2026-0382](https://rustsec.org/advisories/RUSTSEC-2026-0382.html),
  fixed at 0.103.16 on this line. 0.104.0-alpha.9 is a prerelease.
- [Wasmi's policy](https://github.com/wasmi-labs/wasmi/security/policy)
  describes reporting without a dated backport promise. RustSec had no
  entries for these four names. The [maintainer notices](https://github.com/wasmi-labs/wasmi/security/advisories)
  include [CVE-2024-28123](https://github.com/advisories/GHSA-75jp-vq8x-h4cq)
  through 0.31.0, [CVE-2025-66627](https://github.com/advisories/GHSA-g4v2-cjqp-rfmq)
  with fixes including 1.0.1, and [GHSA-qrr7-2g7f-r9rg](https://github.com/wasmi-labs/wasmi/security/advisories/GHSA-qrr7-2g7f-r9rg)
  for wasmi and wasmi_ir 2.0.0-beta.4 through 2.0.2, patched in 2.0.3.
  The last was absent from the global reviewed results. Versions 2.0.0–2.0.2
  were yanked for wasmi but remained available for [wasmi_ir](https://index.crates.io/wa/sm/wasmi_ir).
  Check both feeds even with SIMD off. The 2.0.6 release includes a fuel handling change.
  Requalify fuel and traps on any upgrade.

## Signed build and closure

The [recorded checks](../progress.md#signed-page-composition) ran on
arm64 macOS 27.2.1. The 14.0 deployment target gives no evidence of tests on 14.0.
[Apple's release list](https://support.apple.com/en-us/100100) shows 27.3
and 27.3.1 on December 14 and 21. [Apple's 27.3.1 notice](https://support.apple.com/en-us/150285)
addresses BoringSSL and WebKit. It establishes no fix or affected range
for the pinned Rust crates. No installed OS check here.

The verification toolchain, Rust 1.88.0, falls outside
[Rust's stable security support](https://rust-lang.org/policies/security/). The [stable manifest](https://static.rust-lang.org/dist/channel-rust-stable.toml)
dated November 27 lists 1.100.1. Reconcile OS, SDK, Rust and Clang updates,
then rerun on a supported target toolchain before relying on that evidence.
No compiler or OS upgrade in this review.

[Local composition](../../tests/composition/run.sh) seals two tools,
two services and the client inside out. The [checks](../../tests/composition/verify.py)
require App Sandbox everywhere and inheritance only on the tools. Ad hoc
pairing assumes a trusted bundle. [Development signing](../../crates/platform-macos/Pages/signing.sh)
adds a leaf and team check to ID and UUID pairing, with hardened runtime
and no timestamp. [CDHashes](https://developer.apple.com/documentation/technotes/tn3126-inside-code-signing-hashes)
identify signed code per architecture. They do not identify its source
or bind a later path launch. [Apple's static validation](https://developer.apple.com/documentation/security/secstaticcodecheckvalidity(_:_:_:))
assumes unchanged code. Neither a development signature nor
[notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)
constitutes an independent library audit.

[ADR 149](149-personal-audit.md) supersedes the reviewer and commissioning
requirement in item 1 for personal use. Retain the coverage and target checks.

1. Obtain reports with explicit source, features, target and exclusions.
   If a baseline can be identified, have an independent reviewer account
   for all changes and uncovered paths through the pinned artifacts.
   Otherwise commission a scoped review or seek owner direction on a
   separately reviewed replacement. No inference from an unversioned
   baseline, rollback to older audited versions or library substitution here.
2. Include the [TLS profile](040-tls-interop.md), system entropy, P-256,
   SHA-256, HMAC, HKDF, AES-GCM, signature verification and path policy,
   native build inputs, and separately the interpreter, wrapper and guest.
   Record toolchain, flags, target, object and guest digests, final slices,
   signed identities by role and remediation evidence without signer data.
3. Establish path integrity through execution or redesign the [launch](086-production-launch.md#prove-which-tool-runs).
   Repeat denials, resource and Stop checks on the actual candidate. Keep
   [trust and protocol blockers](102-trial-review.md#still-blocking-a-trial),
   [M4](../gates.md#before-adding-network-privilege) and [S04](054-broker-trust.md#maintenance-and-scope)
   open. [Recheck](../verification/network.md#audit-coverage) on changes
   and before a trial. Stay offline while evidence is missing.
