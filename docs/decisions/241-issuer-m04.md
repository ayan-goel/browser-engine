# 241 · Replace M03 with M04 as the approved leaf issuer

**2026-12-24 · M4 · F03, S03–S04 · Owner decision, offline code only**

Since 2026-12-26 [ADR 258](258-first-load-answers.md) counts a revocation list until its
own expiry for a day after our fetch, and drops Amazon's policy page.

At 00:38 ET Ayan approved the revocation list (CRL) of Amazon ECDSA 256 M04
in place of M03's, relayed by the lead's assigning session. The
[candidate page](../first-load.md#candidate-first-page) has a certificate
from M04, and only M03 had an approved source. The rules of
[ADR 160](160-trial-maintenance.md) stay the same: a manual batch at most
once in 24 hours, right before a trial, and two batches at least 24 hours
apart. The final go for one page and one build is still asked on the day.

He also set a limit. Checks before the trial may read certificates and
headers, from his Mac only. **Nobody fetches page contents from anywhere
without asking him.**

## What changed

M04 replaces M03 in the fetch targets, issuer pins, saved record and tests
of the [maintenance tool](../../maintenance/trial/publishers.py). Allowing
both would keep a source that no trial needs. A saved set that names M03
is refused as incomplete. The Mac's record holds only the time of the first
batch, so nothing needs converting.

The [browser bundle](../../crates/tls/src/certificate/trial/material.rs)
now names Root CA 3 and M04 by digest and refuses to open for any other
pair or order. A test compares its digests with the tool's. The bundle is
still `None` and `APPROVED` is still `None`.

The historical M03 path stays as a fixture for ADRs [121](121-ct-reference.md)
and [143](143-status-bundle.md). It is no longer a source of evidence.

## The pinned certificate

| Field | Value |
| --- | --- |
| File | [e2m04.der](../../crates/tls/tests/issuers/e2m04.der), 726 bytes |
| Source | Second certificate in the TLS handshake of `valid.rootca3.demo.amazontrust.com:443` |
| Read | 2026-12-24 05:38:53 UTC, once, from Ayan's Mac |
| SHA-256 | `d241192cce57d438986723972dd6f18b5a3a3456a708e8f273d147223ab6fa5d` |
| Subject | C=US, O=Amazon, CN=Amazon ECDSA 256 M04 |
| Issuer | C=US, O=Amazon, CN=Amazon Root CA 3 |
| Serial | `07731272B752AC8ADCCB0A3027F7DFEC18424A` |
| Valid | 2022-08-23 22:34:28 to 2030-08-23 22:34:28 UTC |
| Key | P-256, SHA-256 of the public key `f1d71264818e9242405d5ef5307da5b0526e1bc4f61a4900ab7a06c1d0b8b07a` |
| Use | CA with path length 0, signs certificates and CRLs |
| Its own CRL | `http://crl.rootca3.amazontrust.com/rootca3.crl` |

Homebrew OpenSSL 3.6.2 opened one TLS 1.3 connection and sent no HTTP
request. It trusted only the Mac's own root bundle and required the exact
name. The files went to a private temporary folder that was deleted. That
the chain verified means Norton did not replace this one connection. It
says nothing about the other hosts.

Offline, the already pinned Root CA 3 verified M04's signature in
[OpenSSL](../../maintenance/trial/test_issuers.py) and with
[ring](../../crates/tls/src/certificate/trial/tests/authority.rs) under the
reviewed Mozilla root. No other reviewed root did.

## The leaf seen there

SHA-256 `a4fc9e805c75305fdb4b7be64c32139feccdc5a681a40d37636f404bafef19cb`.
It is not committed. A temporary unit test ran our real rules on it.

| Rule | Result |
| --- | --- |
| Name | Passed. A different name was refused |
| Path | Leaf, M04, Root CA 3, exactly the pair the bundle requires |
| Validity | 2026-12-19 00:00:00 to 2027-02-23 23:59:59 UTC. Refused one second outside either end |
| Key and signature | P-256, ECDSA with SHA-256 |
| Extensions | Accepted, including the exact rebuild of what the CT logs signed |
| CT timestamps | Three, all P-256. A 67-day certificate needs two from two operators |
| CRL address | `crl.e2m04.amazontrust.com/e2m04.crl`, the approved one |
| Exclusions | No match |
| Public admission | Refused, as it must be without evidence |

No mismatch with our limits was found. The CT signatures and the logs'
operators and states were not checked, because we hold no log list.

## What the page may load

The document must be `text/html`. After it, only these, from the same origin:

| Element | Types accepted | Limit |
| --- | --- | --- |
| `<link rel="stylesheet">` | `text/css` | 64 KiB each and together |
| Visible `<img src>` | `image/png`, `image/jpeg`, `image/gif` | What is left of 1 MiB for the whole page |

HTML and CSS may state `charset=utf-8` and no other parameter. Images may
state none. The declared type decides, never the file name or the bytes.
SVG, WebP, AVIF, icons, fonts, `@import` and images named in CSS are never
used. A refused sheet or image is left out and the page still opens. The
candidate's logo type was not checked, so it may be missing.

## Problems this exposed

1. **The root's list may never be fresh enough.** The rule needs both CRLs
   issued less than 24 hours ago. A root CA often signs its list far less
   often than daily. The first batch refused the Root CA 3 list for an
   unrecorded reason. If the next batch says `refused (age)`, the trial
   cannot happen under today's rule. Only Ayan can change that rule.
2. **Amazon's policy page blocks every batch.** It answered HTTP 403, and one
   missing source refuses the whole set. Question 5 is still unanswered.
3. **Nobody can read the schema from a batch.** Solved for the schema by
   [keeping it privately](160-trial-maintenance.md#local-record). The two policy
   pages are still discarded. Until then the tool printed a digest and
   the top field names, then discarded the bytes. The field table of
   [ADR 240](240-trial-evidence.md#reading-the-list) could not be compared that way.

## Alternatives

- **Keep M03 and find another page.** No such page is known.
- **Allow both.** It leaves an approved source without a purpose.
- **Take M04 from Amazon's repository.** That is another request, and the
  root's signature already proves the bytes whichever way they came.
