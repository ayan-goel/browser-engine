# What stands between main and one live page

**Historical.** The live page loaded on December 28. Use [reusable HTTPS](decisions/311-reusable-https.md) for current work.

**Traced at `2e51dec` with [ADR 239](decisions/239-sct-verifier.md), 2026-12-23. Items 8 to 20 updated 2026-12-24, 4, 5, 22 and 23 on 2026-12-26.**
**Follow the [trial runbook](trial-day.md) and the [December 28 review](decisions/307-preparation-review.md) before preparation.**

The goal is one public HTTPS page, opened once by hand on the development
Mac. This is the order to do the work in. It approves nothing and turns
nothing on. The [gate checklist](gates.md) stays the authority for each case.

| Mark | Meaning |
| --- | --- |
| Done | Evidence is recorded. Repeat it only where a later item says so. |
| Offline | Work we can finish without any connection |
| Trial day | Must happen on the day, on the Mac, with the exact build |
| Ayan | Needs a decision. The question is below. |

The first signed app was retired after a [DNS timeout](decisions/308-dns-completion.md).
The [December 28 instructions](trial-day.md#operator) supersede Q9 for
this exact page. Each new attempt needs its own corrected and reviewed build.

## Already approved

- [Broker-only DNS and public HTTPS GET](decisions/036-broker-authority.md),
  with same-origin CSS and images. This is approval in principle. It takes
  effect only after the gates pass.
- [macOS name resolution](decisions/093-live-broker.md#resolver-roadmap) for the first reads.
- A [self-audit](decisions/149-personal-audit.md) instead of an outside audit.
- The [manual refresh](decisions/160-trial-maintenance.md) of Amazon's
  revocation lists and Apple's CT list, for offline tests only.
- The CT list's age counts from our own verified fetch ([ADR 238](decisions/238-ct-freshness.md)).
- [Local development signing](decisions/100-local-identity.md) for offline checks only.

## 1. Workers

| # | Item | Mark |
| --- | --- | --- |
| 1 | [Renderer isolation](gates.md#m4-and-m5--shared-isolation): the interpreter denies page code files and sockets, and signed workers were refused outside access | Done |
| 2 | Choose how a worker's identity is checked at launch. Ayan accepted the [browser's own check](decisions/236-worker-contract.md) for both workers | Done |
| 3 | Build that launch for the renderer and the broker, then [repeat every stop, crash and swap case](progress.md#verified-worker-launch) with the real programs | Done |
| 4 | Resolve the two [paint checkpoints](decisions/071-paint-checkpoint.md). Both are measured again after each renderer change and pass on Linux and Apple Silicon | Done |
| 5 | Finish S2 and S3 on the signed path. [Refused messages, combined load, worker memory, cancellation and recovery](gates.md#m4-and-m5--shared-isolation) are shown. [Malformed requests](verification/network.md#malformed-requests) and [page limits](verification/shell.md#trial-app-checks) followed on 2026-12-26. The table there lists what stays outside | Done |

## 2. Certificate evidence

| # | Item | Mark |
| --- | --- | --- |
| 6 | TLS 1.3, path, name, time and [exclusion checks](decisions/103-certificate-status.md) | Done |
| 7 | [Signature checks on embedded CT timestamps](decisions/239-sct-verifier.md), tested offline | Done |
| 8 | Accept our own CT code for a live load, as a refusal only. Ayan said yes (Q2) | Done |
| 9 | Turn a reviewed Apple list into the verifier's log set. The [v5 reader](decisions/304-ct-state-revisions.md) passed the saved list offline. Repeat with the exact candidate | Trial day |
| 10 | Let the day's verified data reach the broker. Ayan approved it for the one load (Q3), and [the route](decisions/240-trial-evidence.md#the-bundle) exists with an empty bundle. Left: fill it from the reviewed fetch | Trial day |
| 11 | Repeat the age, rollback and signature checks at the point of use, including the issue time that webpki [ignores](decisions/103-certificate-status.md#fresh-status-remains-open). Done for synthetic data. With 252 logs and a 3.7 KB revocation list one complete check takes about 1.4 ms and an admission 1.9 ms on Linux. Left: the real files | Trial day |
| 12 | Record whether we may keep and use the Apple and Amazon data. Ayan said yes to private copies (Q4) | Done |
| 13 | Get one complete refresh. [Batch 1](decisions/258-first-load-answers.md#first-batch) fetched every source on 2026-12-26 and its review is recorded. [Batch 2](progress.md#certificate-exclusion-refresh) passed on the authorized retry | Done |

The first attempt at batch 2 refused M01 scope. The [one-time
retry](decisions/302-m01-scope.md) succeeded and is spent. The reviewed
Apple inputs matched. The two signed revocation lists expire at their
signed deadlines or 24 hours from each fetch, whichever comes first.

## 3. The page and the app

| # | Item | Mark |
| --- | --- | --- |
| 14 | [Page session](decisions/095-page-session.md), [wire format](decisions/097-broker-service.md) and [signed composition](decisions/096-signed-pages.md) with compiled replies | Done |
| 15 | Choose the page. Its certificate must come from a [pinned sister issuer](decisions/258-first-load-answers.md#sister-issuers) under Amazon Root CA 3. The [candidate](#candidate-first-page) does. Left: the final go on the day | Ayan, Q9 |
| 16 | Check the page against our limits before the day: HTML up to 64 KiB, each sheet up to 64 KiB, 1 MiB in total, [reviewed headers](decisions/097-broker-service.md#static-response-policy), P-256 and AES-128-GCM, readable without scripts. The candidate's certificate [passed](decisions/241-issuer-m04.md#the-leaf-seen-there). Its stylesheet, logo and GET headers are unchecked, and reading contents needs a new yes | Offline |
| 17 | Connect the address bar to the page session, in a [separate trial app](decisions/244-live-path-app.md) with compiled replies. [Browser.app](decisions/109-isolation-matrix.md) still contains no session or services and sends nothing | Done |
| 18 | Give the network child the worker limits, verified launch and accounting of the compiled-reply child, and [package it](decisions/244-live-path-app.md#three-broker-children) without a network permission, where a lookup fails | Done |
| 19 | Write the separate trial build that would give the broker network permission. The [recipe](decisions/244-live-path-app.md#the-locked-recipe) exists unsigned and unrun, and refuses while the bundle is empty | Done |
| 20 | Pass N2 and N3 through that app with compiled replies, including redirects, bad peers and no second request. [Shown](progress.md#address-bar-to-page-session) on an offline build. Item 24 repeats it on the final one | Done |
| 21 | Close or waive the rest of [M2](gates.md#m2--shell-and-privacy), which must be accepted before M4. Ayan waived the move between displays of different scale (Q7). [Signed restart checks](decisions/306-signed-restart.md) complete the fixture cases. Repeat in item 24 | Done on fixtures |

## 4. The exact build

| # | Item | Mark |
| --- | --- | --- |
| 22 | Settle the macOS and Rust versions. We [stay on Rust 1.88.0](decisions/251-rust.md), since newer ones build some safe code wrongly. The Mac's 27.2.1 was [behind 27.3.1](decisions/105-audit-scope.md#signed-build-and-closure), and updating it is Ayan's choice | Done |
| 23 | Finish the [self-audit](self-audit.md) on that source, toolchain and signed build. The [third pass](self-audit.md#static-trial-preparation-review) covers preparation. Repeat on the candidate source and inspect the final signed build | Offline, then trial day |
| 24 | Repeat the signed denial, stop, [broker release](decisions/305-confirmed-release.md) and recovery checks on that build | Offline |

## 5. Trial day

Do these in order. Stop on any difference and stay offline.

| # | Item | Mark |
| --- | --- | --- |
| 25 | [Three added denials](decisions/303-ccadb-december.md) passed both suites. [Offline comparisons](self-audit.md#december-28-offline-review) cover the roots, exclusions, advisories and address registries. Repeat for the final build. The compiled roots stop working on 2027-03-22, and [webpki's support](decisions/105-audit-scope.md#maintenance-and-advisory-gaps) needs review by 2027-02-24 | Trial day |
| 26 | [Offline admission passed](progress.md#ct-schema-identity-and-state-revisions) on the saved leaf. Recheck coverage and freshness for the exact build before use | Trial day |
| 27 | [Prepare and sign](decisions/301-trial-signing-consent.md) only after the other checks pass. Only the broker service receives outbound permission. Verify the signed inventory and required denials. Leave the app closed. | Conditional approval, technical checks open |
| 28 | [Operator confirmation](trial-day.md#operator) of the exact page, commit, signed digest and time for a reviewed attempt. | Trial day |
| 29 | Check the resolver, connection and any local network prompt on the Mac, as [ADR 093](decisions/093-live-broker.md#what-activation-still-needs) lists | Trial day |
| 30 | Open the page once. Record address, pixels, connections, refusals and storage as [B6 static](gates.md#m4--static-browsing). Then retire the trial build | Trial day |

## Answers from Ayan

Recorded 2026-12-23, 7:37 PM ET, relayed by the lead's assigning session:
"Yep do all of it". The questions stay below as they were asked.

| Question | Answer | What it still does not allow |
| --- | --- | --- |
| Q1 | Yes, for the renderer and the broker | Turning on public browsing |
| Q2 | Yes, our CT code may refuse. The audited library keeps the trust decision | Approving a certificate the library rejects |
| Q3 | Yes, for the one live load on that day | Any other use of the data |
| Q4 | Yes, private copies are fine | Sharing them |
| Q5 | Amazon's policy page is [no longer required](decisions/258-first-load-answers.md) since 2026-12-26. Nothing about Norton is approved | Changing or pausing Norton |
| Q6 | Yes, look up a few candidate sites' certificates and headers from the Mac | Loading a page |
| Q7 | Yes, skip the check between displays of different scale | Skipping any other M2 check |
| Q8 | Rust may be updated inside the project only | Any macOS update or system install |
| Q9 | Conditional approval to prepare and sign on 2026-12-27. Ask separately after signing for the exact page, build and deadline | Opening the trial or loading the page |

At 00:38 ET on 2026-12-24 he approved M04's revocation list in place of
M03's and set a limit: checks before the trial read certificates and headers
from his Mac only, and nobody fetches page contents without asking.

He added at 7:38 PM on 2026-12-23: "make sure we are being safe and not doing anything
dangerous." Safety comes before speed. Checks fail closed, only the one
approved page and its same-origin files may load, and any step that could
weaken the Mac or touch personal data stops for his decision.

## Candidate first page

On 2026-12-24 the lead read certificates and response headers of three
Amazon Trust Services hosts from the Mac, sending no cookies. One plain
request from the Linux build computer also read the candidate's HTML.
Our browser opened nothing.

`https://valid.rootca3.demo.amazontrust.com/` is Amazon's own page for
testing trust in Root CA 3. It returned 1,283 bytes of `text/html` with a
Content-Length, one same-origin stylesheet, one same-origin logo and a
single inline script that only prints the browser name and stays off. It
negotiated TLS 1.3 with AES-128-GCM, X25519 and P-256. HEAD gives 403,
while GET gives 200. The subresources were not checked.

Its logo and heading sit in a plain `table`. Since revision 1.02-html.1 such
a table is laid out [without author CSS](decisions/247-html-defaults.md).
That was shown on an original page of the same shape, not on this one.

Its certificate, valid 2026-12-19 through 2027-02-23, comes from **Amazon
ECDSA 256 M04** under Root CA 3. Only M03 had an approved revocation
source then. At 00:38 ET Ayan approved `crl.e2m04.amazontrust.com/e2m04.crl`
[in its place](decisions/241-issuer-m04.md), and M04 is now pinned. Every check
repeats on the day. Nothing has fetched that list.

## Questions for Ayan

**Q1. May the browser check a worker's identity itself, while the worker is
paused, instead of macOS refusing it?** Other software running as you could
swap the file and wake it early. That program could then run briefly, without
page data. In the broker it could also briefly reach the network. You can
say yes for both, for the renderer only, or no. [ADR 236](decisions/236-worker-contract.md)
has the details.
Yes for the renderer only still leaves the broker blocking this list.

**Q2. Will you accept certificate transparency code that we wrote and tested
ourselves?** Your rule asks for audited certificate checking. The audited
library still decides whether to trust the certificate, and our code can only
say no. A mistake in it could let through a certificate that was never
publicly logged. If no, we need a reviewed library that does this.

**Q3. May that day's checked revocation and CT data be used by the browser
for this one load?** You approved it for offline tests only.

**Q4. Are you satisfied that Apple's and Amazon's terms allow you to keep
and use this data privately?** We found no clear permission for the
[Apple list](decisions/237-ct-statement.md#reuse). This is your call, not a technical check.

**Q5. If Norton blocks the refresh, will you pause its web inspection for
those few minutes?** Also, may we replace the Amazon policy address if it
keeps answering 403? The address is part of what you approved.

**Q6. Which page should be first, and may we look at its certificate and
headers once from the Mac beforehand?** It needs an Amazon-issued certificate
of the kind above. We cannot tell which sites qualify without connecting.
If you want another site, its issuer's revocation list needs your approval too.

**Q7. Will you accept M2 without a move between displays of different
sharpness?** Both displays reported the same scale, so that check never ran.
Otherwise, connect one with a different scale. Recovery of the final
packaged services is also open, and items 3 and 24 would cover it.

**Q8. May we update Rust and macOS before the final build?** The alternative
is to accept the old versions for one load. Updating means repeating
the signed checks.

**Q9. On the day: do you approve opening this one page with this one
build?** Earlier answers do not count as this approval.

## Not needed for the first load

Scripts, forms, cookies, downloads, the new browser design, bookmarks for live
pages, our own DNS and distribution stay off or separate.
