# 258 · Trust a revocation list until its own expiry, one source fewer

**2026-12-26 · M4 · F03, S03–S04 · Owner decision, offline code only**

At 11:43 ET Ayan answered "Yes to all of them" to three questions, relayed by
the lead's assigning session. The [final go](../trial-day.md) for one page and one
build is still asked on the day, and public loading stays off.

| Question | What it allows |
| --- | --- |
| Trust Amazon's list of revoked certificates until its own expiry, if downloaded in the last day | Both approved lists |
| Stop requiring a download of Amazon's policy page | One source fewer |
| Use the revocation lists of Amazon's sister issuers (asked separately, "Ok" at 11:49 ET) | M01 to M04 under Root CA 3 |
| Keep copies of policy pages in the app's private data folder | The Apple policy, beside the schema |

## Revocation lists

This replaces the limit of 24 hours from issue in ADRs [160](160-trial-maintenance.md),
[240](240-trial-evidence.md) and [241](241-issuer-m04.md). A root signs its list
rarely, so a list could be current and still too old for us.

A list now counts while all of these hold:

- its issue time is not in the future,
- its signed expiry has not come,
- we fetched these exact bytes less than 24 hours ago, counted from the second
  before the request began.

Both limits end at equality. The [tool](../../maintenance/trial/review.py) records a
fetch time for each list. The [browser check](../../crates/tls/src/certificate/trial/evidence.rs)
repeats the rule at start, before every lookup and at the server's certificate. The
bundle, its receipt and the [lock](../../crates/platform-macos/LivePath/ready.py) carry
both times. Signature, scope, number and rollback rules are unchanged, and a later
fetch may not begin before the held set was last checked.

**What gets weaker.** A certificate revoked after the list was signed may be
missing from it until the issuer signs the next one. A person who can answer for
the publisher could also serve an older list that has not expired, unless we hold a
newer number. Browsers accept both, because the issuer chose that expiry.

## Sister issuers

The same day the [candidate page](../first-load.md#candidate-first-page) moved from a
certificate by Amazon ECDSA 256 M04 to one by M01. At 11:49 ET Ayan answered "Ok" to using
the revocation lists of all four sister issuers under Amazon Root CA 3, M01 to M04.

A batch asks for the root's list and for the one issuer that the page uses that day,
named on the command line. M01, M03 and M04 are pinned by digest in the
[tool](../../maintenance/trial/issuers.py) and the [browser](../../crates/tls/src/certificate/trial/material.rs).
**M02 stays refused in the retired tool.** The [later M02 review](311-reusable-https.md#fourth-issuer)
applies to the reusable browser alone. Any other issuer is refused before the day is charged.

| Field | M01 |
| --- | --- |
| File | [e2m01.der](../../crates/tls/tests/issuers/e2m01.der), 727 bytes |
| Source | Second certificate in the page's TLS handshake, read from Ayan's Mac |
| Read | 2026-12-26 16:49:24 UTC, one connection without an HTTP request |
| SHA-256 | `332b101539fa89ca4e228719fe5287ab6869af31ab21cbf110f5dd3c5994c1c7` |
| Serial | `0773126684D577C0FCF8D3A342BEA86F94FC8F` |
| Valid | 2022-08-23 22:31:46 to 2030-08-23 22:31:46 UTC |
| Key | P-256, SHA-256 of the public key `427dab55bc82df04137b8aca241f5753559a0adc2d04da6eb0cedfe5e1e38fd3` |

M03 is the [historical file](../../crates/tls/tests/chains/amazon/e2m03.cer) already here. The
pinned Root CA 3 verified all three signatures in OpenSSL and with ring.

A kept set records its issuer. When the next set has another one, the root's list and the
CT list must still not go back, but the new issuer's numbers start fresh.

The page's new leaf has SHA-256 `a6808c1e93019272af1a19be025b266d6e432c7af4d53fa5fd33ce286d2ab4b0`.
A temporary unit test ran [the same rules](241-issuer-m04.md#the-leaf-seen-there) on it, without
revocation or CT evidence. Path, name and both ends of its validity passed, another name
was refused, and it holds three CT timestamps where a 67-day certificate needs two.

## Policy pages

Amazon's page answered HTTP 403 to the tool, and one missing source refused every
batch. It is no longer a source. The review still records where Amazon's permission
stands, which is Ayan's own answer to [Q4](../first-load.md#answers-from-ayan).
Apple's policy is still required and pinned. Its latest bytes now stay in the private
folder as `apple_policy.md`, mode 0600, under the [rules for the schema](160-trial-maintenance.md#local-record).
A kept file approves nothing, and no decision reads it back.

## First batch

Batch 1 ran at 16:52:43 UTC on 2026-12-26 from commit `dc1e761`, after all pre-checks matched.
All five downloads arrived. The batch was refused, as an unreviewed one must be.

| Source | Bytes | Result |
| --- | --- | --- |
| Root CA 3 list | 723 | Signature good, 2026-09-28 to 2027-09-25, refused by our profile |
| M01 list | 3,866 | Signature good, 2026-12-26 to 2027-01-02, refused by our profile |
| Apple log list | 154,163 | Version 525, assetVersion 33 |
| Apple schema | 15,435 | Kept and compared |
| Apple policy | 2,263 | Version 1.1 of 2026-11-05, kept and read |

**Revocation lists.** Our profile allowed no detail on an entry. The
[public rules](https://cabforum.org/working-groups/server/baseline-requirements/requirements/)
require a reason on revoked authorities and on most revoked pages, so a real list could never
pass. One noncritical reason is now accepted, except a hold or a removal. The browser's own
reader already treats an entry with a reason as revoked. The bytes were discarded, so this is
the likely cause and not a proven one. A refusal now names the extensions it found.

**Schema.** It documents four things our reader refused: `assetVersionV2`, `tiled_logs`,
`tls_only` and `monitoring_only`. The first is required, so every real list would have failed
on the day. A tiled log signs the same receipts and shares Apple's definition of a log, so it
counts under the same rules. The receipt had hidden `assetVersionV2`, because it left out names
with digits. [ADR 304](304-ct-state-revisions.md) records two additional fields and
the correction to the bounded receipt. Only the strict reader can verify the layout.

**Policy.** Two receipts from two operators up to 180 days and three up to 398, one from a
current log. This is what [our rules](113-ct-model.md) already require.

The [review](../../maintenance/trial/review.py) now holds these three digests and both versions.
It stages nothing by itself. Batch 2 must fetch the same bytes, at least a day later.
Both reading commands also failed in an isolated interpreter, and now start.

## Alternatives

- **The new rule for the root's list only.** Safer by a little, but it needs two
  rules where Ayan was asked about one.
- **Another address for Amazon's policy.** It adds a source nobody approved.

[ADR 280](280-trial-lifetime.md) repeats the existing expiry rules at readiness and after manual confirmation.

[ADR 302](302-m01-scope.md) adds a narrow M01 issuing distribution point check and a single retry of the refused batch.
