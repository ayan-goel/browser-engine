# 237 · Search for a CT publication statement

**2026-12-23 · M4 · F03, S03–S04 · No qualifying source found**

At 14:04 ET on 2026-12-23 Ayan approved looking beyond the
[fixed sources](160-trial-maintenance.md) for the statement that
[ADR 162](162-ct-age.md) requires. It must be authenticated by Apple,
name the SHA-256 of the exact list bytes and give the UTC time or bounds
of that revision's publication. This was research only. No list, CRL,
asset or catalog was downloaded, and the approval adds no fetch target.

## Answer

**No.** None of the sources reviewed supplies such a statement. None
names a SHA-256 of the published JSON. This covers the public pages and
Mac paths below. It cannot exclude an unpublished or undiscovered source.

A second obstacle is independent of authentication. A third party reports
that version 525, the version seen in our [first batch](../progress.md#manual-trial-evidence),
was last modified on 2026-10-15. If so, it was already 69 days old on
2026-12-23. The seven-day limit would refuse it even with perfect evidence.

## Candidates

| Source | Authentication | What it binds | Time | ADR 162 |
| --- | --- | --- | --- | --- |
| [CT policy](https://github.com/apple/apple-root-program/blob/main/ct/ct-policy.md) and [log program](https://github.com/apple/apple-root-program/blob/main/ct/ct-log-program.md), version 1.1 | Apple's GitHub organization over HTTPS. The commits publishing 1.1 are unsigned | The policy text, with a link to the current list. No list version or digest | Policy date only, 2026-11-05 | No |
| [Support article 103214](https://support.apple.com/en-us/103214) | HTTPS from Apple | Links to the list and schema. Now archived in favor of the GitHub policy | Page date only, 2026-12-04 | No |
| Apple staff posts on ct-policy, such as [2019](https://groups.google.com/a/chromium.org/g/ct-policy/c/EQVTssVNVcQ) and [2023](https://groups.google.com/a/chromium.org/g/ct-policy/c/KO729Hb-DCY) | A Google Groups account. No Apple signature shown | List version numbers and log changes. No digest | Post time. The 2019 post says "today". No post for version 525 was found | No |
| [Apple open source copy](https://github.com/apple-oss-distributions/security_certificates) | Unsigned GitHub commits | A source copy. Its README says the list is maintained elsewhere | Import time of a source release, not list publication | No |
| Certificates bundle in macOS 27.2.1 | Apple code signature, and the [signed system volume](https://support.apple.com/guide/security/signed-system-volume-security-secd698747c9/web) for file contents | A converted property list, not the JSON | Bundle version 2026091600. Signed Time 2026-10-03 | No |
| PKITrustStore asset on the Mac | Delivered as a personalized cryptex. Its manifest was not decoded | The same converted property list | Version 2026091601. Catalog posted date 2026-10-27 | No |
| PKITrustSupplementals catalog on the Mac | [Third-party code](https://github.com/notzheng/pallas-proxy) describes signed responses from this Apple host. The cached copy is a plain property list | Asset versions 33 and 1014 and a SHA-1 of each archive | Posted date 2026-11-03, whole day, meaning undocumented | Closest, but no |
| [Independent measurement](https://markovianprotocol.com/measurements/sm-015.html) | None from Apple | Saved copies of versions 511 and 525 | Reported Last-Modified values | No |

The JSON's own version fields and HTTPS headers were already excluded by
ADR 162. An independent timestamp or archive can show that bytes existed
by a time. It supplies only an upper bound on publication and no Apple
authority, so it cannot fill the gap either.

## What the Mac holds

These were read-only checks of public system paths. Both property lists
report MobileAssetContentVersion 1014 and match after conversion to XML,
SHA-256 `70b0a83f244f6d91fe3bae15239205c775c76727d88b01fdd667071b1ff799d7`.
That is a digest of the converted output, not of Apple's list.

Strict signature verification of the bundle passed, but its resource seal
does not list the CT files. The system volume seal protects them instead.
The bundle's Signed Time therefore cannot date their contents. The
supplementals catalog is present without a downloaded asset.

Apple's [build script](https://github.com/apple-oss-distributions/security_certificates/blob/main/CertificateTool/BuildiOSAsset/BuildTrustedCTLogsPlist.py)
selects and converts fields from the JSON. The result cannot recover or
authenticate the original bytes. Apple staff also [state](https://groups.google.com/a/chromium.org/g/ct-policy/c/b76PLI56TzQ)
that devices do not use the public list endpoints directly.

## Closest alternative

A fresh supplementals catalog with its signature retained and verified
might authenticate an asset version, an archive measurement and a posted
day. The number 33 matches the assetVersion seen in the first batch.

- It could show that Apple's asset service offered that archive, and
  possibly the day it was posted.
- It would not show the SHA-256 or publication time of the JSON. Matching
  version numbers are not a byte binding, and SHA-1 is not the required
  digest. The posted date might describe the catalog, not the asset.
- The signature format, trust basis and date semantics have no Apple
  documentation that this search found. Using it needs a new request to
  an undocumented service, a new parser and a different trust decision.

Do not adopt it under ADR 162. Trusting the converted OS list instead
would be a separate design with a different input, needing its own owner
decision, freshness rule and reuse review.

## Reuse

Apple's [site terms](https://www.apple.com/legal/internet-services/terms/site.html)
limit downloadable material to personal, non-commercial informational use
and restrict copying it to networked computers. Whether they cover the list
endpoint was not established. The policy repository says all rights reserved.
GitHub detected no license for the open source copy. None is a clear grant
for the retained trial snapshot. This is a reading, not legal advice.

## Consequences

**Later the same day** Ayan chose freshness from our own check and the new
policy target. [ADR 238](238-ct-freshness.md) records both. The text below
is the position before that decision.

Keep `APPROVED` as `None`, the six targets, the seven-day limit and
[public admission](135-status-veto.md) unchanged. Version 511 reportedly
stood from 2026-03-31 to 2026-10-15, so revisions can be months apart. A
limit measured from publication would refuse the current list most of
the time. Measuring from an authenticated check that the list is still
current is a different property and would weaken the present rule. Only
the owner can choose that. The alternatives are to stay blocked or to
obtain a digest and publication time from Apple, which needs contact
that this task did not permit.

The fixed policy target still points to the archived support article.
Moving it to the GitHub policy also needs owner direction.
