# 135 · Public certificate admission

**2026-12-22 · M4 · F03, S04 · Public use blocked**

[ADR 315](315-macos-trust.md) defines the current signed browser policy.
This record describes the earlier path.

[ADR 093](093-live-broker.md) selects `Trust::Public(Moment)` on every
[public hop](../../crates/broker/src/live.rs). Before this change the
TLS client applied the reviewed roots, path exclusions and checked time
but could return a session on the strength of the ordinary server checks.
A missing status verifier must itself prevent a public GET, even if
another activation guard is missed.

## Decision

Keep the interface and selection of trust sources unchanged. At the TLS
[Certificate message](../../crates/tls/src/certificate.rs), bind the
[additional check](../../crates/tls/src/certificate/admission.rs) to the
same identity and checked moment. Preserve the usage, validity, hostname,
signature algorithms and [per-candidate veto](103-certificate-status.md).
A missing issuer corpus still runs those checks so a name failure stays
distinct. Never accept a certificate-only result on this path.

Use the strict webpki CRL settings from [ADR 112](112-issuer-status.md).
Empty input yields unknown status. With lists, check every non-anchor,
deny unknown status and enforce signed expiry in the same path search.
Even a successful CRL check leaves CT unverified. [ADR 239](239-sct-verifier.md)
later added the CT check behind a log set that ordinary builds cannot
construct. The public proof type has no values. The public handshake accepts no verdict, log count, unchecked
time, issuer list or test root. The private checks take signed
test lists only in unit tests. No issuer corpus ships.

Map missing evidence to the existing certificate failure. An error
consumes the [handshake](../../crates/tls/src/handshake.rs) before
CertificateVerify, Finished or any application keys can be released.
Those protocol checks remain mandatory on every successful exchange.
[Transport](../../crates/transport/src/lib.rs) serializes its sole GET
only after receiving an authenticated session. The [dispatch loop](../../crates/broker/src/ipc/child.rs)
starts a fresh hop for each redirect and resource. No cache or retry.

Refusing before ClientHello would save work but conceal path and name
failures in the dormant component. A check only in the broker could
leave the TLS API able to release a public session. The chosen point
costs a certificate verification and does not prevent DNS, TCP or a
ClientHello if the separate activation gates are bypassed. It changes
neither controlled Mozilla nor explicit fixture trust.

## Redirect controls

An ordinary public connection cannot currently succeed to supply a
redirect. Start the [broker test](../../crates/broker/src/live/tests/preflight/redirect.rs)
with an explicit synthetic trust root and an in-memory reference peer.
Use its actual 302 to issue a new ticket with the same request identity.
Change the numeric address but hold the name and certificate chain fixed.
The second connection uses the dormant public driver's normal trust choice.
It must reject the private issuer or stop on cancellation before processing
the server flight. Both outcomes retire the exact hop without another GET.

The second rejection involves a private issuer. It cannot independently
establish that a publicly trusted chain would reach the status veto.
The TLS unit tests exercise that decision with a substituted root that
the production driver cannot supply. Neither test grants public access.

## What a positive case requires

- An approved, authenticated, bounded offline source covering each issuer
  on the selected path, with unambiguous scope, independently checked
  issue times, age, expiry and rollback refusal across restarts. The
  [synthetic limits](112-issuer-status.md#limits) still apply to the
  experiment. webpki discards thisUpdate and uses the first applicable
  list. Strict CRL settings alone cannot meet this requirement. Neither
  [retained public path](143-status-bundle.md#evidence-on-the-retained-paths)
  has a matching list or a leaf valid within the public clock window.
- A separately approved audited verifier for [embedded CT](113-ct-model.md#authenticated-integration).
  Bind evidence to the exact leaf and issuer from the same webpki path,
  hostname and instant. Authenticate log keys, eligibility, operator
  history, list freshness and rollback protection. Neither SCT metadata
  nor the [historical reference](121-ct-reference.md) can issue proof.
- Independent positive and negative controls on the intended broker,
  including changed paths on redirects, stale evidence and cancellation.
  Verify no GET on refusal and no side requests, ambient trust or
  persistent browsing metadata. The [activation gates](../gates.md#before-adding-network-privilege)
  and the [platform decision](103-certificate-status.md#proposed-owner-decision)
  remain open.
