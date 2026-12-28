# 160 · A manual refresh for one offline trial

**2026-12-22 · M4 · F03, S04 · Restricted maintenance only**

Since 2026-12-26 [ADR 258](258-first-load-answers.md) counts a revocation list until its
own expiry for a day after our fetch, and drops Amazon's policy page.

Ayan approved this specific process at 21:47 ET. It supersedes the
absence of a maintenance source in [ADR 149](149-personal-audit.md).
It grants no browser authority. The [tests](150-mac-crypto.md) and
[public admission](135-status-veto.md) remain separate. No background
jobs, per-site queries, OCSP, uploads, application linkage or new grants.

## Request boundary

Use the [standalone command](../verification/network.md#manual-trial-evidence)
on the development Mac only before an offline trial. Reserve one batch
per rolling 24 hours before any request, including failed attempts.
Use only the five fixed [HTTPS targets](../../maintenance/trial/publishers.py).

- Amazon Trust Services publishes the Root CA 3 and ECDSA 256 M04 CRLs.
  Ayan approved M04 [in place of M03](241-issuer-m04.md) on 2026-12-24.
  The pinned certificates' distribution points identify the names and paths.
  Use HTTPS only. Review the publisher's repository terms.
- Apple's CT Log Program publishes the current list, schema and policy.
  Check the exact publication and terms. Never follow addresses in a list,
  certificate, response header, legal notice or page.

Use the existing Homebrew Python with the Mac's own root bundle and hostname
checks, as [ADR 238](238-ct-freshness.md) specifies. No client credentials
or cookies. Disable environment overrides by starting with an empty environment and isolated interpreter. Accept
only 200, identity coding and bounded bodies. Limit socket waits to ten
seconds and the batch to two minutes. These are host maintenance
requests. They say nothing about the browser's proposed TLS stack.

## Refusal and review

[ADR 159](159-issuer-check.md) checks both immutable issuer pins and
complete signed lists. Reject a CRL at signed expiry or 24 hours after our fetch,
whichever comes first. Reject a CT list seven days after our own fetch,
future dates, changed content under the same revision and regressions of either CRL
number, issue time, review clock or CT list version. Recheck every
component before accepting the complete set. [ADR 167](167-crl-time.md)
also checks time immediately before replacing the record.

Only a reviewed fetch with established reuse permission can supply a
[review](../../maintenance/trial/review.py). No such record is included.
[ADR 238](238-ct-freshness.md#what-a-reviewer-must-fill-in) lists its fields
and replaces the publication requirement. A successful HTTPS connection
alone cannot authorize a snapshot.
The tool reports bounded metadata and policy excerpts for manual review.
It cannot turn them into approval. An unreviewed set is discarded.
[ADR 170](170-ct-window.md) rechecks each retained set against independent
review material and both issuer signatures on restart.

## Local record

Keep a single [record](../../maintenance/trial/state.py) in
`~/Library/BrowserEngineTrialEvidence` outside browser profiles. Require
a directory owned by the caller with mode 0700 and one regular singly
linked file with mode 0600. Lock the directory across the operation.
Sync the private replacement, rename it within the same directory and
sync the directory. A failed refresh leaves the previous verified pair
unchanged. Refuse a missing record in an existing directory, interrupted
write debris, malformed history or concurrent writer.

Store the attempt second, and at most the current and previous complete
verified set of two CRLs and one CT list with their rollback metadata.
Beside it, keep only the latest fetched [schema](244-live-path-app.md) and
[Apple policy](258-first-load-answers.md) as `schema.json` and `apple_policy.md`, mode
0600, for a person to read. They may come from a refused batch, approve nothing and
are never read back for a decision. No other pages, browsing URLs, history or profile identifiers. A new
attempt cannot treat stale evidence as fresh. The record assumes an
intact private directory and trusted local clock and code. It cannot
detect wholesale deletion, restoration of a full older directory or a
privileged change to the machine clock. No automatic recovery or reset.
No part supplies a production trust decision.

[ADR 302](302-m01-scope.md) adds a narrow M01 issuing distribution point check and a single retry of the refused batch.
