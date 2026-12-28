# 304 · CT schema identity and state revisions

**2026-12-28 · M4 · F03, S04, V01–V04 · Offline verification**

The [first Rust replay](../progress.md#offline-trial-review) rejected
the private CT list at `64df42b5`. Its receipt filtered out the leading
dollar sign in `$schema`. The [previous review](258-first-load-answers.md#first-batch)
also missed the required state revision. Neither a valid receipt nor
the maintenance version check establishes that the browser can use a list.

## What identifies the schema

On the Mac, the stored schema matched the [reviewed SHA-256](../../maintenance/trial/review.py).
Its own top-level `id` matched the list's `$schema` exactly. Both name
version 5. The UTF-8 identifier hashes to
`eeba133daf6340aa4fe67bc53795d066295b0720f0d43e0038d33121c9432022`.
The command retrieves the schema at a stable address whose spelling
differs. Do not request the versioned address.

This comparison is specific to Apple's pinned documents. In
[JSON Schema draft 7, sections 7 and 8](https://www.ietf.org/archive/id/draft-handrews-json-schema-01.txt),
`$schema` on a schema identifies its dialect and `$id` identifies
a schema. Apple's list is data. Its schema uses the older spelling
`id`. We make a local equality check against the reviewed identifier
without interpreting either document as a request for a schema.
The existing digest checks bind the actual list, schema and policy.
Matching an identifier by itself grants no trust.

## Transition revisions

The schema's six states reference the same state definition. It
requires both a timestamp and a string version indicating the list
revision when the log entered the state. Apple specifies a minimum
of one. Enforce the bound explicitly on a canonical decimal string.
All 172 saved entries met it and none exceeded the enclosing list
version. Compare against that version, independently of both asset
counters. Keep the timestamp check, the [eligibility rules](239-sct-verifier.md)
and the two existing rollback floors. Require a positive integer
`assetVersionV2` as well. The reviewed digest covers its precise value.

Require these checks on every state, even if the log earns no credit.
Reject a missing, ambiguous or unexpected field. Deleting metadata
before parsing would invalidate the digest and hide contradictory
versions. Allowing arbitrary schema identifiers could silently admit
a new format. The cost of this decision is a new review for a later
schema or another spelling. A single snapshot cannot prove when
a transition first appeared in older lists.

See the [field table](240-trial-evidence.md#reading-the-list),
[verification](../verification/network.md#ct-list-and-trial-evidence)
and [replay results](../progress.md#ct-schema-identity-and-state-revisions).
No additional request, network permission or authority to open the app.
