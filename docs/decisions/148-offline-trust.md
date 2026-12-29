# 148 · Offline Apple trust study

**2026-12-22 · M4 · F03, S04 · Test only, public use blocked**

[ADR 315](315-macos-trust.md) defines the current signed browser policy.
This record describes the earlier path.

At 20:38 ET Ayan approved the [offline experiment](103-certificate-status.md#proposed-owner-decision)
only. Keep [public certificate admission](135-status-veto.md) unchanged.
No system trust evaluation enters the TLS library, browser or broker. No live
connection, download, update feed, privileged service, trust exception,
account, keychain API or change to system policy.

## Bind the input before testing the veto

Use the [historical Amazon inputs](121-ct-reference.md#what-authenticates-the-inputs).
An opt-in [runner](../../tests/offline-trust/run.sh) adds a private
[test module](../../tests/offline-trust/fixture.rs) to a temporary copy of
the TLS path tests. This costs a separate build but reuses the real
[reviewed anchors](056-trust-filter.md), webpki server verification,
name and [path exclusions](103-certificate-status.md) without exposing a
test clock or root override. The historical instant is outside the
public broker clock contract. No handshake or public trust decision runs.

Require the reviewed root DER to yield webpki's selected anchor. Only
one intermediate is offered. Missing and substituted issuers stop at
webpki. Do not send incomplete paths to the OS. Compile the three DER
values, hostname and Unix second directly into the disposable Swift
client. Negative controls change only the hostname or the time after
the good path has passed. They cannot supply trust.

The separate [libcrypto experiment](150-mac-crypto.md) exercises
signed fields directly on fixtures. It does not change the scope or
result of this platform study.

## System boundary

Check only the installed SDK's public Security.framework headers.

- In `SecPolicy.h`, use SSL server identity plus
  `kSecRevocationUseAnyAvailableMethod`,
  `kSecRevocationNetworkAccessDisabled` and
  `kSecRevocationRequirePositiveResponse`. The network flag covers
  revocation and issuer fetching. Locally cached responses may participate.
- In `SecTrust.h`, set only the supplied root as anchor on each new trust
  object and require anchor-only evaluation. Set the date, disable
  network fetching and require successful readback of false before
  evaluation or any result query. The fetch setter alone addresses
  missing intermediates. Stop on configuration failure. Compare the
  verification time and the entire evaluated DER sequence including
  the anchor, even on refusal.
- Read only documented results. The reproduction requires refusal.
  Any success, explicit trust or result outside the
  [two recorded refusal patterns](../progress.md#offline-refusal-reasons)
  stops the test.
  [CT qualification](https://developer.apple.com/documentation/security/ksectrustcertificatetransparency)
  needs the actual Boolean true. A success code, SCT count, missing
  value or numeric one cannot establish it. Keep
  [revocation checked](https://developer.apple.com/documentation/security/ksectrustrevocationchecked)
  and the earliest possible change date separate from CT.

The caller runs ad hoc signed under App Sandbox alone. The system
trust daemon runs outside that sandbox. The SDK notes under
`SecTrustSetKeychains` that evaluation can search user and system
stores. Exact DER matching detects substitution but cannot demonstrate
absence of searches, cached state, policy exceptions, persistence,
service traffic or work after the caller exits. No attempt to inspect
or alter those stores, the daemon or the OS clock.

Neither aggregate result authenticates issuer-by-issuer scope, issue
time, age or rollback resistance. The CT field cannot provide per-SCT
verification receipts, authenticated operator and log history, list
freshness or inclusion proofs. Keep the [Linux reference](121-ct-reference.md),
[synthetic status](112-issuer-status.md) and [count model](113-ct-model.md)
independent. No combination of these observations can construct public
evidence or close a [gate](../gates.md#before-adding-network-privilege).
