# 258 · Trust a revocation list until its own expiry, one source fewer

**2026-12-26 · M4 · F03, S03–S04 · Owner decision, offline code only**

At 11:43 ET Ayan answered "Yes to all of them" to three questions, relayed by
the lead's assigning session. The [final go](../trial-day.md) for one page and one
build is still asked on the day, and public loading stays off.

| Question | What it allows |
| --- | --- |
| Trust Amazon's list of revoked certificates until its own expiry, if downloaded in the last day | Both approved lists |
| Stop requiring a download of Amazon's policy page | One source fewer |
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

## Policy pages

Amazon's page answered HTTP 403 to the tool, and one missing source refused every
batch. It is no longer a source. The review still records where Amazon's permission
stands, which is Ayan's own answer to [Q4](../first-load.md#answers-from-ayan).
Apple's policy is still required and pinned. Its latest bytes now stay in the private
folder as `apple_policy.md`, mode 0600, under the [rules for the schema](160-trial-maintenance.md#local-record).
A kept file approves nothing, and no decision reads it back.

## Alternatives

- **The new rule for the root's list only.** Safer by a little, but it needs two
  rules where Ayan was asked about one.
- **Another address for Amazon's policy.** It adds a source nobody approved.
