# 238 · CT list freshness from our own check

**2026-12-23 · M4 · F03, S03–S04 · Owner decision, offline code only**

At 14:25 ET Ayan decided that the CT list's age counts from our own
check of the fixed Apple endpoint. [ADR 237](237-ct-statement.md) found
no Apple statement that dates the exact bytes. This record supersedes the
publication intervals and detached statements of ADRs [162](162-ct-age.md)
and [170](170-ct-window.md). Their history, restart checks and return
clock remain. Every other certificate check is unchanged.

## What counts as a verified fetch

[The fetch](../../maintenance/trial/publishers.py) returns bytes only
when all of these hold. Any failure ends that source for the day.

- One GET to `https://valid.apple.com/ct/log_list/current_log_list.json`
  on port 443. The host and path are constants with no override.
- TLS 1.2 or later, a chain to a root in `/private/etc/ssl/cert.pem` and
  a matching DNS name in the certificate. The common name does not count.
- The root bundle is a regular file owned by root that others cannot write.
- Status 200 only. Every redirect is refused, including one to the same host.
- Proxy variables are not read. No cookies, client identity or retry.
- An uncompressed body of at most 4 MiB, framed by an exact Content-Length
  or complete chunks. A body that merely ends with the connection is refused.
- The existing reservation of one batch per 24 hours, charged beforehand.

These rules apply to all six targets. The root bundle and the framing rule
are new. The tool previously used Homebrew's bundle, which the user account
can write. On the development Mac it also held a root named "Norton trusted
CA" that Apple's bundle lacks. HTTPS is now the only authority for the list,
so a local inspection product must not be able to vouch for it. The cost is
that a fetch fails while such a product intercepts the connection.

## What is recorded and refused

[The snapshot](../../maintenance/trial/review.py) stores the URL, SHA-256,
list version, assetVersion and the second before the request began. That
second cannot be supplied by a reviewer. The [rules](../../maintenance/trial/ct_freshness.py):

- Usable only while the age is at least zero and under 604,800 seconds.
  Check at staging, before replacement, on restart and twice at each use.
- Neither version may be lower than in the set already held, even if that
  set has expired. assetVersion may stay equal when the list version rises.
- One list version means one SHA-256. The same bytes may be checked again,
  which starts a new seven days.
- A new request must not start before the held set was checked. A clock
  that moves backwards during a run or a read is refused.
- Versions come from the bytes on every check. Only a positive integer or
  its plain decimal text is accepted for the list version. assetVersion
  must be a positive integer. Any other spelling is refused.

The 24-hour CRL limits, issuer signatures, private storage, two-set history
and reuse review stand. A set needs both CRLs, so in practice it expires
within a day and the CT limit is a second bound.

## Residual risk

**A stale list served by Apple, or by whoever can speak for that host,
is accepted if its versions are not lower than those already held.** That
includes a mistaken Apple cache, a misissued certificate from any root in
the Mac's bundle, and control of the endpoint. On the first fetch nothing
is held, so there is no version floor except the reviewer's pin. The check
proves what that host served at that time. It does not prove that the list
is Apple's newest or when it was published. A person's review and the
version floor limit the damage. They do not detect a withheld update.

The tool also trusts the local clock, code, root bundle and private record.

## What a reviewer must fill in

`APPROVED` is `None` until a real fetch has been reviewed. The first
fetch prints a receipt and discards the set. After checking it, a person
records one entry in `review.py` in a reviewed commit:

```python
APPROVED = (Policy(
    pins={
        "apple": "<SHA-256 of the list from the receipt>",
        "schema": "<SHA-256 of the list schema>",
        "apple_policy": "<SHA-256 of ct-policy.md>",
        "amazon_policy": "<SHA-256 of the Amazon repository page>",
    },
    revision=Revision(version=0, asset_version=0),  # both from the receipt
    receipt="<where the receipt is kept, with its UTC time>",
    apple_reuse="<where Apple's reuse permission is recorded>",
    amazon_reuse="<where Amazon's reuse permission is recorded>",
),)
```

The zeros are refused until replaced. No field takes a check time. A later
batch, at least 24 hours on, must fetch the same bytes to stage them. If a
list or policy changes in between, that batch is refused and needs a new
review. Keep the review for each retained set after the current one, up to
three in all. A policy page may change while the list does not, so a review
is identified by all four digests.

The two CRLs now come from Root CA 3 and [M04](241-issuer-m04.md). A set
saved with M03 is refused. The review has no field for the issuers.

The tool prints digests and field names and then discards the schema and
policies, so a review needs a way to read them that does not exist yet.

## Policy target

Apple archived support article 103214 in favor of its [CT policy](https://github.com/apple/apple-root-program/blob/main/ct/ct-policy.md).
Fetch the same file from `raw.githubusercontent.com`. Two reads of the
GitHub page gave different bytes, which no pin could match. Two reads of the
raw file matched each other and the repository's copy. The file follows the
main branch, so any edit needs a new review. It says nothing about reuse.

## Alternatives

- Keep the publication limit. It had no source and would have refused
  most lists, since Apple can leave one unchanged for months.
- Date the list from Last-Modified. It is an unsigned header from the same
  host and would add a claim without adding authority.
- Keep Homebrew's roots. That lets local software vouch for the list.

[Public admission](135-status-veto.md) remains closed. No fetch was made.
