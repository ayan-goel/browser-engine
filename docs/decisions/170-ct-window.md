# 170 · CT snapshot intervals

**2026-12-22 · M4 · F03, S03–S04 · Superseded in part**

[ADR 238](238-ct-freshness.md) replaces the claim, detached source and
publication ordering. The restart checks, issuer rechecks and second clock
sample on return remain. The rest is kept as history.

[ADR 162](162-ct-age.md) defines a closed publication interval. A
single guessed second could hide expiry, a future date or overlapping
revisions. Replace the single publication second in the [manual trial
procedure](160-trial-maintenance.md) with the full claim. Keep the
[final clock check](167-crl-time.md), publisher set, daily allowance,
private storage and permissions unchanged.

## Review boundary

[Policy](../../maintenance/trial/review.py) describes a local review.
The first entry would govern staging and use. Up to two additional
entries can cover the retained history. Require a unique review per list
and per detached source. Refuse absent decisions on provenance or on
reuse by either publisher. Recheck the list, schema and both policy
digests against the supplied batch. Check the exact detached source
bytes in the local review against its own pin. Both CT inputs must be
distinct, immutable and between one byte and 4 MiB.

The tests supply synthetic reviews in memory. References identify
where decisions would be recorded. Checking their presence and hashing
the inputs cannot establish permission or authenticity. There is no
review loader, new request, assumed publisher format or signer.
`APPROVED` stays `None`. The [diagnostic](https://github.com/ayan-goel/browser-engine/blob/40fff81/maintenance/trial/ct_evidence.py)
shares the interval and ordering rules and still returns a refusal for
every input. No diagnostic outcome serves as approval.

## Staging and restart

Keep both SHA-256 values and both integer Unix seconds in each snapshot.
Do not persist the detached statement or policy pages. Require
`now - 604800 <= earliest <= latest <= now` at evaluation, immediately
before replacement and at use. A repeat must match all four fields.
For changed bytes require a distinct source and a start strictly after
the prior end. This can exclude a legitimate correction. Preserve the
issuer, clock and revision checks even when the previous set has expired.
A refusal after reservation retains the charged attempt and prior pair.

[Restoration](../../maintenance/trial/snapshots.py) checks both sets
before a new reservation or offline use. At each saved check time,
match the entire claim and all four pins against an independent local
review. Decode bounded, canonical bodies and hash the CT list. Rerun
both pinned issuer checks and compare all signed metadata and digests.
Check ordering between the two sets. A local digest alone would allow
changed bytes and a rewritten digest to agree. Older single-second
snapshots lack the required evidence and are refused. The attempt-only
record from the [first batch](../progress.md#manual-trial-evidence)
needs no conversion.

Only the newest snapshot matched to the first review can return bytes.
Take a clock callback rather than a single use second. Check freshness
and issuer signatures at the start of the read. The history and issuer
checks can take long enough for the CT interval or a signed CRL to expire.
Sample the clock again immediately before returning bytes. Reject malformed
seconds, clock regression and either crossed deadline. Both samples must
pass. The second check covers date arithmetic only. Certificate validity
and signatures refer to the initial second. This costs
additional local verification and requires keeping old reviews available.
A missing review blocks reuse and advancement. These checks still assume
the intact private directory, trusted clock and unchanged local code
described in ADR 160. They cannot detect wholesale rollback or make
the last time sample atomic with replacement.

## Still blocked

The [offline controls](../verification/network.md#manual-trial-evidence)
do not establish Apple-authenticated publication bounds for a particular
list, the issuer of a statement or either publisher's permission for
reuse. Establish those facts separately before considering any review.
No real trial evidence, public loading authority or browser integration
follows from these tests. [Public admission](135-status-veto.md) stays closed.
