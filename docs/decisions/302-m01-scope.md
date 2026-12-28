# 302 · Match a critical M01 issuing distribution point

**2026-12-27 · M4 · F03, S01–S04, V01–V04 · One manual retry authorized after verification**

The second [evidence batch](258-first-load-answers.md) reached all five
sources. The M01 list's signature and dates passed but its profile
included a critical issuing distribution point (IDP). The old check
allowed only a key identifier and number. The list was discarded.
The private receipt identifies the extension but cannot prove its value.
No snapshot or trial bundle resulted.

## Scope

[RFC 5280 §4.2.1.13](https://www.rfc-editor.org/rfc/rfc5280#section-4.2.1.13)
defines the distribution point in the certificate.
[§5.2.5](https://www.rfc-editor.org/rfc/rfc5280#section-5.2.5) makes
the IDP critical and requires identical naming. An unsupported scope
leaves status unknown. Apply the issuer, name, certificate type and
all-reasons checks of [§6.3.3](https://www.rfc-editor.org/rfc/rfc5280#section-6.3.3)
in addition to the existing signature, issuer, freshness and number
checks. Use a deliberately narrow subset.

- Keep the direct full-list profile. Only the pinned M01 issuer may
  use the additional critical IDP for this page. Require one full
  name with the exact URI encoded in the reviewed leaf. Never fetch
  a URL learned from a certificate or a list.
- Permit no scope flags or only canonical onlyContainsUserCerts TRUE.
  Reject missing names, relative names, additional names, CA-only or
  attribute-only status, indirect lists, reason partitions, deltas,
  noncritical IDPs, duplicate fields and explicit default flags.
- Require one matching direct certificate point. No reason mask or
  separate CRL issuer. Require a v3 end entity with absent basic
  constraints or the canonical empty sequence. The root list must
  remain issuer-wide. Unsupported combinations stop the load.

The [maintenance reader](../../maintenance/trial/scope.py) checks exact
DER after OpenSSL verifies the list, then reconciles the display with
that decision. Matching formatted text alone cannot establish encoding.
The one-time command also checks the preflight leaf's reviewed digest
and signed point before reserving an attempt. It never stores the leaf.
A normal refresh without that preflight cannot stage a scoped list.

The [browser](../../crates/tls/src/certificate/signed/scope.rs) independently
requires that same exact point. Require webpki to retain the same IDP
bytes and enforce its normal chain, name, revocation and unknown-status
policy. Require a positive match on the actual TLS leaf even when a
library could decide from the issuer alone. Failure at any layer is
terminal. This can reject an otherwise valid list with additional names
or an unnamed scope. Do not remove the extension or substitute a
different list.

## One-time spacing decision

At 20:06 Pacific on December 27 the owner authorized one new attempt
after implementation, review, both suites and merge. Under the existing
private directory lock, require the exact failed attempt at 04:04:18
UTC on December 28, zero snapshots and a later second still within
that attempt's day. Atomically replace that timestamp before the first
publisher request. A failure, interruption or restart cannot spend the
exception again. Keep ordinary reservations and rollback checks intact.

Repeat all other [preflight steps](../trial-day.md#before-each-batch).
The phone clock and certificate checks must be fresh. This decision
permits no script, new source, signing shortcut, public load or additional
retry. The [separate approvals](301-trial-signing-consent.md) remain.

See [checks](../verification/network.md#m01-scope-and-retry) and
[results](../progress.md#m01-list-scope).
