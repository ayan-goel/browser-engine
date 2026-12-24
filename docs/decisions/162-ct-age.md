# 162 · CT publication bounds

**2026-12-22 · M4 · F03, S03–S04 · Superseded in part**

[ADR 238](238-ct-freshness.md) replaces the publication requirement and
interval with the time of our own verified fetch. The diagnostic below was
removed. The reasoning is kept as history.

[ADR 160](160-trial-maintenance.md) requires an authenticated Apple
publication no more than seven days old. The [first batch](../progress.md#manual-trial-evidence)
reported version 525, assetVersion 33 and no top-level publication time.
The operator list describes logs. No verified snapshot survived. These
observations cannot date the exact bytes or establish reuse rights.

## What would establish publication

Require an Apple-authenticated statement identifying the current CT list,
the SHA-256 of its exact bytes and the UTC time or both bounds on when
Apple **published that revision**. A reviewed, unambiguous binding from
the statement to those exact bytes is essential. A statement about
generation, signing or continued availability alone does not date release.
A local review must establish the publisher's authority, the authentication
method and its trust basis, the statement's scope, time precision and
the mapping to the specific digest. Record that reasoning against the
exact source material. No such source or approved verification procedure
is established here. No key, signature format or new endpoint is assumed.

Retrieval can at most show the bytes existed by then. A week-old cache
and a new release could yield the same observation. Neither HTTPS alone,
Last-Modified, a file timestamp, a bare hash, version numbers, log state
changes, shard dates nor SCTs supply the missing lower bound.
[Historical SCT verification](121-ct-reference.md) and the [70-day
synthetic counts model](113-ct-model.md) have separate purposes.

## Offline model

The [diagnostic](https://github.com/ayan-goel/browser-engine/blob/40fff81/maintenance/trial/ct_evidence.py) models a local
transcription for the single Apple list in [the fixed targets](../../maintenance/trial/publishers.py).
Its four fields are two lowercase 64-digit SHA-256 values for the list
and a distinct detached statement, plus earliest and latest publication
seconds. Keep both immutable byte inputs within the existing 1 byte to
4 MiB limit. Hash them unchanged. Only the fixed in-memory record is
examined. No JSON, trust flag, publisher schema or untrusted URL is
interpreted. The source digest identifies the material to review. It
cannot authenticate its author or check the transcription.

Use nonnegative signed 64-bit Unix seconds, one checked second and closed
bounds. Equal endpoints represent an exact second. Include all uncertainty
in the bounds. Never round inward or supply a missing endpoint. Require
`now - 604800 <= earliest <= latest <= now`. The earliest time gives
the largest possible age, and the latest excludes future publication.
Using only one endpoint or the midpoint could hide a stale or future list.

An optional previous claim models an intact earlier review, even after
expiry. A repeat must match all four fields. A change needs a different
list and statement with earliest strictly after the previous latest.
Touching intervals permit equal publication times for different bytes.
This conservative check can reject legitimate corrections and multi-list
statements. It cannot validate the prior review, detect missing history
or replace the separate clock, revision and storage checks.

Every result describes a gap. Even a consistent pair with plausible
bounds returns `UNAUTHENTICATED`. There is no verified output, update,
storage or clock read in the diagnostic. The original trial policy
represented one publication second. [ADR 170](170-ct-window.md) now
shares the consistency rules and preserves both bounds through review,
rollback and restoration. The diagnostic supplies no review or approval.

## Remaining decision

First establish the publisher evidence above and the grounds for reuse.
Keep the independent pins for the list, schema and both publishers'
policies, issuer checks and [personal review](149-personal-audit.md).
If the fixed sources cannot supply that evidence, stay blocked. Any
additional source or verification authority requires explicit owner
direction before use. The approved [wider search](237-ct-statement.md)
found no qualifying statement. No further retrieval or change of permission follows
from this study. [Public admission](135-status-veto.md) remains closed.
