# 159 · Offline CRL staging

**2026-12-22 · M4 · F03, S04 · Manual maintenance only**

Ayan approved a separate manual pre-trial tool on the development Mac.
The [issuer check](../../maintenance/trial/issuers.py) handles supplied
bytes only. It has no retrieval, state, cache or browser interface.
[ADR 150](150-mac-crypto.md) remains a separate test with a linked
library. Keep [public admission](135-status-veto.md) closed.

## Inputs and result

`check_crl(role, raw, now)` takes one DER object strictly below 4 MiB
and a nonnegative integer Unix second. Only two roles select an issuer.

| Role | Fixed input | SHA-256 |
| --- | --- | --- |
| `rootca3` | [Amazon Root CA 3](../../tests/ct-reference/amazon-root-ca-3.der) | `18ce6cfe7bf14e60b2e347b8dfe868cb31d02ebb3ada271569f50343b46db3a4` |
| `e2m04` | [Amazon ECDSA 256 M04](../../crates/tls/tests/issuers/e2m04.der) | `d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d` |

[ADR 241](241-issuer-m04.md) replaced M03 with M04. The earlier evidence
used the M03 pin.

Pin the complete issuer before using its subject or public key. Require
a valid CA with certificate and CRL signing usage at the supplied second.
Reject a list issued before the CA became valid. Match the issuer name
in RFC 2253 form and the authority key identifier to the pinned signer.
Return only `issued` and `expires` in Unix seconds, the nonnegative
integer `number` and lowercase hexadecimal `sha256` of the input.
Raise `ValueError` on refusal. [ADR 167](167-crl-time.md) adds a
subclass for time and profile refusals after issuer authentication. Apply the [existing time bounds](112-issuer-status.md)
to the signed timestamps. The caller supplies the clock. This function
cannot detect rollback across calls or prove that a newer list is absent.

## How the check works

Use the installed Homebrew OpenSSL 3.6.2 command at a fixed path.
Check its version and library report. Trust the local installation and
checkout throughout the run. Replacing the executable between invocations
is outside this check. Run each command directly with a ten-second timeout,
C locale and empty OpenSSL configuration. Disable default CA locations.
Give the verifier only the pinned certificate via an anonymous pipe.
This avoids temporary CA files, ambient trust and a second path lookup
for the same certificate. No keychain or system evaluation API is needed.

Require both a zero exit and exactly `verify OK` on standard error.
Require the emitted DER to equal the complete supplied bytes. This
rejects trailing objects and alternate envelopes. Only then read the
OpenSSL report on those same immutable bytes. Accept the v2 ECDSA
SHA-256 profile with matching inner and outer algorithms, both updates,
and exactly two noncritical extensions, authority key identifier and
CRL number. Check both number displays. Allow no entries or distinct
positive serials with revocation dates through the issue second.
Reject entry extensions, extra list extensions, indirect, partitioned
and delta lists. Do not combine lists or infer broader coverage.

This profile can refuse valid lists, including ones with reason codes.
The command keeps ASN.1 decoding and signatures in OpenSSL without
linking another library. Its display can change and can hide encoding
details. The check cannot establish independent DER canonicality.
The input cap bounds list bytes. Expanded text, parsed entries and
subprocess memory cost more and have no separate measured peak here.

## Evidence boundary

The [replay](../verification/network.md#offline-crl-staging) uses fixed
synthetic signatures, dates and altered bytes. Report edits test scope
and number policy independently because changing a signed field in DER
would invalidate its signature first. No matching public CRL was tested.
An authentic list can revoke the selected certificate. Every path still
requires webpki checks, full authenticated coverage, CT and the remaining
[M4 controls](../gates.md#before-adding-network-privilege).
