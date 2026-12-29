# 315 · Public HTTPS with macOS trust

**2026-12-28 · M4 · F03, S01–S04**

Ayan asked for ordinary public HTTPS coverage. The [list-based build](311-reusable-https.md)
required individual publisher integrations. Many authorities publish
hundreds of partitions. [Compact filters](313-compact-revocations.md)
remain an offline experiment. The private Mac browser now uses the system
SSL server policy for every site.

The confirmed network worker runs webpki with the reviewed roots, time,
DNS name, key usage, signatures and exclusions. It hands only the selected
leaf and intermediates to a fresh [SecTrust](https://developer.apple.com/documentation/security/sectrust)
object with the same server name. Require system acceptance without an
explicit trust override and a positive
[CT result](https://developer.apple.com/documentation/security/ksectrustcertificatetransparency).
Compare each certificate exactly and require the same root subject and
public key. A path difference fails, even if both paths would be valid.
Keep the TLS CertificateVerify and Finished checks before sending a GET.

Apply [network-disabled revocation](https://developer.apple.com/documentation/security/ksecrevocationnetworkaccessdisabled)
and turn off missing issuer downloads with
[SecTrustSetNetworkFetchAllowed](https://developer.apple.com/documentation/security/sectrustsetnetworkfetchallowed).
Read the setting back before evaluation. No application-managed OCSP or
publisher requests. Existing publisher timers and private records stay
untouched. The OS may consult its system trust services and local caches.

**Revocation tradeoff.** Known revocations rejected by macOS or the
compiled exclusions still block the page. A missing cached revocation
answer need not fail system policy. This replaces the fresh positive
per-issuer requirement of [135](135-status-veto.md) and the private CT
snapshot for the signed app. It cannot prove when each issuer last
published a list. The [historical experiment](148-offline-trust.md)
continues to require a positive response. Neither verifier retries a
failed page under a less restrictive policy.
