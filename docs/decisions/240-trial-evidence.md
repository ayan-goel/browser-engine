# 240 · Read the CT list and carry one day's evidence for one page

The trial is complete. [ADR 311](311-reusable-https.md) replaces the single-page process for the browser.

**2026-12-24 · M4 · F03, S03–S04 · Offline component, empty bundle, no recipe**

Since 2026-12-26 [ADR 258](258-first-load-answers.md) counts a revocation list until its
own expiry for a day after our fetch, and drops Amazon's policy page.

Ayan [accepted](../first-load.md#answers-from-ayan) our CT code as a refusal
only (Q2) and one day's verified data for the one live load (Q3). This adds
the two missing offline parts, a reader for Apple's list and a route for the
list and both revocation lists (CRLs) into the broker. It fetches nothing,
adds no network permission and holds no real data. The final go is still
asked on the day.

## Reading the list

The [reader](../../crates/tls/src/certificate/transparency/list.rs) turns one
document into the log set of [ADR 239](239-sct-verifier.md). It uses a small
[JSON reader](../../crates/tls/src/certificate/transparency/list/json.rs)
written here, since a new dependency was ruled out. Any defect refuses the
whole list. Dropping one entry could hide the record that disqualifies a log.

| Limit | Value |
| --- | --- |
| Document | 4 MiB, valid UTF-8, no byte order mark |
| Open containers | 8 |
| Items in one container | 512 |
| Values in the document | 65,536 |
| One decoded string | 4,096 bytes |
| Logs | 512 |

Repeated names are compared after decoding escapes. Numbers are plain
integers below 2^63. Nulls, signs and fractions are refused because no
accepted field uses them.

| Object | Used | Checked, then ignored |
| --- | --- | --- |
| List | `$schema`, `version`, `assetVersion`, `operators` | `assetVersionV2` (required) |
| Operator | `name`, `logs`, optional `tiled_logs` | `email` (optional) |
| Log | `log_id`, `key`, `state`, optional `log_type`, `temporal_interval`, `previous_operators` | `url`, or `submission_url` and `monitoring_url` in a tiled log, `mmd`, optional `description`, `dns`, `tls_only` |
| State | one of `pending`, `qualified`, `usable`, `readonly`, `retired`, `rejected`, with `timestamp` and `version` | `final_tree_head` on `readonly` only |
| Interval | `start_inclusive`, `end_exclusive` | none |
| Earlier operator | `name`, `end_time` | none |

Every other field is refused at every level. The table was compared with
[Apple's schema](258-first-load-answers.md#first-batch) on 2026-12-26, which added tiled logs,
a second version counter, one flag and one kind of log.
[ADR 304](304-ct-state-revisions.md) corrects that review. Require the pinned
v5 identifier and both counters. The state version must be a positive
canonical decimal string at most equal to the list version.

- The ID must be the SHA-256 of the key. Base64 has one accepted spelling.
- Only P-256 and RSA keys are accepted, as RFC 6962 requires.
- Any earlier operator makes the operator unknown, so that log earns nothing.
- Two operators may not share a name, ignoring case.
- A state or transfer dated after our fetch refuses the list.
- A log marked `test` or `monitoring_only` earns nothing but still conflicts with a repeated key.
- `version` may be text or a number. `assetVersion` must be a number. Both
  rules match the [maintenance tool](238-ct-freshness.md#what-is-recorded-and-refused).

The maintenance tool now [keeps the fetched schema](160-trial-maintenance.md#local-record)
in its private folder, so [step 7](../trial-day.md#batch-1-for-review-only) can
make this comparison. No batch has run since.

## The bundle

The [material](../../crates/tls/src/certificate/trial/material.rs) is one
compiled constant. It holds the page's host and path, the list with its
digest, fetch second and lowest accepted versions, and for each issuer the
certificate, CRL, both digests and the lowest accepted CRL number. It is
`None`. `Trial::open` takes a clock and no evidence, so a caller cannot
supply any. The page and its evidence sit in one record so that neither
can be approved without the other. The only issuers it opens for are Root
CA 3 and [M04](241-issuer-m04.md), named by digest in that order.

The [checks](../../crates/tls/src/certificate/trial/evidence.rs) keep nothing
between calls. All of them run when the child starts, before every lookup and
again when the server's certificate arrives.

1. Compare all five digests before parsing anything.
2. Read the list. Refuse a version below either floor.
3. Verify each [CRL's signature](../../crates/tls/src/certificate/signed/crl.rs)
   with the pinned issuer's key, then its issuer name, number and dates. webpki
   discards the issue time and the number, so our code reads them. Accept
   only version 2 lists signed with P-256 and SHA-256 that carry exactly a
   number and a key identifier. A partial, indirect or delta list is refused.
4. Require a list fetched less than seven days ago and CRLs issued less than
   24 hours ago and not expired. All limits end at equality.
5. Refuse a clock that moved back since any earlier reading, or that lies
   outside the root review window. A reading that was refused still counts.

Then webpki judges the path with both CRLs under the strict rules of
[ADR 135](135-status-veto.md). The path must be the leaf, the pinned
authority and the pinned root. A reissued authority with the same key is
refused. The timestamps are verified last. The clock is read once more after
that, because slow checks can cross a deadline.

## One page

The [scope](../../crates/broker/src/live/trial.rs) runs for every hop before
the lookup. The document must be the exact compiled address, without a query.
Any redirect of the document is refused, even on the same site. CSS and
images may come from the same origin only. A refused address reads no
evidence and causes no DNS question. The public contract, page policy and
address rules still apply. The TLS crate also refuses any other host name.

## Keeping it out of builds

The code exists in unit tests and in a build with both the `trial-evidence`
feature and `--cfg trial_evidence`. Either one alone adds nothing. This
follows [ADR 093](093-live-broker.md#keeping-it-out-of-builds), because
Cargo can turn a feature on through another package. In an ordinary build:

- `Trust` has no trial variant. An [integration test](../../crates/tls/tests/ordinary.rs)
  matches it completely and stops compiling if one appears.
- The verified marker has no values, as before.
- The library contains no list reader and no bundle.

A trial build drops the ordinary public path. It opens the bundle before it
claims sockets and exits when that fails, which it always does today. The
[guard](../../tests/trial-evidence.sh) refuses any recipe that names a
switch, a default feature and a filled bundle.

## What a person must do on the day

The [trial runbook](../trial-day.md) holds the exact steps and stops first.

1. Compare the field table with the pinned schema.
2. Print the constant with the [bundle tool](../../maintenance/trial/bundle.py)
   and compare it with the maintenance receipt. The bytes stay in a private
   folder. **Never commit them.** Commit only digests, floors, the fetch
   second and the page.
3. Change the guard in the same reviewed commit. The [one recipe](244-live-path-app.md#the-locked-recipe)
   exists and refuses until then.
4. Destroy that executable afterwards. It contains the publishers' data.

## Limits and alternatives

The digests prove that the bytes are the reviewed ones. They do not prove
that nothing newer exists. A correct-looking clock that is wrong by less
than the limits is not detected, and the latest reading is lost when the
process ends. One process loads one document, but nothing here counts
processes, so "one load" remains a step a person controls. Repeating every
check costs hashing and parsing up to 12 MiB twice per connection. That cost
was not measured with lists of real size.

- **Reading files at run time** needs a file permission and allows a swap
  after the check.
- **Sending evidence over the pipe** adds a message that a compromised
  parent could fill.
- **Caching the first result** is faster but could outlive its evidence.
- **Accepting unknown fields** would survive schema changes but could miss
  one that disqualifies a log.

[ADR 301](301-trial-signing-consent.md) records conditional permission to prepare and sign before asking for the exact load.

[ADR 302](302-m01-scope.md) adds a narrow M01 issuing distribution point check and a single retry of the refused batch.
