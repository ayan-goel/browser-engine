# 121 · Historical embedded SCT signatures

**2026-12-22 · M4 · F03, S04 · Linux reference only, public use blocked**

The [count model](113-ct-model.md) cannot distinguish real signed
certificate timestamps (SCTs) from copied metadata. Use a [standalone
test](../../tests/ct-reference/run.sh) with the host's OpenSSL 3 CT API.
It exercises the existing Amazon leaf without a TLS peer. This costs a
separate Linux toolchain and gives no runtime protection. Keep it outside
Cargo, app recipes and the broker. Preserve [ADR 103](103-certificate-status.md)
including path exclusions, the owner decision and all activation conditions.

[ADR 150](150-mac-crypto.md) reuses these C sources in a separate
Apple Silicon experiment. The Linux syscall trace applies here only.

## What authenticates the inputs

1. Pin the [existing DER fixtures](../verification/network.md#retained-root-paths)
   and [two additional files](../../tests/ct-reference/SHA256SUMS). The sole
   trust input is Amazon Root CA 3 from the [webpki-roots 1.0.12 comment](https://github.com/rustls/webpki-roots/blob/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-roots/src/lib.rs#L317-L338).
   Convert just its PEM with `openssl x509 -outform DER` and compare the
   entire certificate fingerprint against that comment. Keep the
   [CDLA-Permissive-2.0 text](../../crates/tls/CDLA-Permissive-2.0.txt)
   with the data. The [Amazon pair](../../crates/tls/tests/chains/amazon/LICENSE)
   uses ISC. The unrelated TÜBİTAK inputs use CDLA-Permissive-2.0.
2. [Verify the server path](../../tests/ct-reference/main.c) with strict
   X.509 checks, server purpose and SAN hostname at Unix second 1740304936.
   Require the exact leaf, M03 intermediate and root objects in order.
   No default store, ambient configuration, downloads or other anchors.
   The CA signature covers the embedded log IDs in this particular leaf.
3. Use the three public keys from Firefox 136
   [CTKnownLogs.h](https://github.com/mozilla-firefox/firefox/blob/66c7d3cb13852b745e600b7080e3ecccc40ead23/security/ct/CTKnownLogs.h)
   (SHA-256 `747b4190b6459358f37f9c5f28c83f0b0ab8cfc098800c90ae6ca559b45bc03c`).
   Re-encode only the 91-byte SPKIs in [OpenSSL format](../../tests/ct-reference/logs.cnf),
   retaining the [MPL 2.0](https://mozilla.org/MPL/2.0/) notice.
   Match each [RFC 6962 log ID](https://www.rfc-editor.org/rfc/rfc6962#section-3.2)
   to SHA-256 of that key and require OpenSSL to resolve it to the
   expected entry. Then require a valid signature for each precertificate.
   This binds key bytes to the CA-signed identifiers under the pinned root.
   The names come from the reviewed source. Neither the CA nor this test
   authenticates operator history, program approval or list freshness.

| Firefox source lines | Log | SHA-256 of DER SPKI |
| --- | --- | --- |
| 44–53 | Argon2025h1 | `4e75a3275c9a10c3385b6cd4df3f52eb1df0e08e1b8d69c0b1fa64b1629a39df` |
| 164–173 | Wyvern2025h1 | `7320220f08168af9f3c4a68b0ab26a9a4a00eef577858a084d0500d4a5424459` |
| 144–153 | Yeti2025 | `7d591e12e1782a7b1c61677c5efdf8d0875c14a04e959eb9032fd90e8c2e79b8` |

[Chrome's list terms](https://googlechrome.github.io/CertificateTransparency/log_lists.html#acceptable-use-policy)
require written permission for enforcement in other TLS clients. During
review, Chrome's signed all-logs snapshot 101.7 verified against its
published key but lacked these three IDs. No Chrome data ships here.
A pinned source and checksum assume a trusted review and unchanged
checkout. They supply no authenticated update or rollback mechanism.

## Scope of the reference

[OpenSSL](https://github.com/openssl/openssl/blob/openssl-3.0.13/crypto/ct/ct_sct.c#L290-L379)
owns extraction, precertificate processing, issuer binding and signature
verification. Require the [embedded source](https://github.com/openssl/openssl/blob/openssl-3.0.13/crypto/ct/ct_x509v3.c#L49-L61)
and precertificate type. Check each result and status, since the list
API can succeed on zero entries. Override the [default five-minute
allowance](https://github.com/openssl/openssl/blob/openssl-3.0.13/crypto/ct/ct_policy.c#L18-L45)
with the same historical instant in milliseconds. The [controls](../../tests/ct-reference/embedded.c)
swap signatures between separately decoded SCTs without editing a
certificate. This isolates signature rejection from path failure.
An invalid status alone cannot diagnose the cause on arbitrary input.

[ADR 239](239-sct-verifier.md) later added the reconstruction to the TLS
crate as an offline component, checked against this reference. The conflict
with ADR 013 described here still needs an owner decision before live use.

**No approved audited option identified in the locked scope.**
[webpki 0.103.17](113-ct-model.md#authenticated-integration) discards
the signatures. Its [generic verifier](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/end_entity.rs#L138-L170)
uses the end entity's key. ring 0.17.14 provides primitives. Neither
supplies embedded precertificate verification. Doing the reconstruction
here would cross [ADR 013](013-one-engine.md). The [audit review](105-audit-scope.md#original-reports)
does not establish coverage of these versions or this OpenSSL CT path.
OpenSSL is a separate Apache-2.0 system tool. Its [release policy](https://openssl-library.org/policies/releasestrat/)
documents same-major ABI compatibility and the end of ordinary upstream
3.0 support. No distro patch audit, vendor support determination, FIPS
claim or approval to add it to the product.

A valid timestamp is a promise to log. No inclusion proof, real-time
status, policy verdict, handshake binding or enforcement on redirects
was tested. The [Linux replay](../verification/network.md#historical-ct-reference)
observes system calls on these inputs only. It supplies no sandbox,
cancellation, resource or zero-GET proof for a broker. Keep
[authenticated integration](113-ct-model.md#authenticated-integration)
and [M4](../gates.md#before-adding-network-privilege) open.
