# Project progress

**Current stage** · M1, M2 and M3 passed for the controlled fixtures.
M2 includes the owner's mixed-scale waiver.
J1–J3 passed on the isolated worker. M5 still needs S1–S3.
M4 reached a live HTTPS page. The development browser checks public
chains with webpki and macOS, and runs page scripts in an offline worker.
Distribution remains disabled.

See [milestones](../SPEC.md#milestones), [decisions](decisions/README.md) and
[earlier evidence](progress/2026-12-21.md). Newest entries come first.

## Described files

**2027-01-01 · Revision 1.94 · M4, R02, R05, F03, J01, S01–S02**

Sheets with an `integrity` attribute were never loaded, so the Bootstrap and
Kubernetes sites came without any style. They are now compared with their
digest, and so are scripts. [ADR 331](decisions/331-described-files.md).

## Presses on pages

**2027-01-01 · Revision 1.93 · M4, M5, B06–B09, J01–J03, S01–S04**

Buttons, menus, tabs and check boxes answer a press. Wikipedia's menus, the
side menu of DuckDuckGo and the slides on python.org work.
[ADR 330](decisions/330-presses.md) explains how, without a page that runs on.

## Parts side by side

**2027-01-01 · Revision 1.92 · M4, N01–N05, F01–F03, S01–S04**

A page's files now load six at a time. The Guardian's 120 pictures took 28 of
its 35 seconds on a home connection, one after another. Every file still
passes the same checks, as [ADR 329](decisions/329-side-by-side.md) records.

## Scripts on public pages

**2026-12-31 · Revision 1.91 · M4, M5, F01–F04, J01–J03, S01–S04, V01–V04**

Pages that build themselves with JavaScript now appear, such as DuckDuckGo
and SoundCloud, and menus that wait for it work on python.org and USA.gov.
Each run gets its own process without files or network.
[ADR 328](decisions/328-page-scripts.md) has the design, limits and gaps.

## News fronts

**2026-12-31 · Revision 1.90 · M4, R02–R09, F03, S03**

Captions stay above their photos, pictures come from the `source` that fits,
and the picture budget follows what a page really costs.
[ADR 327](decisions/327-news-fronts.md) has the measurements behind it.

## Imported sheets

**2026-12-31 · Revision 1.89 · M4, R02, R05, B06, S03**

Sheets that other sheets import load in up to three rounds, as on the Python
documentation. [ADR 326](decisions/326-imported-sheets.md) also covers pages
that lose only their large pictures and icon fonts.

## Whole sheets and floats

**2026-12-31 · Revision 1.88 · M4, R02, R05–R06, S03**

Large sheets are no longer dropped, boxes make room for all their floats,
layers below zero stay below, and `clip-path: inset()` cuts.
[ADR 325](decisions/325-whole-sheets.md) has the causes and what remains.

## Renderer cost

**2026-12-31 · Revision 1.87 · M4, R02–R09, F03, S03**

The New York Times and The Verge open now. Decoding, styles and scaling cost
less, pictures fit their place and their budget, and a page that still fails
is drawn without them, as [ADR 324](decisions/324-renderer-cost.md) records.

## Kept connections

**2026-12-31 · Revision 1.86 · M4, N01–N05, F01, S01–S04**

The parts of a page now share one verified connection to each site, as
[ADR 323](decisions/323-kept-connections.md) describes. Tests over loopback
cover a shared connection, one that the server closed, four doubtful endings
and a cut answer.

## Picture-heavy pages

**2026-12-31 · Revision 1.85 · M4, B06–B09, F02, R08–R09**

The app refused pages that name many pictures, such as Wikipedia's Mount
Everest, with "The page could not be drawn". The session's C boundary kept
the fixture ceiling of 64 short names after public pages moved to 128 long
ones. Every reader now takes that ceiling from one constant.

The notice of a new load makes the page a little shorter. The old page drew
itself again at that size, in the queue that the new page's scans share. On
the owner's Mac that held a load after a long article back by 2.6 s. A load
now leaves the old frames in place, which still cover the shorter view, and
the page catches up if the load ends without replacing it.

## Floats in relative boxes

**2026-12-31 · Revision 1.84 · M4, R05–R07**

Wikipedia's information boxes and thumbnails were laid out but hidden. A
relative box hands its finished items to a later layer, while its floats were
still waiting for the end of the surrounding flow. They stayed behind,
beneath the box's own backgrounds, and ignored its offset. A relative box now
takes its own floats along. Earlier floats around it wait as before.

## Demo page

**2026-12-31 · Revision 1.83 · M4**

A [recording](https://ayan-goel.github.io/browser-engine/) shows the signed
app at `9be3844d` on seven live sites. It joins captures of the app's own
window, cuts the waits and marks each click. The page lives on the `gh-pages`
branch and holds no build of the app. The README shows five of the captures.

The portfolio's headline now wraps in the app. On Wikipedia the space beside
an article stayed empty where its information box belongs.

## Shrinking pictures

**2026-12-31 · Revision 1.82 · M4, R05–R07, N03**

A picture with a percentage width kept its natural width as the least a flex
box could be. The photo on the owner's portfolio made its column wider than
the page. Such a picture now counts its percentage as zero while the box is
measured, as CSS Sizing 3 asks and as a percentage maximum already did.

The offline trial's server shares a thread with the browser child. It sealed
a 12 MiB reply inside one read, which may take one second, so a slow machine
reported a timeout. Two of about 25 runs failed, and every run did with three
busy loops on its core. Its own work is now off the clock. A run under the
same load passes, and no browser limit changed.

An inline drawing with a percentage width still vanishes in a box that sizes
to its content.

## Search results

**2026-12-31 · Revision 1.81 · M4, B06–B09, F01–F02, P01**

The signed app opened Hacker News, its comments, Wikipedia, GitHub, BBC News
and the owner's portfolio on the owner's Mac. Back and Forward returned at
once, words in the address field reached the result page and a closed section
opened. A pressed result showed an empty page, so
[ADR 321](decisions/321-back-and-search.md#result-links) now opens the
destination it names. A page without a title goes by its site.

GitHub's last repository tab still wraps onto the name below it.

## Mac check repairs

**2026-12-31 · Revision 1.80 · M4, R08–R09, S03**

Development renderers overflowed their service stack, because assertions kept
the interpreter's handlers from becoming jumps. Turn assertions off for that
one package. A page now paints on a 512 KiB stack in both profiles, and the
new test aborts without the change. Release builds were never affected. The
Mac studies now expect the CPU, memory, name and HTML limits of
[ADR 318](decisions/318-ordinary-sites.md).

Every Mac check in `make verify` passes, as do the signed composition,
access, binding, seal, ownership and verified launch studies in both
profiles. The fault worker now exceeds the current memory ceiling, and the
spinning worker reaches its CPU limit before the page deadline.

## Page sections

**2026-12-31 · Revision 1.79 · M4, R02, B06–B09, S03**

Closed `details` sections stay closed and open on a press, as
[ADR 322](decisions/322-sections.md) describes. BBC News no longer draws its
menu over the page. Tests cover nested and broken markup, the kept frame and
the absence of a request.

Drove the session against live sites from Linux. On Hacker News a story, its
comments, the second page, Back and Forward all worked, as did searches on
Wikipedia and Python and results from DuckDuckGo. Google's results and
Hacker News search need scripts and stay almost empty. All eight groups of the
Linux suite passed, as did every native live path check on the Mac.

## Back and search

**2026-12-31 · Revision 1.78 · M4, D01, B06–B09, F01–F02, P01**

Applied [ADR 321](decisions/321-back-and-search.md). Tests cover Back to a
page with a query, a submitted result that returns from memory without a
request, its removal once that copy is gone, and the text that may and may not
reach the search provider.

Raising the page limits had left older checks at their previous values. The
native packet, script, session, isolated exchange, renderer and allocation
checks now use the current ones. The page that may run scripts stays at
64 KiB. Applying rules allocates nothing for each element again. The reviewed
package list gained the WebP decoder and its two helpers, none of which holds
unsafe code or performs I/O.

## Recent pages

**2026-12-30 · Revision 1.77 · M4, B06–B09, F02**

Back and Forward now draw up to six recent pages from memory, as
[ADR 320](decisions/320-recent-pages.md) describes. Neither asks a server
again, so a dropped connection cannot lose the way back. The ordering checks
now cover kept pages in every short sequence of events, and new tests count
requests, limits and releases.

The first signed Mac build with these revisions passed its bundle inspection.
Its page checks then stopped at the page meant to exceed the renderer's
budget, which the larger budget now draws in full. That page became costlier.
The size checks then found that one run of text could hold only 1 MiB, half of
a permitted page. It now holds 2 MiB. All native page, limit, release,
privacy, restart and sandbox checks passed on the Mac after that.

## Page appearance

**2026-12-30 · Revision 1.76 · M4, B06–B09, R02–R09, S03**

Compared live sites with Chrome at 1200 by 800 and fixed what differed most.
[ADR 319](decisions/319-page-appearance.md) lists the additions. GitHub,
Wikipedia, MDN, PostgreSQL and a personal portfolio now keep their columns,
icons and pictures. Variables had been ignored in every text property, which
cost most current sites their type sizes and faces.

HTML inside a drawing used to end the style pass with a panic. A drawing's
descendants no longer enter the cascade as page elements. An image chosen for
a band no longer decodes before the band needs it, which let one page of nine
pictures finish within its fuel.

Updated tests that expected rejection of values now supported. Sampling tests
compare against a reference average instead of the nearest source pixel. All
engine tests passed, including a new set for these boxes. All tests of the
protocol, resources, session, broker, transport and isolator crates passed.
The complete repository suite and the signed Mac build have not run yet.

## Ordinary sites

**2026-12-30 · Revision 1.75 · M4, F01–F04, R01, S03**

Drove the shipping broker, session and sealed renderer against 32 live
sites from Linux with plain sockets and the Mozilla roots. Four opened. The
refusals had about ten causes, listed with their fixes in
[ADR 318](decisions/318-ordinary-sites.md). Afterwards 29 opened, among
them Wikipedia, Python, Rust, MDN, BBC, GitHub and DuckDuckGo results.
CERN failed path verification, Craigslist reset the connection and GNU
timed out. Several others answer unknown browsers with a block page.

A server that closes without a TLS goodbye used to lose a page that had
arrived whole. That matches the intermittent Back failure, which still needs
a live check. Tests cover early tickets, cut and unlabelled bodies, moves,
foreign parts, private destinations at every step, encodings, base and meta
policy. All tests of the resources, transport, protocol, session and broker
crates passed. The Mac channels carry the new sizes, with ten CPU seconds, 384 MiB
and twelve seconds for one drawing. They still need a build on the Mac.

## Site search sheet

**2026-12-29 · Revision 1.74 · M4, D01, B06–B09, P01, F02**

The [editor](decisions/317-site-search.md#d01--editing-on-the-mac)
shows the destination before typing. It leaves the original site in
place and drops drafts on cancellation. A sheet costs an extra interaction
compared with editing inside content but keeps typed text out of the page.
The loading notice omits query text. Added native light and narrow dark
captures and checks for empty, oversized and usable input. Native build,
capture comparison and live search still need the Mac. The previous
cloud run passed 607 engine unit tests, 29 focused engine integrations,
seven page hit tests and strict Clippy.

## Font setup cost

**2026-12-29 · Revision 1.73.3 · R07–R09, S03**

The 3,200-cell test exhausted the interpreter at `4b8b1a8c`. With
the control map it used 496,739,695 of 500 million fuel. Building each
[ASCII advance and kerning cache](decisions/316-public-type.md#first-use)
on first measurement brought the same workload to 482,424,506 and
12,517,376 bytes. A one-table render before and after used 68,158,300
both times. The first use pays the setup cost. Every face still passes
the same validation at load.

All 34 font tests, seven checkpoint tests and ten isolated table,
pan and style checks passed. Remeasured the first pauses at 6,303,000
and 6,316,000 fuel. With the same 5,000 step the counts advanced from
23,680 to 56,320 and 23,040 to 55,680. A captured public page's second
band matched native bytes including the visible search hit. No change
to the runtime limits. The signed build still needs verification.

## Search intent

**2026-12-29 · Revision 1.73.2 · M4, F02, P01, B06–B09, S03**

The session resolves a [proposed field](decisions/317-site-search.md)
twice, before editing and on submission. Checking visibility again costs
a hit lookup but prevents a retained offscreen band from supplying an
action. Keep a submission flag across redirects and fragment changes so a
query-free result cannot reappear through history. Four new session tests
passed for stale and forged hits, clicks without text, failure privacy,
and replay. All 59 session tests passed in debug and release, including
the C bridge, as did strict Clippy. No native editor or public submission yet.

The new hit map shifted the start of paint in both renderer modes. The
old observations reached a finished frame. Measured two interior pauses
at 10,397,000 and 10,410,000, retaining 5,000 between samples. The fills
advanced from 23,040 to 55,680 and 22,400 to 55,040 pixels. All seven
release checkpoint tests, five style tests and two pan tests passed,
including the new sandboxed table search hit. Runtime budgets stayed fixed.

## Search fields

**2026-12-29 · Revision 1.73.1 · M4, R09, B06–B09, F02**

Bind a [field and its submitter](decisions/317-site-search.md) through
the existing clipped hits. A separate grant stays with the committed
document so a forged renderer reply cannot grant permission. The ordinary
link path ignores these hits. No native editing or submission yet.

The prior resource slice passed 121 tests in each profile. Three new
tests reproduced the missing behavior on the old tree. All seven page
pan tests, the broker permission test, four session policy tests and
strict Clippy on the five affected crates passed with the change.
The signed Mac path and isolated paint checkpoints await integration.

## Search policy

**2026-12-29 · Revision 1.73 · M4, F01–F02, P01, B06–B09**

[Site search](decisions/317-site-search.md) starts with an offline
destination and document check. Encode only one typed field. Discard
supplied query pairs so they cannot ride along. Conservatively decline
restricted forms until redirects can honor their policies. Nine public
policy and two encoding tests passed, including stale documents, mixed
policies, sensitive names, invalid hosts and UTF-8. No UI, service
permission or live submission yet.

## Offline refusal reasons

**2026-12-29 · Revision 1.72.2 · M4, F03, S04, V01**

Compared the signed Mac replay at `704d5e0d` with both profiles of
`fcee0c69`. Six file hashes, seven path controls, linkage, three paths,
dates, result 5 and absent CT, revocation and expiry evidence agreed.
The first two OSStatus values moved together from −67825 to −67635.
Expiry stayed at −67635. The old assertion rejected the new pair.

A separate sandboxed diagnostic copy still reported incomplete revocation
on all three inputs, wrong name and expiry where expected. The extra CT
error in the [original diagnostics](#offline-apple-trust-study) was absent.
The SDK reports the most serious error. The public result does not say
why the OS changed its diagnostics. Match only the two observed triples
and test all 64 combinations with success and an unrelated error included.
Keep the remaining assertions, production CT requirement and network
restrictions intact. Both profiles still need a run with this change.

## Font checksums

**2026-12-29 · Revision 1.72.1 · R07, V01–V03**

Appending four font hashes changed the manifest pinned by the archived
native report. Restore the exact earlier file and check the new four
independently in the same build. The two manifests concatenate to the
exact prior combined file. Both checks passed, as did all five benchmark
checks in each Python mode. No reports or validation rules changed.

## Page hyperlinks

**2026-12-29 · Revision 1.72 · M4 · B01, F01–F02, R09**

The signed Mac build rendered the live front page with the new stylesheet
and fonts. A click on the New link opened the latest stories. Page Down
reached item 14. Back encountered a connection failure. The logo and arrows
remain missing. At equal width the replay returned only eight clickable
regions. Allow explicit HTTPS addresses and named local queries in v4
only. The same capture then yielded 110 regions. Public destination checks
still run on every click, and blocked ports and local hosts were refused.
Both profiles passed 133 protocol and session tests. All seven checkpoint
tests and nine isolated renderer checks passed.

Four new font faces moved setup past both partial paint samples. Measure
the midpoint of the same 320 × 240 fill, then choose the adjacent pair
farthest from the edges. At 10,425,000 and 10,423,000 fuel the samples
were 23,680 to 56,320 pixels and 24,640 to 57,280. The second slice,
pixel assertions and production budgets are unchanged.

## Link styles and sans-serif text

**2026-12-29 · Revision 1.71 · R05, R07–R09, P03**

The same 880 px Chrome reference exposed two missing features after
the sheet loaded. [Link rules and a sans-serif fallback](decisions/316-public-type.md)
replace default blue underlining and serif letters when the author requests
other styling. The unvisited selector case failed before implementation
and now passes. The page receives no history information. The 606
engine unit tests and 29 font and default style tests passed. On the
captured HTML and CSS the first 19 stories fit as in Chrome. The SVG
icons remain absent, and the isolated live build still needs comparison.

## Versioned resources

**2026-12-29 · Revision 1.70 · M4 · F01–F04**

The Chrome comparison exposed a missing versioned stylesheet. Both
synthetic query names disappeared before the first fetch. Preserve
their exact identity through discovery, deduplication and raster.
The two-scan test now matches the intended pixels. An omission test
checks the shell receives the name without the query. Both profiles
passed 131 protocol and session tests.

## Live link clicks

**2026-12-29 · Revision 1.69.2 · M4 · B01, R09**

The text overlay discarded mouse releases on public pages because the
renderer exposes no text spans. Track the pressed document, operation
and pixel separately from bundled text selection. The panning test now
uses native press and release events and checks drag, double-click and
invalidation. The signed Mac panning and navigation tests passed.

The preceding metadata change alone did not fix the Example.com and
IANA refusals. Their exact cause remains open.

## Cache diagnostics

**2026-12-29 · Revision 1.69.1 · M4 · F02–F04**

The signed system-trust build rendered Hacker News and two Rust Book
pages. Back and Forward worked between the two Rust pages. Example.com and IANA
returned policy errors. The broker reproduced that failure with a
synthetic CF-Ray field. Ignore five inert fields by name and keep
unknown policy, framing, origin and CSP checks. The reader has no
shared cache. All 128 resource and transport tests passed in both
profiles. Live confirmation of the cause is pending.

## System trust

**2026-12-28 · Revision 1.69 · M4 · F03, S01–S04**

[The network worker](decisions/315-macos-trust.md) checks public sites
without a per-issuer download. The synthetic TLS exchange accepted the
matching chain and refused a wrong name, time, issuer, system rejection,
malformed anchor and substituted anchor. The packaging checks require all
system verification imports exclusively in the signed network worker.
Both Linux profiles passed 320 TLS, transport and broker tests. Native
and public compatibility still need verification.

## Fourth Amazon issuer

**2026-12-28 · Revision 1.68.1 · M4 · F03, S03–S04**

The existing CCADB export contained [M02](decisions/311-reusable-https.md#fourth-issuer).
OpenSSL verified the intermediate against Amazon Root CA 3. The browser
adds it to the same renewal batch so issuer rotation cannot trigger a
site-specific request. Both builds passed 309 broker and TLS tests, and
both Python modes passed 88 maintenance tests. The retired trial still
refuses M02. No lists
were downloaded and broader issuer coverage remains open.

## Early Hints

**2026-12-28 · Revision 1.68 · M4 · F02–F04**

A 103 before a valid page produced an invalid-status error. The public
broker now discards [Link hints](decisions/314-early-hints.md) without
speculative requests. Five offline cases passed across every split,
including final policy enforcement, cancellation and cumulative limits.
The encrypted test split hints across TLS records and delivered only
the final chunked body. Both profiles passed 127 resource and transport
tests. Live server behavior remains untested.

## Issuer renewal

**2026-12-28 · Revision 1.67.1 · M4 · F03, S03–S04**

The next regular update adds M03 and M04 together. The offline test
compared equally fresh sets after the original control correctly expired
at 24 hours. The new path passed only with the added issuer and matching
name. Interrupted updates, partial records and a later rollback failed.
Both profiles passed 309 broker and TLS tests. The actual downloads
and signed app still need a Mac run.

## Issuer scope

**2026-12-28 · Revision 1.67 · M4 · F03, S03–S04**

All nine pairings of pinned issuers and named lists passed the offline
comparison, as did the leaf checks. Each profile passed 195 TLS tests.
Keep a separate name per issuer so
a valid signature cannot extend a partition’s coverage. This does not
add lists to the current installation. Mozilla’s client guidance asks
for consultation before launch, so the compact reader remains offline.

## Signed responses

**2026-12-28 · Revision 1.66.3 · M4 · F03, S03–S04**

The reader consumes one complete response plus a separate PEM chain.
Four offline cases passed, including a synthetic signer rotation and
a changed file reference. The synthetic intermediate initially lacked
code-signing usage. Correcting its fixture preserved webpki’s strict
check. Both profiles passed 193 TLS tests. No production collection
has been fetched.

## Verified timestamps

**2026-12-28 · Revision 1.66.2 · M4 · F03, S03–S04**

Use the authenticated receipts directly so a rejected extra log cannot
expand coverage. Keep up to 16 log IDs and timestamps for this handshake.
The pinned Amazon vector passed the issuer, serial, duplicate and altered
receipt checks. Both profiles passed 189 TLS tests and the OpenSSL
reference passed offline. Compact status cannot authorize a connection.

## Complete filter sets

**2026-12-28 · Revision 1.66.1 · M4 · F03, S03–S04**

Canonicalization covers every channel before selecting the default one.
Six offline tests covered ordering, missing or changed attachments,
duplicate IDs, stale or conflicting records, a broken update chain and
a changed channel. All 186 TLS tests passed in each profile. Live data
and page admission remain separate.

## Compact revocation data

**2026-12-28 · Revision 1.66 · M4 · F03, S03–S04**

[ADR 313](decisions/313-compact-revocations.md) records why individual
list downloads cannot cover the wider web. Both complete Firefox fixture
sets produced the expected four outcomes. The in-tree verifier authenticated
Mozilla’s historical test message and rejected the wrong signer, wrong
root, expired chain, changed payload and altered signature. All 180 TLS
tests passed in each profile. No new page
or network authority is enabled.

## Rebuilding after expiry

**2026-12-28 · Revision 1.65.1 · M4 · F03, S03–S04**

A local rebuild keeps the exact bytes and times from a previously
verified installation. The installer verifies issuer signatures, log pins
and list numbers at the recorded check. The page worker still requires
fresh data at the actual time. This lets the broker renew an old installation
without treating a rebuild as a new download. Both profiles passed 242
broker and TLS unit tests. Both Python modes passed 88 maintenance tests.

## Automatic security data

**2026-12-28 · Revision 1.65 · M4 · F02–F03, S01–S04**

The signed service checks issuer data after accepting the address but
before the page worker starts. A due refresh shares the same timeout,
Stop signal and worker slot. The service sends its verified record on
the private pipe before the URL. The page worker independently checks it.
Both Rust service variants compiled and five malformed inputs made zero
network calls. Storage tests covered Stop and refusal before launch.
New live downloads and successful on-device renewal remain unverified.

## Maintenance workers

**2026-12-28 · Revision 1.64.1 · M4 · F02–F03, S01–S04**

Each fixed security file travels through a separate confirmed worker.
The service compares the echoed identity and checks the worker's exit
and resource use before accepting any bytes. Synthetic tests rejected
a changed address, cancellation and a message for another role. Each of
four malformed launch cases returned no data and made no network calls.
Both worker profiles and 87 maintenance tests passed. No live
update has run. The service still needs to schedule the transaction.

## Publisher connections

**2026-12-28 · Revision 1.64 · M4 · F02–F03, S03–S04**

The maintenance client can request only a known issuer list, the CT list,
its schema or its policy. Synthetic TLS peers checked the exact GET after
authentication and no GET on failure. The file decoder refused redirects,
compression, conflicting framing and oversized bodies. Both profiles passed
298 TLS, HTTP and transport tests each. Broker integration
remains open. No publisher request was made.

## Refresh persistence

**2026-12-28 · Revision 1.63.1 · M4 · F03, S03–S04**

The broker store keeps the most recent attempt and the last complete
issuer snapshot together. It locks the directory across replacement and
rechecks expiry after syncing. A failed attempt blocks reuse of the old
snapshot. Three private store tests and twelve browser trust cases passed
in both profiles. The store has no access to browsing history. Live publisher
requests and integration into the service are still pending.

## Issuer refresh

**2026-12-28 · Revision 1.63 · M4 · F03, S03–S04**

The updater charges a full day before its first request. A successful
replacement retains the installed issuer identities and the new signed
numbers. An expired snapshot can still expose a rollback. The tests use
disposable authorities and memory-only responses. Four refresh cases and
all ten browser trust tests passed, as did Clippy. Storage and transport
are still separate work. The Mac suite resumed after disk cleanup.

## Wide-page paint observations

**2026-12-28 · Revision 1.62.1 · M4 · R08–R09, S03, V01**

The signed Mac app revealed and activated the clipped link once. Moving
to either horizontal edge fetched nothing. In the full suite the old
v4 pause missed the partial fill. The [recalibration](decisions/071-paint-checkpoint.md)
measured 19,200 then 51,840 colored pixels for v2 and 20,160 then 52,800
for v4 on Linux. The second slice remains 5,000. Add the isolated pan case
to regular verification.

## Wide pages

**2026-12-28 · Revision 1.62 · M4 · R03–R05, B01, S02–S03**

[ADR 312](decisions/312-wide-pages.md) adds sideways movement for web
pages. Horizontal wheel events and arrow keys request a fresh view of
the same document. Five tested scales revealed the rightmost link
without widening media queries. The nested clip and fixed control stayed
in place. The embedded renderer matched native pixels and links. Session,
frame, C interface and stale reply tests passed. Signed Mac checks are pending.

## Issuer signature coverage

**2026-12-28 · Revision 1.61.2 · M4 · F03, S03**

The browser now uses webpki for P-256, P-384 and RSA revocation list
signatures. Direct tests covered wrong keys, altered signatures and
unsupported PSS parameters. All 167 TLS cases passed in each profile.
The trial keeps its P-256 restriction.
No new issuer was activated and no publisher was contacted.

## Broker startup data

**2026-12-28 · Revision 1.61.1 · M4 · F03, A03, S01–S04**

The local HTTPS build reads the saved batch without downloading anything
or selecting a site. It verifies the receipt and seals the bounded inputs
inside the signed network worker. This keeps page IPC separate from
security updates. Automatic renewal and broader issuer coverage remain open.
A malformed input initially reached the protocol error handler. The worker
now returns a certificate failure before DNS. Both profiles passed 218
broker and TLS unit cases each. The release child returned that same
refusal for invalid startup bytes. The signed Mac build passed 221 unit
cases and checks of its five programs, four pins and broker-only grant.
The screen was locked before a live test of this build.

## Reusable HTTPS

**2026-12-28 · Revision 1.61 · M4 · A03, F03, S01–S04**

The DNS fix let the signed app load Amazon’s Root CA 3 page on the first
submission. Its logo, styles and links appeared. The right edge clipped.
The app closed and the last single-use build was retired.

[ADR 311](decisions/311-reusable-https.md) separates site names from signed
issuer data. The debug and release runs passed 170 TLS and transport tests each,
including independent hosts, name mismatch, missing
or revoked issuers, substituted logs, expiry and rollback. The reusable
broker still needs the private data source and more issuer coverage.

## Tab switch scroll stability

**2026-12-28 · Revision 1.60.1 · M2 · B01–B03, B5, B13, D01, V01**

Verification of the DNS changes stopped on low Mac disk space.
The resumed signed page test reported a changed scroll after
operation 37. A disposable build with the loading state laid out
reproduced the exact 28-point loss. The viewport briefly reached
624 points instead of 596. [ADR 310](decisions/310-tab-resize-order.md)
moves the existing layout pass before page attachment. Keep every
scroll, history and signed pixel assertion. In the focused signed
run all five operations passed. Each comparison retained the exact
618.6314734375001 pt scroll through the 552 and 596 pt heights.
The 624 pt intermediate resize no longer occurred. The source
includes the forced loading layout and no diagnostic output.

The Linux local-file run previously lost its reply in set-clear.
A diagnostic run of the same worker reproduced exit 10 at the
100 ms elapsed deadline. Under contention one exit consumed only
87 ms of CPU. CPU time alone cannot establish that the elapsed
budget held. Keep the original worker and assertions unchanged.

## Trial DNS and single submission

**2026-12-28 · Revision 1.60 · M4 · F02–F03, A03, S01–S04, V01–V04**

The corrected fixture base passed 1,872 Linux and 1,935 Mac Rust
checks. The private candidate passed all 39 Mac stages. Cold and
cross-directory builds reproduced both exact renderers. The difference
came from embedded source paths. Two clean remapped builds agreed on all
67 compiler records, with only the guest changed since the older layout
snapshot. Signed role, grant, source and digest checks passed.

The first window opened once. Ayan confirmed two submissions.
The first reported a timeout with Retry available. No page was
displayed. The broker left no application log. The Mac resolver
showed three IPv4 addresses and no IPv6 callback before each
ten-second deadline. Its first upstream IPv6 answer had no address.
[The lookup](decisions/308-dns-completion.md) ended before TCP,
TLS or HTTP. No renderer launched. The app and services exited.
All five executables still matched the signed inventory. Retired the
app, child and private copy, preserved the spent marker and original
record, and restored the empty public guard.

[The operator rule](decisions/309-trial-operator.md) requires one
document across tabs and windows, even after failure or cancellation.
The trial no longer offers Retry. The original negative-result and
repeated-document Rust regressions failed before correction and
passed after it. Linux passed 210 broker and resource tests in each
profile, Clippy and all 21 readiness, inspection and inventory checks.

On the Mac, the original resolver timed out on the LocalOnly missing
name after two seconds. With explicit negative callbacks, all 14
resolver and scope checks passed in each profile. The signed reply
fixture kept exactly one opening after success, an HTTP error or Stop,
including a repeat, another tab and another window. The failure did
not offer Retry. These checks used no external addresses. Full suites
and a fresh reviewed candidate remain required.

## Trust fixture layout

**2026-12-28 · Revision 1.59 · M4 · F03, S04, V01–V04**

The restart review at `d82527bd` passed 1,872 Linux and 1,935 Mac
Rust checks, all 39 Mac stages and both four-launch sequences.
The signed inventory matched. The two new RustSec records at
`9cf119a0` covered no locked package. The 60-package comparison
had no outstanding match.

Private preparation checked the original receipt, scope, three files
and dates. The candidate passed its own workspace check, including
the compiled evidence test. The debug offline trust study then failed
to compile. It copied the pinned fixture beside its exporter but
omitted the repository path used by the material constant.
The signature study had the same omission. No network build followed.

Both [temporary workspaces](verification/network.md#offline-apple-trust-study)
now preserve the source path. The historical exporter always reads
that location, so the public build covers the same dependency. This
avoids a second copy in another directory or a private path override.
Both studies reproduced the missing file on Linux before staging
was corrected. Seven path controls, two status checks and Clippy
then passed in each profile on Linux. The original hashes, issuer
checks and test filters remain in place. Repeat all checks under the [preparation review](decisions/307-preparation-review.md#test-workspace-correction)
using the same evidence. No new download or authority.

## Signed restart checks

**2026-12-28 · Revision 1.58 · M2, M4 · B5, B13, A01–A03, S02–S03, V01**

At `5a683eb7`, 1,872 Linux and 1,935 Mac Rust tests passed with
none ignored. All 39 Mac stages passed. Both live-path builds
refused the replacement when confirmation was withheld. They kept
the earlier page, denied further loads and cleared the receipt on
close. All 40 stop attempts overlapped a running load in each build.
The [source and inventory review](self-audit.md#static-trial-preparation-review)
matched all five offline roles, the lock and the renderer.

[ADR 306](decisions/306-signed-restart.md) adds a four-launch check
to the compiled-reply host. The signed Mac run kept its sibling
usable after worker loss. The same package exited 73 while idle
and 74 with a pending image, then opened to an empty start page.
Every launch accepted only the explicitly submitted requests. All
five roles, four pins and the full signing digest matched across
launches. No service was left running at the path checks.

Together with the existing [loading and idle loss checks](verification/shell.md#signed-tab-recovery),
[profile checks](verification/shell.md#signed-native-host), desktop
evidence and the owner's waiver, this meets the M2 fixture cases.
No claim about restarting a production service in place. Reopening
the application remains a manual action.

The [review](decisions/307-preparation-review.md) keeps the private
preparation step blocked until this exact change passes both full
suites, signed inventory review and merge. No publisher or candidate
request, network permission or trial bundle.

## Confirmed broker release

**2026-12-28 · Revision 1.57 · M4 · A03, S02–S03, N01–N02, V01**

The CT changes at `23dae68b` passed 1,872 Linux and 1,935 Mac Rust
checks, none ignored. Linux also passed 44 reserved worker and 25
local-file cases. The two single-switch tests passed separately.
With both CT switches, 256 tests passed with no evidence compiled in.
The release broker passed 99 checks. All 39 Mac stages passed.
The five-role signed offline inventory matched the tree, lock and
renderer. Both Python modes passed 84 maintenance tests. The saved
snapshot, receipt, signatures and M01 point still matched after merge.

The next [source review](self-audit.md#broker-release-review) found
that the painting queue waited for broker shutdown but never checked
its result. A signed offline test on the same source withheld the
positive reply after the real child ended. The replacement page
appeared. [ADR 305](decisions/305-confirmed-release.md) retains a
per-document result so later redraws must meet the same rule.

The focused signed test then kept the earlier page, reported failure
without changing history, refused a later load and released the last
receipt on close. Full verification of this correction is pending.
No publisher refresh, network grant or public load.

## CT schema identity and state revisions

**2026-12-28 · Revision 1.56 · M4 · F03, S04, V01–V04**

The pinned schema identifies itself with the same v5 address that
the saved list names. [ADR 304](decisions/304-ct-state-revisions.md)
records the exact comparison and the state revision rule. Keep both
checks in the reader. The receipt now reports the schema key without
its value. No previous receipt changed.

Two Rust regressions and the receipt test failed before the change.
Linux passed 157 TLS tests per profile and Clippy. All 84 maintenance
and nine readiness tests passed in both Python modes. A disposable
offline Mac test of the patched Rust sources received the same saved
bytes over a pipe. It verified both signed lists, M01 scope, webpki
path and name, and the embedded CT receipts. Wrong name, missing
issuer, changed digest, raised rollback floors and the first expired
second refused. The preceding second passed the age test. An
ordinary build still refused to open a trial.

Full suites and final candidate checks remain pending. Keep the
[preparation stop](trial-day.md#stop-here-today) in force. No second
publisher fetch, connection to the page, prepared bundle or trial app.

## Offline trial review

**2026-12-28 · Revision 1.55.1 · M4 · F03, S04, V01–V04**

At `64df42b5` both full suites passed on tree
`e3bb433f3cd460a7d0f1eb52cde39df4d7312a1c`. Linux passed 1,869 Rust
checks, 592 CSS vectors, 44 reserved worker cases and 25 local-file
cases. All 39 Mac stages passed with 1,932 Rust checks. Neither
platform ignored a Rust test. The signed offline inventory matched.
The [trial review](self-audit.md#december-28-offline-review) records
the source comparisons, coverage and outstanding checks.

The private Mac record and receipt agreed. Both list signatures,
the M01 point on the previously checked leaf, review pins and dates
passed the maintenance checks. First expiry remains 05:14:36 UTC
on December 29. No new batch or connection to the page.

A disposable TLS unit test on the Mac passed the restored bytes
through a pipe to the Rust reader. This kept the build constant empty
and the publisher data out of build products. The first harness build
needed a qualified module name to distinguish the scope code from
its tests. The reader then refused the list with `List(Undocumented)`
before completing certificate admission. The receipt omits the
top-level `$schema` key because its filter excludes dollar signs.
The saved schema also requires a string `version` for each log state.
All 172 states have one. Both shapes fall outside the current reader.

Keep the [stop before step 9](trial-day.md#stop-here-today). Do not
strip fields or follow the embedded address. The pinned schema and
the reference in the list have different addresses. Review the
reference and version semantics before changing the reader. No app
was prepared, signed for networking or opened.

## Certificate exclusion refresh

**2026-12-28 · Revision 1.55 · M4 · F03, S04, V01–V04**

The M01 fix at `99d565a1` passed 1,868 Linux and 1,931 Mac Rust
checks. All 39 Mac stages completed after resuming at the isolated
tests following a disk stop. The Linux picked-file suite previously
hit a task deadline. With the same binaries and unchanged limits,
all 25 cases passed on a core selected by a separate allocation
workload. The 83 maintenance tests passed in both Python modes on
both systems. The signed inventory matched the source tree.

After merge the owner-confirmed clock, certificate and exact point
checks passed. The owner accepted a single final blank line on the
otherwise exact certificate comparison for that attempt only.
The one approved retry staged one verified offline set. The signed
M01 point matched. The first expiry is December 29 at 05:14:36 UTC.
The retry cannot be repeated. No trial build or public load followed.

The December 28 comparison matched both IANA XML digests and all
51 prefix and neighbor cases. NSS and upstream root source matched
[ADR 102](decisions/102-trial-review.md). The CCADB roots export
had SHA-256 `015cee931bd72dc2821f20ffc93af8db19f56df1c7227cd9575b230388e31295`.
All 167 certificate fingerprints and 112 website root subjects,
keys and constraints matched. The V5 report required [three new
denials](decisions/303-ccadb-december.md). The regression failed on
the old table. The updated table matched the report and reconstructed
the entire previous snapshot. Linux passed 154 TLS tests in each
profile and TLS Clippy. Full suites and the remaining audit are
pending. Keep trial preparation blocked.

## M01 list scope

**2026-12-27 · Revision 1.54 · M4 · F03, S01–S04, V01–V04**

The owner accepted one trailing empty certificate output line for the
evening preflight. All expected fields matched. The second batch
downloaded all five sources and matched the three reviewed Apple
digests. The signed M01 list had a critical scope field. The old
profile refused it and retained zero snapshots. No trial was signed
or opened. The free-form value of that field is unknown.

[ADR 302](decisions/302-m01-scope.md) limits the new path to a direct
named list covering end entities for all reasons. Both readers verify
the exact encoding. The saved certificate passed the pinned leaf
and distribution point check locally. No new request was made for
that comparison. The owner approved one retry after both suites,
review and merge. That reservation is still unspent.

The previous readers refused matching signed synthetic lists. With
the change, [34 Rust trial tests](verification/network.md#m01-scope-and-retry)
passed in debug and release, including revoked and uncovered leaves.
Clippy and 83 maintenance tests in each Python mode passed on Linux.
Full verification and Mac testing remain open. An earlier picked-file
test at `49ad218c` ended before returning a frame. The diagnostic
rebuild stopped on changed sources before testing, so the exit cause
is unconfirmed. Recheck that suite on the exact combined tree.

## Trial signing consent

**2026-12-27 · Revision 1.53 · M4 · A03, F03, S01–S04, V01–V04**

[ADR 301](decisions/301-trial-signing-consent.md) records the owner's
separate decisions on signing and opening. The earlier material comment
required a final build decision before its digest could exist. The
runbook now agrees with the first-load checklist on the order. No
executable logic, grants or locks changed. The evidence constant
remains empty. On Linux both source guards, 74 maintenance tests,
nine readiness tests in both Python modes, six inspection cases,
six inventory cases and 383 document checks passed. The second
batch and technical review are still open.

At `de6e4375` Linux passed 1,864 Rust checks, 592 CSS vectors, 382
documents, 44 reserved worker cases and 25 picked-file tests. The
Mac's signed recovery and parent checks at `f0cc4c42` passed before
the interrupted run. The offline timing case spanned more than nine
hours of wall time and timed out. Its original failure record is
retained separately. The remaining Mac checks are still open.

## Class replacement results

**2026-12-27 · Revision 1.52.1 · M5 · J01–J03, R03, R05, S03, V01–V04**

The three [ordered class cases](verification/script.md#live-class-replacement)
failed on the previous binding. With the sources at `cd810360`, all
44 reserved cases and release worker Clippy passed on Linux. Collisions
kept the first position in both directions. Conversion edits were
visible to the same call. All pixels matched the expected color under
each of the four style policies. Full and signed checks remain open.

## Live class replacement

**2026-12-27 · Revision 1.52 · M5 · J01–J03, R03, R05, S03, V01–V04**

At `1b03b835` Linux passed 1,864 Rust checks, 592 CSS vectors,
381 documents, 41 reserved cases and 25 picked-file tests. The
Mac went offline during the notice suite. Its result is pending.

[ADR 300](decisions/300-class-replacement.md) scans the current
attribute for each list operation. This avoids stale values after
direct edits. A single checked replacement preserves the old token
on failure. The expanded compiled DOM action case exited 3 with the
old binding and 0 after the change on Linux debug. Formatting passed.
The [reserved comparisons](verification/script.md#live-class-replacement),
full suites and signed checks remain open. Public scripts stay off.

## Tree membership results

**2026-12-27 · Revision 1.51.1 · M5 · J01–J03, R03, S03, V01–V04**

The compiled DOM list case passed in Linux debug. The first baseline
filter also selected an older delegation case. Selecting only the
[membership module](verification/script.md#tree-membership) confirmed
all three new cases failed without the change. At `9ef1a293` all 41
reserved worker cases passed in release, including that delegation
case. The detached target retained its owner and the original document
received the event. The final blue frame matched every pixel. Release
worker Clippy passed. Full and signed checks remain open.

## Tree membership

**2026-12-27 · Revision 1.51 · M5 · J01–J03, R03, S03, V01–V04**

At `2b606fa7` Linux passed 1,864 Rust checks, 592 CSS vectors,
380 documents, 38 reserved cases and 25 picked-file tests.
The Mac suite for the earlier notice fix is still open.

[ADR 299](decisions/299-tree-membership.md) separates live parent
walks from the saved dispatch path. Each check walks the current
chain without allocating wrappers. The expanded DOM list case failed
on the earlier implementation. Formatting passed. The [membership
comparisons](verification/script.md#tree-membership), full suites
and signed checks remain open. Public scripts remain disabled.

## Reflected attribute results

**2026-12-27 · Revision 1.50.1 · M5 · J01–J03, R03, R05, S03, V01–V04**

The expanded DOM list case passed on Linux debug. The three
[reserved comparisons](verification/script.md#reflected-id-and-visibility)
failed on the previous implementation and passed with the sources at
`cdd18659`. The first duplicate ID followed document order after a
move, an empty ID remained unassigned, and visibility changes matched
the reference pixels under all four style policies. All 38 reserved
cases and release worker Clippy passed. Full and signed checks remain
open. An until-found attribute remains hidden until explicitly removed.

## Reflected ID and visibility

**2026-12-27 · Revision 1.50 · M5 · J01–J03, R03, R05, S03, V01–V04**

At `f0cc4c42` Linux passed 1,864 Rust checks, 592 CSS vectors,
379 documents, 35 reserved cases and 25 picked-file tests.
Mac verification of the combined notice fix remains open.

[ADR 298](decisions/298-reflected-attributes.md) uses the live store
instead of shadow properties. This keeps the existing lookup cost
and fixes the empty ID match. The expanded compiled DOM list case
failed on the earlier implementation. Formatting passed. The
[paired VM checks](verification/script.md#reflected-id-and-visibility)
and full suites remain open. The until-found value has no automatic
reveal behavior. Public execution remains disabled.

## Recovery notice captures

**2026-12-27 · Revision 1.49.1 · M2 · D01, B5, B13, N01–N02, S02, V01**

A dedicated offscreen host using the changed Swift files at `e186ba43`
with the earlier fixture library at `e563d688` passed 96 consecutive
signed recovery sequences. It ran both loss phases, stale delivery,
Stop and manual recovery with the stronger geometry check. This
isolated the original failure from profile setup. Full checks on the
combined tree remain open.

Compared with [Galley's trusted rows](decisions/246-galley.md#trusted-rows),
both 480 by 340 pt content captures show the complete 44 pt notice
between the address and the retained, scrolled page. The [loading
loss](design/galley/recovery-loading.png) shows the failed fixture
destination and Retry. The [idle loss](design/galley/recovery-idle.png)
asks for Reload and shows no failed address. The focused guide link
is visible in both. These synthetic captures omit the window frame.

## Selected tab notice

**2026-12-27 · Revision 1.49 · M2 · D01, B5, B13, N01–N02, S02, V01**

The signed script study at `e563d688` passed the exact parent rule
and the lost reader check. The Mac suite then failed at the signed
host's visible exit notice assertion. That revision did not advance
main. Linux at `a88d4a62` passed 1,864 Rust checks, 592 CSS vectors,
378 documents, 35 reserved worker cases and 25 picked-file tests.

In a focused signed offscreen host, background loading loss left the
correct message in a 480 by 0 pt notice on runs 6 and 14 of separate
series. The 44 pt constraint was active. Explicit invalidation of the
notice and parent restored the row. Invalidating only the parent at
the height change still failed on run 22. [ADR 297](decisions/297-selection-notice.md)
checks for stale geometry after selection instead. A prototype passed
64 consecutive recovery sequences. The signed regression now checks
both edges and the actual height in addition to message, focus,
scroll, history and retained scene. Full verification remains open.

## Attribute presence results

**2026-12-27 · Revision 1.48.1 · M5 · J01–J03, R03, R05, S03, V01–V04**

The three [presence cases](verification/script.md#attribute-presence)
failed without the implementation. The same tests passed with the
source at `6efc4ff2`, along with all 32 other reserved worker cases
and release Clippy on Linux. The revealed element matched the literal
page under all four style policies. A name conversion that changed
the attribute ran once. Removal freed a slot after the 257th insertion
was refused. Full Linux, picked-file and Mac checks remain open.

## Attribute presence

**2026-12-27 · Revision 1.48 · M5 · J01–J03, R03, R05, S03, V01–V04**

At `33cc4f86` all 39 Mac stages passed, with 1,913 Rust results and
none ignored. The signed study contained both script markers and
refused all nine invalid stream arrangements. The static roles passed
the exclusion checks. The source tree matched Linux with no new
containers. At `e563d688` Linux passed 1,864 Rust checks, 592 CSS
vectors, 377 documents and 32 reserved cases. Cargo selected the
expected test owner. The Mac decoded both expected facts on an
empty synthetic executable. The full signed study remains open.

[ADR 296](decisions/296-attribute-presence.md) shares the checked
mutation store with two additional element methods. A native lookup
keeps page overrides out of the decision. The compiled DOM list test
failed before implementation and passed afterward in Linux debug.
Formatting passed. The [reserved comparisons](verification/script.md#attribute-presence),
full suites and signed checks remain open. No public page was loaded.

## Inline worker parent rule

**2026-12-27 · Revision 1.47 · M5 · J01–J03, S01–S04, V01–V04**

At `254be146` Linux passed 1,864 Rust checks, 592 CSS vectors,
376 documents, 32 reserved worker cases and 25 picked-file tests.
The signed owner loss case remains open.

[ADR 295](decisions/295-inline-parent.md) proposes a reverse launch
rule on a worker copy. A separate verifier avoids a circular code hash
dependency but relies on the private study directory. Three [portable
controls](verification/script.md#inline-worker-parent-rule) passed in
normal and optimized Python using synthetic records. Full Linux
selection, Mac format validation and actual constrained launch are
pending. No production sender or public input is approved here.

## Inline worker owner loss

**2026-12-27 · Revision 1.46 · M5 · J01–J03, S01–S03, V01–V04**

At `ae80a100` all 39 Mac stages passed with 1,899 Rust results,
none ignored. The worker refused both live identity mismatches before
input. The integrated case passed measured exit and forced stop during
delivery. The source tree matched Linux and no container was added.
At `33cc4f86` Linux passed 1,864 Rust checks, 592 CSS vectors, 375
documents and 30 reserved worker cases. Both embedded fragments were
present. Signed checks for that revision remain open.

[ADR 294](decisions/294-inline-owner.md) observes the reply reader
because request EOF is normal. It adds two observations per active
sample. Both [continuity tests](verification/script.md#inline-worker-owner-loss)
failed without this check and passed with it. An isolated Linux harness
running the watchdog around a blocked read exited 0 on request EOF
and 19 on reader loss. All four Python driver controls passed under
both modes. Full checks and the actual signed reader-loss case remain
open. Sender authentication and public execution remain blocked.

## Static trial script exclusion

**2026-12-27 · Revision 1.45 · M4, M5 · J01–J03, S01–S04, V01–V04**

At `2df4d623` Linux passed 1,864 Rust checks, 592 CSS vectors,
374 documents, 30 reserved worker tests and all nine invalid stream
controls. The Linux worker also refused proper pipes at its separate
sandbox check. Signed stream tests remain open.

[ADR 293](decisions/293-static-script-guard.md) checks the current
embedded bindings alongside the list of programs. This catches
binding code inside a named role but depends on the current source
fragments. All 30 synthetic insertions passed the old inspection
and were refused by the revised one. The two role tests, six inspection
tests and six inventory tests passed in both Python modes. Full worker
and signed artifact checks remain open. The first trial stays static.

## Inline stream checks

**2026-12-27 · Revision 1.44 · M5 · J01–J03, S01–S03, V01–V04**

At `1c534e0f` Linux passed 1,864 Rust checks, 592 CSS vectors,
373 documents and 28 reserved worker cases including all four pipe
controls. Mac verification of the new launcher remains open.

[ADR 292](decisions/292-inline-streams.md) inspects each standard
stream before readiness. The metadata checks avoid changing flags
on shared descriptors. The Linux driver rejected a control that
accepted all mappings. The [two tests and nine refusal cases](verification/script.md#inline-stream-checks)
passed in an isolated debug and optimized harness with the new
check. The Python identity tests also passed. Full worker and signed
Mac results remain open. Public scripts remain disabled.

## Inline pipe inheritance

**2026-12-27 · Revision 1.43 · M5 · J01–J03, S01–S03, V01–V04**

At `97209900` Linux passed 1,864 Rust checks, 592 CSS vectors, 372
documents and 24 reserved worker cases. Signed view checks remain open.

The Linux control found an inheritable synthetic writer remained open
in a child launched by the earlier Rust command pattern. The
[explicit mappings](decisions/291-inline-pipes.md) cost platform code
but remove dependence on unrelated handles being marked for closure.
All four [launch controls](verification/script.md#inline-pipe-inheritance)
passed in an isolated Linux harness alongside three usage checks and
a real measured wait. The writer reached EOF before the four-byte echo.
Full verification and Darwin behavior remain open. This change is
confined to the offline test driver.

## Inline frame destination

**2026-12-27 · Revision 1.42 · M5 · J01–J03, S02–S03, V01–V04**

At `7c0d9059` Linux passed 1,859 Rust checks, 592 CSS vectors, 371
documents and 24 reserved worker cases. Signed reply cancellation
remains open.

[ADR 290](decisions/290-inline-destination.md) keeps one host allocation
per operation. This costs a reference check during transfer and avoids
relying on geometry that can recur after a resize. Four destination
controls failed when only the broker document was checked. All 23
[handoff cases](verification/script.md#inline-frame-destination) passed
on Linux debug and release, including a resize back to the original
dimensions. Targeted Clippy passed. Full and signed checks remain open.
There is no browser integration or public load.

## Stopping an inline reply

**2026-12-27 · Revision 1.41 · M5 · J01–J03, S02–S03, V01–V04**

The document events tree at `39169149` passed all 39 Mac stages
with 1,891 Rust results, none ignored. The source tree matched Linux
and the signed inventory matched all five roles, the lock and the
renderer. The sandbox container list was unchanged. At `ae80a100`
Linux passed 1,856 Rust checks, 592 CSS vectors, 370 documents and
24 reserved worker cases. The Mac run for that revision is underway.

[ADR 289](decisions/289-frame-stop.md) trades additional reads for
cancellation checks during frame receipt. Keeping the reader open
distinguishes a forced stop from a broken pipe. Three controls failed
with only an initial cancellation check. All 18 [handoff tests](verification/script.md#stopping-an-inline-reply)
passed on Linux debug and release, along with targeted Clippy. Full
suites and the signed partial reply case remain open. No public page
or permission is involved.

## Stopping an inline opening

**2026-12-27 · Revision 1.40 · M5 · J01–J03, S02–S03, V01–V04**

At `8af21015` Linux passed 1,851 Rust checks, 592 CSS vectors,
369 documents, 24 reserved worker cases and both modes of the
portable driver tests. The measured Linux refusal passed.

[ADR 288](decisions/288-inline-stop.md) bounds the writes between
cancellation checks. This costs more calls and keeps the independent
deadline for blocked writes. Three controls failed with an initial
check alone. All 15 [handoff tests](verification/script.md#stopping-an-inline-opening)
passed on Linux debug and release, including a split body write at
the 4 KiB boundary. Targeted Clippy, formatting and the single-engine
guard passed. Full checks and the signed partial-transfer stop remain
open. Public access stays disabled.

## Inline worker accounting

**2026-12-27 · Revision 1.39 · M5 · J01–J03, S02–S03, V01–V04**

At `8e23a72d` Linux passed 1,851 Rust checks, 592 CSS vectors, 368
documents, 21 reserved worker cases and six portable controls under
both Python modes. The new live identity check still needs a Mac run.

The Rust owner now requires [per-child usage](decisions/287-inline-usage.md).
It shares the broker wait code to keep the conversion from Linux KiB
and Darwin bytes consistent. This adds a source dependency inside the
test driver. Two [boundary tests](verification/script.md#inline-worker-accounting)
failed with a status-only control. All three passed in the Linux
test harness with the measured owner, along with one real child wait.
Formatting and single-engine checks passed. Full suites and signed
delivery remain open. Public execution stays off.

## Inline worker identity

**2026-12-27 · Revision 1.38 · M5 · J01–J03, S01–S04, V01–V04**

At `39169149` Linux passed 1,851 Rust checks, 592 CSS vectors, 367
documents, 21 reserved worker cases and 25 picked-file tests. Mac
verification of that tree is in progress.

[ADR 286](decisions/286-inline-identity.md) uses the existing offline
identity rule on the unreaped Mac child. Checking the path alone could
miss a different running image. A separate verifier costs a process per
exchange and relies on the private study directory. The three
[portable controls](verification/script.md#inline-worker-identity)
passed under normal and optimized Python after both delivery tests
failed against the earlier channel. Formatting and single-engine
checks passed. Full Linux and signed Mac results remain open. This
does not verify identity before entry or enable public execution.

## Document dispatch results

**2026-12-27 · Revision 1.37.1 · M5 · J01–J03, R03, R05, S03, V01–V04**

The three [delegation cases](verification/script.md#document-delegation)
failed on the earlier worker and passed with the sources at `45c47206`.
Linux release passed all 21 reserved VM cases and worker Clippy. The
frame matched the ABCDEF reference. The outer event stayed on its
original path after removal while the nested event remained detached.
A page-defined parent getter did not change dispatch. Full and signed
checks remain open. Public execution stays disabled.

## Document delegation

**2026-12-27 · Revision 1.37 · M5 · J01–J03, R03, R05, S03, V01–V04**

At `ea630b3a` all 1,851 Linux Rust results, 592 CSS vectors, 366
documents and 18 reserved worker tests passed. The earlier Mac
suite remains open.

[ADR 285](decisions/285-document-delegation.md) snapshots native parents
before the first callback. This uses one temporary chain and prevents
a page getter from substituting a different ancestor. The shared
dispatcher now lives separately from the element wrappers. The
ordinary DOM, keyboard and timer tests passed on Linux debug, as did
targeted Clippy. Paired reserved worker, full and signed checks remain
open. Public execution stays disabled.

## Ancestor lookup results

**2026-12-27 · Revision 1.36.1 · M5 · J01–J03, R03, R05, S03, V01–V04**

Both [ancestor cases](verification/script.md#element-matching-and-closest)
failed on the previous worker and passed with the sources at `be28e926`.
All 18 reserved Linux release checks and worker Clippy passed. The
original event path delivered the callback after a move and closest
found the new parent. The compiled DOM test also passed in release.
Full verification and signed Mac results remain open. Public
loading and script execution stay disabled.

## Element matching and closest

**2026-12-27 · Revision 1.36 · M5 · J01–J03, R03, R05, S03, V01–V04**

Live document roots at `55673d92` passed 1,851 Linux Rust checks, 592
CSS vectors, 365 documents and 16 reserved VM tests. None were ignored.
The earlier Mac checks remain open.

[ADR 284](decisions/284-element-ancestors.md) walks current native
parents in one call. A full selector list would miss detached trees
and spend time on unrelated nodes. The existing compiled DOM test
first exited with status 3 under the new cases, then passed in Linux
debug. Targeted Clippy passed. Reserved worker, release and full
checks remain open. No public execution was enabled.

## Document root results

**2026-12-27 · Revision 1.35.1 · M5 · J01–J03, R03, R05, S03, V01–V04**

All three [root controls](verification/script.md#live-document-roots)
failed before the change and passed on the worker sources at
`71cc23fe`. Linux release passed all 16 reserved VM cases and worker
Clippy. Implied elements shared identity with selector results, detached
and nested replacements did not qualify, and reattachment restored
the original wrapper. Inserted styles obeyed all four policy masks.
An inserted throwing script remained inert. Full verification and
signed Mac results remain open. No public page was loaded.

## Live document roots

**2026-12-27 · Revision 1.35 · M5 · J01–J03, R03, R05, S03, V01–V04**

Document readiness at `f30fbce4` passed 1,851 Linux Rust checks, all
592 CSS vectors, 364 documents and 13 reserved worker tests. None
were ignored. Mac verification of the earlier changes remains open.

[ADR 283](decisions/283-document-roots.md) looks up the current direct
children on each read. A cached body would survive removal and a
descendant selector could pick a nested lookalike. Keep wrapper identity
while accepting the cost of scanning direct children. Ordinary script
worker Clippy passed. Reserved VM, full and signed checks remain open.
No public script execution or loading was enabled.

## Readiness event results

**2026-12-27 · Revision 1.34.2 · M5 · J01–J03, R03, S03, V01–V04**

All three [readiness checks](verification/script.md#inline-document-readiness)
failed on the earlier worker and passed at `43115692` in the same
Linux release study. All 13 reserved worker tests and Clippy passed.
The complete frame matched ABCDEFGH after both state changes, promise
jobs, DOMContentLoaded and the immediate timer. A failure in a listener
left no frame. Full suites and signed Mac checks remain open.
No public code ran.

## Readiness context ownership

**2026-12-27 · Revision 1.34.1 · M5 · J01–J03, R03, S03, V01**

The three new readiness tests failed on the previous worker as expected.
The first implementation at `9e24a590` then failed to compile in the
reserved build. DOM installation consumed the context handle before the
driver could restore the private API. Pass a clone of the handle into
installation as the picked-file worker does. Both operations stay
inside the original VM. The paired comparison and full checks remain
open. No public execution is enabled.

## Inline document readiness

**2026-12-27 · Revision 1.34 · M5 · J01–J03, R03, R08–R09, S01–S04, V01–V04**

At `c3efd3ef` the same tree passed 1,851 Linux and 1,877 Mac Rust
checks, none ignored. All 39 Mac stages passed. The signed inline
worker matched four style masks, cancellation, six refusals and
a fresh paint. Both integrated response cases passed. Six offline
package inspections returned full signing digests. No new container
appeared. This covers the study only. Startup timers at `11fc4c49`
passed 1,851 Linux checks, 592 CSS cases, 363 documents and ten
reserved worker tests. Mac verification remains open.

[ADR 282](decisions/282-document-ready.md) reuses the existing listener
records for document initialization. A separate dispatch after the
paint would lose visible changes. The portable channel checks and
source guard passed. The signed driver's two main inputs still fit
one pipe write at 362 and 204 bytes. Paired VM, full suite and signed
results remain open. Public loading and execution remain disabled.

## Startup timer results

**2026-12-27 · Revision 1.33.1 · M5 · J01–J03, S03, V01–V04**

The three new [startup cases](verification/script.md#inline-startup-timers)
failed with the earlier worker and passed with the change at `a6d6afd7`.
Both runs used the same tests and reserved VM sources. At 999 and
1,000 firings the entire frame was red. Firing 1,001 was refused with
no frame. The task sequence matched the static ABCDEFG frame and the
later callback stayed pending. All ten reserved Linux release tests
and worker Clippy passed. Full verification and signed Mac results are
still open. Public execution remains disabled.

## Inline startup timers

**2026-12-27 · Revision 1.33 · M5 · J01–J03, R03, R08–R09, S01–S04, V01–V04**

The evidence lifetime changes at `df4ac28d` passed 1,851 Linux Rust
checks, none ignored, all 592 CSS vectors, 362 documents and the
seven reserved worker tests. The earlier Mac suite remains open.

[ADR 281](decisions/281-inline-startup-timers.md) runs only callbacks
due at virtual time zero after the script snapshot. Discarding all
timers lost initial edits. Advancing time would fire future callbacks
before their intended deadline. Keep the original turn and operation
limits. The portable channel checks passed in both Python modes.
The paired VM comparison, signed checks and full suites remain open.
The trial remains static. No public execution was enabled.

## Trial evidence lifetime

**2026-12-27 · Revision 1.32 · M4 · F03, S03–S04, V01–V04**

The network build inventory at `27bd0fa4` passed 1,851 Linux Rust
checks, none ignored, 592 CSS vectors, 361 documents and seven reserved
worker tests. Signed Mac verification remains open.

[ADR 280](decisions/280-trial-lifetime.md) repeats the existing
signature and lifetime checks on the same bounded private bytes.
Digest equality alone would let the material age out during manual
confirmation. The spec now names the sister issuers already approved
in [ADR 258](decisions/258-first-load-answers.md). M02 remains excluded.

Nine readiness, six inventory and 74 maintenance tests passed under
both normal and optimized Python on Linux. Shell syntax and source
guards passed. The bundle is still empty. The source comment requires
final approval before filling it, while the runbook requests that
approval on the finished build. Resolve this order before any packaging.
The stop before step 9 remains. No publisher fetch or launch ran.

## Signed network build inventory

**2026-12-27 · Revision 1.31 · M4 · A03, S01–S04, V01–V04**

The approval digest change at `c3efd3ef` passed full Linux verification
with 1,851 Rust results, none ignored, 592 CSS vectors, 360 documents
and seven reserved VM checks. On an earlier offline Mac app the full
64-character CodeDirectory SHA-256 had the expected 40-character
prefix. The updated signed suite remains open.

[ADR 279](decisions/279-trial-inventory.md) checks the signed Network
child separately from the controlled test broker. Retain the original
inventory for the earlier recipe. The new report checks the embedded
module, direct libraries and all five signed program digests. The
gate checklist now reflects the recorded first batch review. The stop
before packaging remains in place.

A refusal test caught a missing import when the collector ran outside
the repository. Resolve the readiness module from the checked source
and require the same checkout for all inputs. Seventeen portable
inventory, inspection and readiness tests passed under normal and
optimized Python. Actual signed inventories and full verification
remain open. No publisher data was fetched and no trial was launched.

## Trial signing identity

**2026-12-27 · Revision 1.30 · M4 · A03, S01–S04, V01–V04**

The integrated script study at `5a119a8b` passed 1,851 Linux Rust
checks, none ignored, 592 CSS vectors, 359 documents and the seven
separate reserved VM tests. Signed Mac delivery remains open.

The approval request asked for a full SHA-256 but the original
inspection printed a 40-character signing identifier. [ADR 278](decisions/278-trial-identity.md)
checks the full CodeDirectory value against that identifier. It also
repeats the build and evidence checks after manual confirmation to
detect changes while waiting. The terminal confirmation and all
activation gates remain in force.

The four inspection tests and four readiness tests passed on Linux
under normal and optimized Python. Shell syntax, trial guard and
single-engine checks passed. Real signing output on the offline Mac
builds and full verification remain open. No trial build or load ran.

## Inline pipeline results

**2026-12-27 · Revision 1.29.1 · M5 · F02, J01–J03, S01–S04, V01–V04**

All seven [reserved worker checks](verification/script.md#inline-script-pipeline)
passed in Linux release with the exact source and recipe at `7ca1e586`.
The staged test tree differed only in documentation. A denied script
policy produced no offer. Four supplied responses passed through the
broker, serialized opening, checked HTML, VM and frame receiver in
memory and matched every pixel. The actual executable refused before
receiving input on Linux. The three portable channel tests passed in
both Python modes. Full verification and signed Mac process delivery
remain open. No public load or execution was enabled.

## Inline script pipeline

**2026-12-27 · Revision 1.29 · M5 · F02, J01–J03, S01–S04, R08–R09, V01–V04**

The standalone study at `bb91c61e` passed full Linux verification with
1,851 Rust results, none ignored, 592 CSS vectors and 358 documents.
The separate recipe passed the three portable channel checks in both
Python modes and all five reserved VM cases. The Linux worker refused
before readiness. Signed Mac results remain open.

[ADR 277](decisions/277-inline-pipeline.md) adds a second driver so
the response determines the policy instead of a fixture supplying the
mask directly. Keep the independent driver for protocol comparison.
The ten handoff tests passed in Linux debug. A review caught duplicate
test module declarations before the reserved build finished. The
corrected build, full suites and signed process tests remain open.
No real document or account was used. Public execution stays disabled.

## Signed inline worker study

**2026-12-27 · Revision 1.28 · M5 · J01–J03, S01–S04, R08–R09, V01–V04**

The one-shot worker at `93798966` passed full Linux verification with
1,851 Rust results, none ignored, all 592 CSS vectors and 357 documents.
The Mac suite for recovery diagnostics remains open.

[ADR 276](decisions/276-signed-inline-study.md) signs the reserved
executable directly in an isolated study instead of granting a test
host access to a picked file. Using the existing script test identity
keeps the sandbox container count fixed. It cannot establish storage
isolation for a production launch.

All three channel checks passed on Linux with and without Python
optimization. The recipe passed shell syntax validation. The signed
Mac run, the full suites for this revision and production process
binding remain open. No change to public loading or execution.

## Reserved worker checks

**2026-12-27 · Revision 1.27.1 · M5 · J01–J03, S01–S04, V01–V04**

The [reserved VM recipe](verification/script.md#one-shot-script-worker)
passed on Linux with the exact worker and build inputs at `abfa6926`.
The staged test tree differed only in documentation. Clippy, release
build and all five compiled cases passed. Inline tasks and their
microtasks produced the expected pixels at scales 1, 2 and 3. DOM
edits respected all four style masks. Errors and exhausted budgets
produced no frame. The executable exited with status 20 and empty
output streams before readiness on Linux.

This distinguishes portable script behavior from a verified worker
launch. Mac confinement, authenticated transport and full suites
remain open. No real page loaded.

## One-shot script worker

**2026-12-27 · Revision 1.27 · M5 · J01–J03, R03, R08–R09, S01–S04, V01–V04**

Recovery diagnostics at `9dd3fc28` passed 1,848 Linux Rust checks,
all 592 CSS vectors and 356 documents. The Mac disk guard stopped
the first attempt during workspace tests. A fresh run omits debug
symbols only in Cargo's test profile, with all assertions and app
builds unchanged. Its result remains open.

[ADR 275](decisions/275-inline-worker.md) separates a single first
paint from the picked-file and compiled fixture workers. A fixed
response avoids introducing input, timer dispatch or navigation
commands. The tradeoff is a single noninteractive frame. An invalid
header or stale generation, failed exit, short body or surplus byte
prevents release.

All ten handoff checks passed in both Linux profiles. Targeted Clippy,
the single-engine and dependency guards, and the six-role inventory
passed. The separate reserved VM build, full suites and signed Mac
launch verification remain open. No real document has been delivered
to this worker. Public scripting and loading remain off.

## Recovery check diagnostics

**2026-12-27 · Revision 1.26.1 · B5, B13, N01–N02, S02, V01**

The script handoff at `09c086bf` passed Linux verification with
1,848 Rust results, none ignored, 592 CSS vectors and 356 documents.
The earlier Mac run at `029b5f27` stopped at the combined recovery
assertion in the signed host. All 17 previous stages passed.

Split the [existing conditions](../tests/macos/RecoveryChecks.swift)
across distinct source lines instead of logging values that can
contain private page data. No timing, fixture input, reader behavior
or expected value changed. Signed diagnosis and both full suites
remain open. Public loading and execution stay disabled.

## Inline script handoff

**2026-12-27 · Revision 1.26 · M5 · J01–J03, F02, S01–S04, V01–V04**

Absolute positioning, relative cards and logical sizing at `4573e65b`
passed 1,812 Linux and 1,831 Mac Rust tests on the same tree with
none ignored. The Mac disk guard interrupted verification. After
checking the retained executable hashes, the composition step and
remaining checks passed. All 38 stages completed without a new
container. Document checks at `029b5f27` passed all 1,841 Linux Rust
results, the 592 CSS vectors and 355 documents. Mac verification of
that revision remains open.

[ADR 274](decisions/274-script-handoff.md) moves the final response
directly into a single-use offer. Passing a body and policy separately
could mix responses. Two regressions caught an opening with a changed
length and a rejected redirect that left work queued. Bind the expected
length independently and cancel the unexpected hop. All 14 document
and exchange tests and targeted Clippy passed in both Linux profiles.
Full checks remain open. Tests use synthetic bytes only. Real endpoint
ownership, worker confinement and replies remain unverified on this
path. Public loading and execution stay disabled.

## Document check paint observations

**2026-12-27 · Revision 1.25.1 · M4, M5 · R01–R03, R08–R09, S03, V01**

At `973928ca` the workspace and script suites passed on Linux. The
isolated service checks stopped at both original paint pauses.
[ADR 071](decisions/071-paint-checkpoint.md) records the new sample
points. Painted pixels grew from 22,400 to 55,040 for v2 and 22,080
to 54,720 for v4. All seven release unit checks passed. A disposable
build delaying both pauses by 12,000 units failed exactly the two
paint controls. Full verification remains open. The static module
still receives no script commands.

## Inline script document checks

**2026-12-27 · Revision 1.25 · M5 · J01–J03, R01–R03, S01–S04, V01–V04**

The broker header checks at `49fb09b9` passed full Linux verification
with 1,834 Rust results, none ignored, all 592 CSS vectors and 354
documents. Mac verification of the preceding layout work remains open.

[ADR 273](decisions/273-script-document.md) checks original tags
before comparing the normalized sources with the final tree. A DOM
walk alone could not distinguish an incomplete last tag from a clean
end. The new regression first admitted a truncated start tag after an
otherwise valid script. Requiring an empty input at EOF now refuses it.

Seven document tests and 50 HTML unit tests passed in Linux debug.
The checks included a synthetic broker response, canceled replacement,
all style masks and source budgets. Targeted Clippy, the single-engine
guard and the six-role audit inventory passed. Full verification is open.
No VM received these inputs. Verified process binding and sandbox checks
remain necessary before execution. The first trial stays static.

## Legacy header check

**2026-12-27 · Revision 1.24.1 · M4, M5 · F02, J01, S01, V01**

All 1,834 Linux Rust results passed at `cbea0acf`. The separate
[single-engine check](../tests/single-engine.sh) flagged the spelling
of a legacy CSP header in the synthetic input. HTTP field names are
case insensitive. Use lowercase for that field and mixed case for
the other legacy policy. Both still require refusal. The unchanged
source guard and all five [header tests](../crates/resources/tests/inline_script_policy.rs)
passed in the targeted run, with both Rust profiles exercised.
Full Linux and Mac verification remain open. No public load or script
execution was enabled.

## Inline script policy

**2026-12-26 · Revision 1.24 · M4, M5 · F01–F04, J01–J03, S01–S04, V01–V04**

Responsive limits at `4cd837bc` passed 1,829 Linux Rust checks, none
ignored, all 592 CSS vectors and 353 documents. Mac verification of
the earlier integration remains open.

The owner approved public JavaScript. [ADR 272](decisions/272-inline-script-policy.md)
records the separate gates for its execution. The broker classifies
classic inline candidates on final public HTML responses. Reusing the
style mask would incorrectly allow scripts on pages blocking only
scripts. The conservative source list excludes some valid sites.
Neither the static wire nor the worker receives a new command.

A synthetic subresource case first requested a sheet under a policy
allowing only inline styles. The broker correctly refused. The case now
permits same-origin sheets, and a separate test preserves explicit
denials for both resource types. All 109 resource tests and Clippy
passed in debug and release on Linux. The audit scope matched six
trees and 27 archives. Full verification, document admission, worker
confinement on the intended path and activation review remain open.
Public access and execution stay disabled. The first trial stays static.

## Responsive size paint checks

**2026-12-26 · Revision 1.22.1 · M4, M6 · R08–R09, S03, V01**

At `1899e878`, 602 engine unit tests, 89 layout checks, 18 isolated
tests and targeted Clippy passed on Linux. Both original pauses failed.
The [nearby measurements](decisions/071-paint-checkpoint.md) left little
unpainted space. Sampling earlier yielded 19,200 then 51,840 painted
pixels for v2 and 25,280 then 57,920 for v4. All seven release unit
checks passed. A disposable copy delayed by 12,000 units failed only
the two paint controls. Full verification remains open. Public loading
stays disabled.

## Responsive limit paint checks

**2026-12-26 · Revision 1.23.1 · M4, M6 · R08–R09, S03, V01**

At `4ba93b98`, 604 engine unit checks, 90 layout cases, 22 isolated
tests and targeted Clippy passed on Linux. Both old paint points
missed the fill. The [new measurements](decisions/071-paint-checkpoint.md)
showed 21,760 then 54,400 painted pixels for v2 and 21,440 then
54,080 for v4. All seven release unit tests passed. A disposable
build delayed by 12,000 units failed exactly the two paint controls.
Full verification remains open. Public access is disabled.

## Responsive box limits

**2026-12-26 · Revision 1.23 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Responsive size comparisons at `e53e6d24` passed full Linux verification
with 1,825 Rust results, none ignored, all 592 CSS vectors and 352
documents. The Mac suite for the earlier integration remains open.

[ADR 271](decisions/271-responsive-limits.md) shares the numeric grammar
but preserves each limit's keyword and priority. Replacing a maximum
with a fixed declaration would lose automatic image sizing. The first
centered-column comparison failed before implementation. All seven
native box limit tests then passed, including eight new scene pairs.
The former rejection of two valid min arguments now checks the resulting
limit directly. A missing argument still leaves the earlier rule intact.

Linux Chrome agreed on all four rectangle values to within 1/64 CSS px
for 1,440 original fixtures. Four layouts crossed three box models,
five width limits, four height limits, three declared sizes and two
parent sizes. The tolerance allows fractional layout units. Guest
and full checks remain open. Public access stays disabled.

## Responsive size comparisons

**2026-12-26 · Revision 1.22 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Calculated dimensions at `1df999cb` passed full Linux verification with
1,819 Rust results, none ignored, all 592 CSS vectors and 351 documents.
The Mac suite for the preceding integration remains open.

[ADR 270](decisions/270-size-comparisons.md) reduces fixed terms once
to avoid revisiting an expression tree at each resize. The earlier
engine kept a 35 px fallback where a responsive gutter required 48 px.
Both the resize and shared term checks failed before implementation.
All five native cases then passed. On x86-64 Linux an owned length
now uses 32 bytes, up from 24, and a computed style remains 232 bytes.

Linux Chrome agreed on x, y, width and height within 1/64 CSS px for
1,440 synthetic links across four formatting contexts, three box models,
five width expressions, four height expressions, three separate limit
choices and two parent sizes. The tolerance allows fractional layout
units. Guest and full checks remain open. Public loading remains off.

## Calculated dimension paint checks

**2026-12-26 · Revision 1.21.1 · M4, M6 · R08–R09, S03, V01**

At `8c7fadda`, 602 engine unit tests, 84 focused layout tests,
17 isolated tests and targeted Clippy passed on Linux. Neither old
pause caught a partial fill within its diagnostic range. The separate
[ADR 071 measurements](decisions/071-paint-checkpoint.md) showed v2
growing from 24,640 to 57,280 painted pixels and v4 from 25,280 to
57,920. All seven release unit checks passed. Adding 12,000 units to
both first pauses in a disposable copy failed only the two paint checks.
Full verification remains open and public loading stays off.

## Calculated dimensions

**2026-12-26 · Revision 1.21 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

The image sizing, item order and relative block integration at
`118132a1` passed 1,788 Linux and 1,807 Mac Rust checks, none ignored.
The last 13 Mac checks ran on the same clean tree after the disk guard
stopped the suite. All 38 stages passed. The container list was unchanged.
Logical sizes and insets at `4573e65b` passed 1,812 Linux Rust checks,
all 592 CSS vectors and 350 documents. Its Mac suite remains open.

[ADR 269](decisions/269-calculated-dimensions.md) preserves percentages
through reflow, including a zero coefficient in an indefinite height.
All four new native layout cases failed before the change and passed
with the first implementation. Storing sums inline exceeded the 592-byte
temporary style limit. Sharing them with a separate flag still used 24
bytes per axis. A distinct variant for each kind of sum kept that choice
at 16 bytes and passed the original budget test on x86-64 Linux.

The compact implementation agreed with Linux Chrome on all four bounds
of 1,440 original links. Four layout contexts crossed three box models,
five width expressions, four height expressions, three limit choices and
two parent sizes. The 1/64 CSS px tolerance accounts for fractional
layout units. Guest and full checks remain open. Public loading stays off.

## Logical sizing paint checks

**2026-12-26 · Revision 1.20.1 · M4, M6 · R08–R09, S03, V01**

At `dc9e187c`, 600 engine unit tests, 41 layout checks, 14 isolated
tests and targeted Clippy passed on Linux. Both prior paint pauses
missed the fill. The independent measurements in
[ADR 071](decisions/071-paint-checkpoint.md) yielded 22,400 then
55,040 painted pixels for v2 and 22,080 then 54,720 for v4.
All seven release unit checks passed. Delaying both first pauses by
12,000 units in a disposable build failed exactly those two controls.
Full Linux and Mac checks remain open. Public loading stays off.

## Logical sizes and insets

**2026-12-26 · Revision 1.20 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Relative items at `13adabd1` passed Linux verification with 1,805 Rust
results, none ignored, 592 CSS cases and 349 documents. Mac verification
of the preceding integration remains open.

[ADR 268](decisions/268-logical-sizing.md) shares physical declaration
slots to preserve order when both spellings address one edge. This
avoids a second cascade pass but assumes horizontal left-to-right flow.
The previously unsupported ten-pixel maximum inline size now has its
own positive test. Unknown names and malformed limits remain inert.

Three native tests first failed, including a link with zero area when
the expected size was 80 × 30. The new sizing cases and the logical
edge, variable and relative block suites then passed. A separate Linux
Chrome comparison found no differences over 1/64 CSS px in x, y, width
or height for 1,440 synthetic links. Six horizontal and five vertical
inset rules crossed three box models and four size choices on each
axis. The tolerance accounts for fractional layout units. Isolated and
full checks remain open. Public loading stays off.

## Relative item paint checks

**2026-12-26 · Revision 1.19.1 · M4, M6 · R08–R09, S03, V01**

At `239c1085`, 598 engine unit tests, 89 layout checks, 17 isolated
tests and targeted Clippy passed on Linux. Both earlier pause points
missed the fill and the nearby search found no growing pair.
[ADR 071](decisions/071-paint-checkpoint.md) records the independent
measurements. V2 grew from 24,640 to 57,280 painted pixels and v4 from
24,320 to 56,960. All seven release unit checks passed. A disposable
copy with the first pauses 12,000 units later failed exactly those two
checks. Full Linux and Mac suites remain open. Public loading stays off.

## Relative items

**2026-12-26 · Revision 1.19 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Absolute insets at `f38f6d23` passed full Linux verification with 1,798
Rust results, none ignored, all 592 CSS cases and 348 documents. Mac
verification of the earlier integration remains open.

[ADR 267](decisions/267-relative-items.md) binds a badge after the
item's final stretch. Capturing the card before alignment would leave
its bottom uncertain. The affected rows now retain individual scenes
through placement. All six new native cases reproduced errors before
the change. A badge on a 70 × 50 card landed at (215, 0) instead of
(45, 37). All six passed after the change.

Linux Chrome agreed on badge x, y, width and height within 1/64 CSS px
in 1,260 original examples at 240 px. This tolerance allows fractional
layout units. Seven flex and grid layouts crossed five offset choices,
three box models, three alignments, two margins and two order values.
Guest and full checks remain open. Public access remains disabled.

## Absolute inset paint checks

**2026-12-26 · Revision 1.18.1 · M4, M6 · R08–R09, S03, V01**

At `10651aeb`, 598 engine unit tests, 59 focused layout checks, 16
isolated tests and targeted Clippy passed on Linux. Both old paint
pauses failed. [ADR 071](decisions/071-paint-checkpoint.md) moves the
first pause of each protocol inside its measured fill. V2 grew from
22,720 to 55,360 pixels and v4 from 23,360 to 56,000. All seven
release unit checks passed. The disposable copy with both pauses
12,000 units later failed exactly those two controls. Full verification
remains open and public loading stays disabled.

## Absolute insets

**2026-12-26 · Revision 1.18 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

The corrected integration at `118132a1` passed Linux verification with
1,788 Rust results, none ignored, all 592 pinned CSS cases and 347
documents. The Mac run remains open.

[ADR 266](decisions/266-absolute-insets.md) retains each relative owner's
padding box until independent placement. A right-aligned badge that
belonged at (107, 27) appeared at the static point (23, 33). Separate
regressions caught a raised card covering its own badge and automatic
margins failing to center a fixed-size overlay.

All nine native cases passed. Linux Chrome agreed on all four edges
within 1/64 CSS px for 1,440 original examples. The test crossed
horizontal and vertical inset rules, three padding and sizing choices,
four margin patterns and definite, percentage and stretched dimensions
inside a 120 × 80 padding box. The tolerance allows for fractional
layout units. Guest and full checks remain open. Public loading stays off.

## Layout integration

**2026-12-26 · Revision 1.17.2 · M4, M6 · R05–R09, B04–B05, S03, V01–V04**

Image fitting passed on `7e76afcd` with 1,761 Rust results on Linux
and 1,780 on the Mac, including 14 in the extra paint runs. No tests
were ignored. The first 27 Mac tasks completed before the disk guard
stopped the offline trial-app check. After clearing this build's
intermediate products, that check ran from the beginning and all 11
remaining tasks passed on the same tree. Container names were unchanged.

The [browser guide](../README.md) changed independently at `6d1328d1`.
The relative block branch passed all 1,788 Linux Rust checks at
`d52f3670` with none ignored. The first combined Mac run was stopped
when the guide commit was replaced. Preserve the corrected guide
as written and check it with the accumulated image sizing,
item order and relative placement work. A previous result on either
parent is insufficient for the combined revision. Both full suites
are pending on this tree. Public loading, scripts on public pages
and distribution stay disabled.

## Relative block paint checks

**2026-12-26 · Revision 1.17.1 · M4, M6 · R08–R09, S03, V01**

Linux passed 598 engine unit tests, 50 focused layout tests, 15
isolated tests and targeted Clippy at `91cbd6a`. Both prior paint
observations failed outside the usual diagnostic range. A separate
offline host measured [new points](decisions/071-paint-checkpoint.md)
on the same renderer. V2 advanced from 18,880 to 51,520 pixels and
v4 from 25,280 to 57,920. The release unit suite passed all seven
checks. Starting 12,000 units later in a disposable copy failed exactly
the two paint cases. Full verification remains open.

## Relative blocks

**2026-12-26 · Revision 1.17 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Full Linux verification passed on `8485d97c` with 1,781 Rust results,
none ignored, 592 pinned CSS cases and 346 documents. Mac checks remain
open for this revision.

[ADR 265](decisions/265-relative-blocks.md) moves a block's paint and
fragment targets after layout. The original CSS rejection case used
`relative` as an unsupported value. It now requires a valid inline
scheme that stays in flow and rejects the two-keyword form instead.
The existing sticky percentage fallback is unchanged.

All six focused native tests passed. A local Chrome comparison matched
the exact start and line center of a shifted link and the following
sibling on 360 pages. A 200 px parent used three definite heights,
alternating shorthand and longhand declarations with signed pixels,
percentages, font units, auto and zero. The vertical offsets of the
following sibling stayed unchanged.

Guest and full verification remain open. Public loading stays off.

## Item order paint observations

**2026-12-26 · Revision 1.16.1 · M4, M6 · R08–R09, S03, V01**

At `f198ff2` the 598 engine unit tests, 62 targeted layout tests,
19 isolated tests and targeted Clippy passed on Linux. Both fixed
paint observations missed the diagnostic window. A disposable host
located the new [interior samples](decisions/071-paint-checkpoint.md)
on the unchanged guest. V2 advanced from 21,120 to 53,760 body pixels
and v4 from 20,800 to 53,440. The seven release unit checks passed.
The negative copy shifted 12,000 units later failed exactly the two
paint tests. Both full suites and the Mac projection checks remain open.

## Item order

**2026-12-26 · Revision 1.16 · M6 · R05–R06, R08–R09, B04–B05, X1, S03, V01–V04**

Linux passed at `796700f3` with 1,772 Rust results, none ignored, all
592 pinned CSS cases and 345 documents. Mac verification is pending.

[ADR 264](decisions/264-item-order.md) arranges flex and grid items
before wrapping and placement. Reordering the DOM would have changed
selectors and keyboard traversal. A permutation of the completed text
runs keeps their logical reading order while layers paint in visual
order. The bundled reader also needs that separation for selection
and accessible text. It keeps the original indices for pointer hits.

Seven focused engine tests passed, including 600 items with ties.
Chrome on Linux agreed on all 3,240 label positions across 540 local
examples. Each of nine layouts used 60 sets of six signed order values
from −4 through 4. The check compared each label in document order at
its exact horizontal start and vertical line center with a 20 px line
height. No measurements came from external pages.

The guest, Mac text projection and full checks remain open.
Public loading stays off.

## Ratio paint observations

**2026-12-26 · Revision 1.15.1 · M4, M6 · R08–R09, S03, V01**

At `b26ec782` all 598 engine unit tests, 86 targeted layout tests,
11 isolated tests and targeted Clippy passed on Linux. The two
fixed paint observations failed outside the ordinary diagnostic range.

An offline copy of the host measured both [paint intervals](decisions/071-paint-checkpoint.md)
on that guest. The new fixed positions saw 19,520 then 52,160 pixels
for v2 and 19,200 then 51,840 for v4. All seven release unit tests
passed. Moving both pauses 12,000 units later in a disposable negative
control failed exactly those two tests. Neither the search nor the
negative positions enter the signed worker. Full checks remain open.

## Preferred aspect ratios

**2026-12-26 · Revision 1.15 · M6 · R05–R09, X1, S03, V01–V04**

Full Linux verification passed on `7e76afcd` with 1,761 Rust test
results, none ignored, all 592 pinned CSS cases and 344 documents.
The independent Mac run is still open.

[ADR 263](decisions/263-aspect-ratio.md) reserves an image box from one
declared side and uses the same transfer for block cards. A cropped
picture keeps its natural ratio for sampling. Applying border-box sizing
to the fallback made a 160 px image with 20 px of edges 320 px tall.
Chrome measured 300 px, which agrees with transferring the content size.

All ten native ratio tests passed. A local Chrome comparison matched
800 width and height pairs on Linux within one layout unit (1/64 CSS px).
The inputs crossed ten size and limit rules, four edge combinations, five
ratios and four contents at 320 px. The four contents were a decoded
120 × 60 PNG, an unfilled image, an empty card and a 125 px child.

Guest and full verification remain open. Public loading stays off.

## Compact image paint checks

**2026-12-26 · Revision 1.14.2 · M4, M6 · R08–R09, S03, V01**

At `c16dd5d` the rebuilt Linux guest passed the ten isolated image
and box tests. The 598 engine unit tests, 72 targeted layout tests and
Clippy passed. Twelve local image comparisons with nearest-neighbor
sampling still matched Chrome on every pixel. Both old paint observations
missed the required interval. [ADR 071](decisions/071-paint-checkpoint.md)
moves the first pause in each protocol 4,000 units earlier. Each new
sample has more than 20,000 pixels of margin at either end.

All seven release isolator checks passed on Linux. The signed workers
retain one attempt and the same deadline. Full verification remains open.

## Compact image destinations

**2026-12-26 · Revision 1.14.1 · M4, M6 · R05–R09, S03, V01–V04**

The full Linux run at `7912c12d` stopped at the existing 112-byte
display-item check. The first fitted image widened every item to 136
bytes. [ADR 262](decisions/262-image-fitting.md#storage) keeps just the
local destination in single precision and protects the image lookup
against narrowing. This avoids a separate table of destinations and
keeps the full-precision clip, layout and link boxes.

All nine fitting cases and five rounded-border tests passed on Linux.
The display item is back to 112 bytes and its paint payload is 24 bytes.
The original assertion stays unchanged. Rebuilt guest checks and both
full suites remain open. Public loading stays off.

## Image fitting

**2026-12-26 · Revision 1.14 · M4, M6 · R05–R09, X1, S03, V01–V04**

[ADR 262](decisions/262-image-fitting.md) places a bitmap within its
box independently of layout. The first test stretched a 2:1 picture
to a square instead of showing the background above and below it.
Retaining a separate quirks flag beside the source dimensions increased
an inline span from 88 to 96 bytes. Two enum tags restore the old limit.

All eight native fitting tests passed. On Linux, 12 original examples
of the pinned PNG matched all 302,400 pixels of Chrome with its
nearest-neighbor sampler selected. With Chrome's default smoothing
the four transition rows differed in each image. The GIF checks
horizontal cropping separately since the PNG has solid horizontal bands.
These comparisons do not establish smooth resampling.

On Linux 598 engine unit tests, 58 related layout tests and ten isolated
tests passed. The first paint run missed both checkpoints. Following
[ADR 071](decisions/071-paint-checkpoint.md), the new first pauses gave
25,920 then 58,560 pixels for v2 and 25,600 then 58,240 for v4. All seven
release isolator unit tests passed. Formatting, targeted Clippy and 344
document checks passed. Full checks on both hosts remain open. Public
loading stays off.

## Automatic span verification

**2026-12-26 · Revision 1.13.1 · M4, M6 · S03, V01–V04**

Both full suites passed on `9afd1da0`, tree
`f10cd20371f725a76e8644899d2e468c89120039`. Linux reported 1,751 Rust
test results, 592 of 592 pinned CSS cases and 343 validated documents.
The Mac passed all 38 tasks with 1,770 Rust test results, including
14 from the two extra paint runs. Neither host ignored any test.

The Mac's debug and release runs matched the Linux paint counts below.
The signed host passed all three launches again. Private exclusion,
recovery and the original offline trial checks passed. The cause of the
two earlier preparation failures at `fe8a75b` remains unknown. No new
sandbox containers appeared. Removing disposable build caches between
test groups kept the run within the available disk space without
changing the checks.

This records the verified revision separately so its exact source tree
remains identifiable. No page was loaded from the network. The live
trial and distribution gates remain closed.

## Automatic spanning cells

**2026-12-26 · Revision 1.13 · M4, M6 · R05–R06, R08–R09, X1, S03, V01–V04**

[ADR 261](decisions/261-automatic-spans.md) drops unused, unsized
columns and preserves declared lengths under wrapping headings. In a
400 px table a 60 px column had grown to 316.125 px. Treating every
percentage as flexible while measuring headings fixed four cases but
broke seven others. Give unsized columns the space first.

On Linux, 62 of 2,500 generated automatic tables differed from Chrome
at `690a143e`, including the 16 already reported. All 2,500 now agree.
Another 2,000 samples with different seeds also agreed. In total, 15,905
cell starts across 4,253 distinct tables and repeats were compared. Each
first word had to start within 0.1 CSS px of Chrome at a 600 px viewport.
The allowance covers fractional layout rounding. Sampled tables had one
to four columns and up to three rows, with mixed widths, spacing, padding,
groups and spans. All 1,200 fixed samples still agreed. These are
exploratory measurements outside the committed compatibility counts.

All 64 focused native tests, ten isolated tests and targeted Clippy passed
on Linux. The first paint run missed both fills. Following
[ADR 071](decisions/071-paint-checkpoint.md), the new fixed observations
gave 19,520 then 52,160 pixels in v2 and 19,200 then 51,840 in v4.
All seven release isolator tests passed with unchanged criteria.
See [full verification](#automatic-span-verification). Public loading stays off.

## Forms and tables verification

**2026-12-26 · Revision 1.12.5 · M4, M6 · S03, V01–V04**

Both full suites passed on `690a143e`, tree
`19ae5c1f6be10a43999fede37fd635f8cef253c2`. Linux counted 1,742 Rust
test results, including the isolated renderer and timing checks. All 592
pinned CSS cases passed and 342 documents validated. The Mac counted
1,747 Rust results in the usual 36 checks, plus 14 results in separate
debug and release paint runs. Neither host ignored any tests.

The signed host completed all three launches, four one-shot children,
restart, cancellation and recovery. The two earlier preparation failures
on `fe8a75b` have no established cause. The new diagnostics only change
failure reporting. No new sandbox container appeared. The disk guard
interrupted the debug launch check after 29 completed tasks. After
removing this run's build caches, the interrupted task restarted from
the beginning and all nine remaining tasks passed on the same source.

The signed offline trial path passed with compiled replies only.
The live bundle stays empty. Public loading and distribution remain off.

## Signed host diagnostics

**2026-12-26 · Revision 1.12.4 · M2, M4 · P01–P04, S01, V01**

Linux passed at `fe8a75b` with 1,742 tests, none ignored, and 342 documents.
On the Mac the signed host twice exited 1 during preparation in the full
suite. Standalone checks, a fresh signed build and a run immediately after
the native tests passed. Neither failure identified the assertion. This
remains unresolved and the standalone results do not qualify the build.

The [signed test host](verification/shell.md#signed-native-host) now emits
the compiler's file name and line for a failed assertion. Logging the
reason could expose a runtime value, even after a known prefix. Accept
only a known file and valid line after the private-marker check. The
ordinary app and all required statuses and receipts are unchanged.

The new diagnostic controls failed on the old driver and passed in normal
and optimized Python on Linux after the change. Full verification on both
hosts remains pending. Public loading stays off.

## Composition listener timing

**2026-12-26 · Revision 1.12.3 · M4 · A03, S01–S02, V01**

The Mac run at `4b702af` passed both paint checks in debug and release
with the same counts as Linux. It stopped at the portable composition
test. A successful loopback connection was not immediately readable.
In a separate 100-connection check the immediate observation missed
three on the Mac and none on Linux. All three became readable within
20 microseconds.

The [composition check](decisions/129-composition-access.md#listener-timing)
now waits up to 50 ms for an unexpected connection, leaving scheduling
margin over the measured delays. A delay in just the unit test would
leave the same race in the signed harness. The new deterministic
regression failed before the change. All six controls passed in normal
and optimized Python on Linux and the Mac after the change.

The earlier Linux run at `5f6f8d5` completed with only the two reported
checkpoint failures. Full reruns on the new tree are pending. No change
to the app, privileges, test fixtures or public loading.

## Form and table paint observations

**2026-12-26 · Revision 1.12.2 · M4, M6 · A03, B13, R08–R09, S03, V01**

On `5f6f8d5` both full suites failed the two paint checkpoints. Each host
reported the same nearby pairs for v2 and v4. Both pairs ended within
seven rows of completion. [ADR 071](decisions/071-paint-checkpoint.md)
moves the first pauses earlier in each measured fill. Keeping the first
pair found would leave little room before the last row. The fixture,
progress and rejection tests, second slice and ordinary limits stay fixed.

With the ordinary guest from the failing run, all seven release
isolator checks passed on Linux. V2 advanced from 22,720 to 55,360
pixels, v4 from 22,400 to 55,040. Formatting and the 342 document
checks passed. Full rebuilt verification on both hosts remains open.
Public loading stays off.

## Column groups

**2026-12-26 · Revision 1.12.1 · M6 · R05–R06, R08–R09, X1, V01**

Chrome measurements of empty and populated groups showed that the engine
copied too many widths. An empty group acts like one column. For actual
children, only [automatic layout](decisions/256-table-widths.md) supplies
a group length to a column whose own width is auto. Copying a percentage
across several children could consume all the available space.
[Fixed layout](decisions/260-fixed-tables.md) leaves explicit columns alone.
A three-state marker replaces the previous width flag without a second
pass over the children.

A fixed 400 px table with an 80 px group, an auto column and a 60 px
column started the third cell at 140 px before the change. Chrome put
it at 230 px. All 20 focused native tests passed. The same 1,200
fixed-layout comparisons still matched. On 500 separate automatic tables
with spans and column groups, 29 differed before and 16 after, using
the same first-word threshold as [fixed tables](#fixed-tables). All 16
contain spanning cells. Automatic sizing under wide cells remains open.
Full Linux and Mac checks are pending.

## Fixed tables

**2026-12-26 · Revision 1.12 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

[ADR 260](decisions/260-fixed-tables.md) sizes fixed tables from their
columns and first row. Automatic sizing let later text widen columns.
Keeping all slots under a span costs extra positions, charged to the
existing budget. Later text can now overflow a fixed column.

In a local Chrome comparison on Linux, 315 of 400 original two-row
tables differed before the change and 16 differed in the initial draft.
It dropped columns under spans, and overcommitted percentages included
padding too early. A further 800 tables exposed one more difference.
The winning percentage from a cell must carry its own padding. After
correction all 1,200 matched. Each first word had to start within 0.1 CSS
px of Chrome at a 600 px viewport, allowing for fractional layout units.
These were exploratory inputs, separate from the committed regressions.

All 19 focused native tests and nine release guest tests passed on Linux,
including slot exhaustion and recovery. Formatting, targeted Clippy and
342 document checks passed. The full Linux and Mac suites remain open.
No network or scripting changes.

## Static form boxes

**2026-12-26 · Revision 1.11 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

[ADR 259](decisions/259-form-boxes.md) paints choices, lists and multiline
text in offline fixtures. Reusing the line breaker preserves authored breaks
and soft wrapping at the cost of a local scene. Hints appear only on empty
text fields. No control can edit, submit or open a menu.

The draft left clipped lines in page text, highlighted multiple selections
in single-choice lists and used two size limits for lists. Regression tests
reproduced all three. A local Chrome comparison also showed that both types
of select use border-box sizing. A 90 px list in the draft measured 96 px.
Updated the older form guide to match the dimensions already tested in 1.10.

After correcting list sizing and separating text defaults, all 24 focused
native tests and five release guest tests passed on Linux. Formatting,
targeted Clippy and 341 document checks passed. The full suites and Mac
verification remain open.
Public loading stays disabled.

## First-load answers

**2026-12-26 · Revision 1.10-trial.1 · M4 · F03, S03–S04**

Ayan said yes to three questions. [ADR 258](decisions/258-first-load-answers.md) counts a
revocation list until its own expiry for a day after our fetch, in the maintenance
tool and in the browser's check. Amazon's policy page is no longer fetched, and the
latest Apple policy stays in the private folder for the review.

All 74 tool tests, four lock tests and 149 TLS tests pass on Linux. They cover
a list issued 40 days ago, equality at both limits, a fetch time in the future, a
missing time and one list leaning on the other's fetch.

At 16:47 UTC the pre-checks stopped the first try. Amazon had renewed the candidate page's
certificate that day under M01, and only M04's list was approved. Nothing was downloaded.
Ayan then approved [all four sister issuers](decisions/258-first-load-answers.md#sister-issuers).
M01's certificate was read from the Mac and pinned, and our rules accept the new leaf.

**[Batch 1](decisions/258-first-load-answers.md#first-batch) ran at 16:52 UTC.** Every download
arrived and both signatures were good, but our own rules were too narrow for the real
revocation lists and Apple's current schema. Both are widened, with tests that sign real
lists. The schema and policy were read and the review is recorded. The bundle is still
empty and public loading stays off. Batch 2 is due after 16:52:43 UTC on 2026-12-27.

A filled bundle with made-up digests compiled with both switches in a throwaway checkout, so
the constant that the tool prints fits the source. One evidence check at real sizes takes
about 1.4 ms on Linux.

Main reached `b471187` with the page details, both full suites green: 1,720 Linux tests
and 1,725 on Apple Silicon, none ignored, and all 36 Mac checks. At `e5d417a` two clean Mac
builds [agreed on the guest](decisions/139-apple-inputs.md) and the
[signed composition](decisions/140-signed-evidence.md) passed.

## Page details

**2026-12-26 · Revision 1.10 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Main reached `1edf0eb` with both full suites green: 1,710 Linux tests and
1,715 on Apple Silicon, none ignored, and all 36 Mac tasks.

[ADR 257](decisions/257-page-details.md) fixes what still differed from Chrome on ten
realistic pages, seven of which had words elsewhere. All ten now agree apart from
the listed limits. A separate matrix fixes
[60 original pages](../tests/compat/page_details.md).

Only nine named characters worked before, so `&rsquo;` showed as raw text. The full
table of the HTML Standard adds 24 KB to the renderer. Hyphens never offered a
break, which widened tables and pushed words to the next line.

Older tests pinned the 1.2 line factor, pictures at the bottom of a line and the
first control sizes. Each new value was measured in Chrome or follows from its rule.
The three benchmark pages changed height, so
[their baselines](../benchmarks/native.py) moved and the old ones stay readable.

The catalog fixture leaned on buttons that took the page's font and colour. It now
resets both, as real pages do, and draws the same frames. The signed file check now
clicks the middle of its field, which moved up 11 px.

The second pass first ran at two nested levels only, and a page shell of three
flexible columns kept its text at the top. Six levels and a count for nested passes
cover it without letting hostile nesting multiply the work.

At `fb55393` two clean Mac builds [agreed on the guest](decisions/139-apple-inputs.md)
and the [signed composition](decisions/140-signed-evidence.md) passed.

## Table widths

**2026-12-26 · Revision 1.09 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Main reached `70f0733` with both full suites green: 1,706 Linux tests and
1,711 on Apple Silicon, none ignored, and all 36 Mac tasks. The local page copy
that Ayan tries was rebuilt from it.

[ADR 256](decisions/256-table-widths.md) shares a table's width as browsers do.
A separate matrix fixes [35 original tables](../tests/compat/table_widths.md). On
600 random tables the differences from Chrome fell from 389 to none. Four older
tests pinned equal shares. Each was measured in Chrome before it changed.

At `63c2e7a` two clean Mac builds [agreed on the guest](decisions/139-apple-inputs.md)
and the [signed composition](decisions/140-signed-evidence.md) passed.

## Boxes beside floats

**2026-12-26 · Revision 1.08-floats.1 · M4, M6 · X1, N03, R05–R06, R08–R09, S03, V01–V04**

Main reached `77d5fb8` with both full suites green: 1,700 Linux tests and
1,705 on Apple Silicon, none ignored, and all 36 Mac tasks.

[ADR 255](decisions/255-beside-floats.md) lets tables, pictures, clipping boxes
and flexible rows stand beside floats, supports `clear` on either side, and keeps a
page whose pictures exceed the 64 places. A separate matrix fixes
[39 original pages](../tests/compat/beside_floats.md) that Chrome places alike. On
700 random pages the differences fell from 251 to 16.

The first version [cost every page about 8% more](decisions/255-beside-floats.md#cost-in-the-sandbox)
in the sandbox and stopped one table page. The sandbox checks caught it before
the join. At `0d2e193` two clean Mac builds [agreed on the guest](decisions/139-apple-inputs.md)
and the [signed composition](decisions/140-signed-evidence.md) passed.

## Refusals, limits and a second audit pass

**2026-12-26 · Revision 1.07 · M4 · N02–N03, S01–S04, V01–V04**

Main reached `e62c6e5` with both full suites green: 1,700 Linux tests and
1,705 on Apple Silicon, none ignored, and all 36 Mac tasks.

This closes the offline part of items 4, 5 and 22 of the [first load list](first-load.md):

- The signed broker service [refused 78 malformed requests](verification/network.md#malformed-requests)
  and kept its records.
- The signed app [holds each page limit](verification/shell.md#trial-app-checks) at its
  exact value and one step past it.
- We [stay on Rust 1.88.0](decisions/251-rust.md). Newer releases still build
  some safe code wrongly.
- The [second audit pass](self-audit.md#second-pass-2026-12-26) found nothing material.
  No package has an open advisory, and one command now checks that.

Two of our first expectations were wrong and changed after review. A picture
past the page total is left out, as the specification says, and the page goes
on. A list of 65 pictures says "could not be drawn", since a failed worker
gives no reason. One failure came from the test server, whose 256-byte records
met our 4,096 record limit. Long replies now use records of ordinary size.
Nothing was loaded from the internet, and no product code changed.

## Joined margins

**2026-12-26 · Revision 1.06-margins.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Main reached `039560b` with both full suites green: 1,694 Linux tests and
1,699 on Apple Silicon, none ignored, and all 36 Mac tasks. The local page
copy that Ayan tries was rebuilt from it with the fixed script engine.

[ADR 254](decisions/254-joined-margins.md) removes the extra space around
paragraphs and headings inside items, headers and quotes. A separate matrix
fixes [39 original pages](../tests/compat/margin_joining.md) at coordinates that
Chrome shares. On 600 random pages the differences fell from 329 to 9.

At `5dad8ea` two clean Mac builds [agreed on the guest](decisions/139-apple-inputs.md)
and the [signed composition](decisions/140-signed-evidence.md) passed. Two
benchmark pages got [16 px shorter](decisions/254-joined-margins.md#result),
and their pinned heights moved after review.

## Lists and a safer script engine

**2026-12-25 · Revision 1.05 · M5, M6 · J01–J03, X1, R05–R09, S01–S04**

This batch joins [list markers and inline text](decisions/252-list-inline.md)
with the [script engine update](decisions/253-script-engine.md). It registers
[1,412 local observations](../tests/compat/README.md). The two
[paint pauses](decisions/071-paint-checkpoint.md) moved and were measured again.

The first Linux run at `9411f5d` failed on [pinned item counts and one script
page without a document type](decisions/252-list-inline.md#pinned-benchmark-counts).
Both were test inputs, not engine faults. At `cb429b9` two clean Mac builds
[agreed on the guest](decisions/139-apple-inputs.md) and the
[signed composition](decisions/140-signed-evidence.md) passed.

macOS removed 140 unused files from the private Mac checkout overnight, since
it clears `/private/tmp` after three days without use. They came back from Git,
the build output was discarded, and the runner now refuses any other change.

## Script engine memory safety

**2026-12-25 · Revision 1.05-vm.1 · M5 · J01–J03, S01–S04**

[ADR 253](decisions/253-script-engine.md) moves rquickjs, rquickjs-core and
rquickjs-sys to 0.15.0 for RUSTSEC-2026-0709. No other locked package changed.
The bundled source was matched to upstream by content, since its version text
is wrong again. Four later upstream fixes that no release has yet go into the
page VM. Pages lose code from strings, shared memory and stack hooks.

Twelve [memory cases](verification/script.md#script-engine-memory-cases) ran
under AddressSanitizer on Linux x86-64:

| Engine | Six advisory classes | Later fixes |
| --- | --- | --- |
| 0.14.0, control | All reported a memory error or crash | Two leaks and the early resume seen |
| 0.15.0 as published | All correct or refused | The same three seen |
| 0.15.0 with the page VM patch | All correct or refused | All correct |

The failed string conversion fix has no case of its own, since it needs an
exact allocation failure. Two of our first cases missed the old defects. The
control run showed that, and both were sharpened.

With Rust 1.88.0 on Linux the complete page worker passed nine page tests and
16 hostile tests in debug and release. The hostile tests now include the
memory cases and the pinned globals. The document study passed in both
profiles, as did the ordinary script tests in debug with strict Clippy. The
audit inventory matched six target trees, 27 archives and 2,209 files.

The job study held exactly 1,000 entries in all six bursts and passed seven of
seven release runs. In debug it failed two of 30 runs. To find out why, 22
rounds alternated the old and the new engine. The old one failed once, on the
100 ms wall clock in one case, and the new one never did. The first two
failures did not record their cause. No limit or assertion changed.

rquickjs 0.15.0 also removed the call that runs one job, so a small reviewed
unsafe module now makes it. Draining the whole queue instead would have lost
the step limit and the check after each job.

**Apple Silicon.** The first attempt waited an hour for the machine and gave
up. The full Mac suite now runs the memory cases and the signed page worker
before this reaches main.

## Lists and inline text

**2026-12-25 · Revision 1.05-lists.1 · M6 · X1, R05–R09, S03, V01–V04**

Main reached `1ca15c5` with both full suites green: 1,676 Linux tests and
1,681 on Apple Silicon, none ignored, and all 35 Mac tasks.

[ADR 252](decisions/252-list-inline.md) gives plain lists their bullets and
numbers, draws struck and overlined text, raises superscripts and lowers
subscripts, and lets `center` and `align` move tables and boxes. Class and ID
selectors ignore case on pages without a document type. A separate matrix fixes
[90 original cases](../tests/compat/list_inline.md), of which 13 matched before.

A helper wrote the first version and stopped when agents were reduced to one.
The lead reviewed the whole change, compared one page with Chrome, and added
the guest checks and records. The comparison shows larger gaps around
paragraphs inside items, because parent and child margins still do not join.

## HTML tree, foreign content and sharp pages

**2026-12-25 · Revision 1.04 · M4, M6, M7 · X1, D01, R01–R09, S03**

Ayan approved the Galley captures on 2026-12-25 at 8:33 AM ET, "I say ok
for the new design", and main reached `dfbeaee` with both full suites
green: 1,603 Linux tests and 1,608 on Apple Silicon, none ignored. He did
not decide whether rulers stay on after quitting, so they do not.

This batch joins the [Standard's tree construction](decisions/248-html-tree.md),
[foreign content and named quirks](decisions/250-foreign-content.md) and
[page frames at the display's density](decisions/249-crisp-pages.md). It
registers [1,322 local observations](../tests/compat/README.md). The two
[paint pauses](decisions/071-paint-checkpoint.md) now differ.

The first Linux run at `26aa1c0` failed two benchmark tests with
[pinned node counts](decisions/248-html-tree.md#pinned-benchmark-counts).
The review found only dropped whitespace, so the counts moved.

At `476a7a3` Linux passed 1,676 tests with none ignored. Apple Silicon
passed 1,681 and 34 of 35 tasks. The debug service check failed because the
unoptimized interpreter [reached the worker's processor limit](decisions/161-service-seal.md#processor-limit-in-debug-builds).
Development builds now optimize the interpreter. The limit did not move,
and both suites must pass again before this batch reaches main.

## Sharp web pages

**2026-12-25 · Revision 1.03-crisp.1 · M4, M5, M7 · D01, B01–B05, R03–R05, S02–S03, V01**

Two faults in the reviewed trial picture are corrected under
[ADR 249](decisions/249-crisp-pages.md). Web pages are now drawn at the
display's real density and at the zoom, through the packet, the isolated
renderer, the session and the window. The background of the root or body
covers the whole canvas, in web pages, the local file window, bundled pages
and tab pictures. No ceiling, permission or gate changed.

A window that one frame cannot hold at full density gets less, and so does a
page whose dense frame fails. The window says so beside the address. What
find, selection and VoiceOver text would need is [written down](decisions/249-crisp-pages.md#find-selection-and-voiceover-text)
and not built.

**Mac.** On macOS 27.2.1 arm64 with a 2× display, `live-path-test` passed at
`9a5bbb2`, whose code this change set keeps. A 904 × 737 pt page was drawn as
1,808 × 1,474 frame pixels. Its background had the exact color in all four
corners. The costly page and the 1,500 pt window opened with less detail and
said so. All refusal, stop, record and probe checks passed as before.

At `5627071` these passed too: the signed run of the same checks, the native
self-test, the composition with its load check, `tests/launch-pages/run.sh`
and `local-file-test`. Afterwards one session file was split without a change
in behavior. The two [trial](design/galley/trial-light.png) [pictures](design/galley/trial-dark.png)
were replaced from the final run. No other stored picture was.

**Linux.** In debug, 563 engine, 116 browser and 81 broker tests passed with
the script, local file, protocol and session suites. Protocol and session also
passed in release, and so did every guest test against a freshly built guest.
At the 64 KiB document limit the largest dense frame used 334.7 million of
500 million fuel units.

**Changed expectations.** One test required white pixels past the end of a
page whose root is colored. It now requires that color. The first Mac run
failed a color check by one level, because a screen capture passes through
the display's profile. The check now draws in sRGB and compares the sheet,
table and logo colors exactly, where it used to allow a difference.

**Open.** A move between a 1× and a 2× display was tested in the session only.
Windows wider or taller than 1,024 pt at 2× are still softer than the display.
Pictures enlarge without smoothing. The whole workspace suite and the other
Mac suites are left to the lead.

## Foreign content and quirks

**2026-12-25 · Revision 1.03-tree.2 · M6 · R01–R05, R07–R09, X1, S01, S03, V01–V04**

An inline SVG with thousands of shapes no longer refuses its page.
[ADR 250](decisions/250-foreign-content.md) reads SVG and MathML by the HTML
Standard's foreign rules and lays each drawing out as one empty box sized by
its attributes, rules and `viewBox`. Shapes are not drawn. Elements inside have
their own node kind, so a drawing's script, style, title, link or picture is
never taken for the page's. A drawing's first `title` is available as its label.

`iframe`, `noembed`, `noframes`, `xmp` and `plaintext` now hold text only. An
`iframe` keeps an empty box and never loads anything. The document type selects
a quirks mode, and pages without one follow eight
[named quirks](decisions/250-foreign-content.md#quirks). A rolled-back margin
on a list inside a list now stays zero.

**Choice.** A separate node kind costs edits a refusal on drawing elements, but
each reader of HTML names stays correct without a new check. A namespace field
would have widened every node.

**Changed fixtures.** Twenty test files now state a document type or, in one
case, expect `noframes` to be text. [The record lists them](decisions/250-foreign-content.md#updated-fixtures).
Their expected positions are unchanged.

**Evidence.** At `d346e20` 3 of 32 [pairs](../tests/compat/foreign_content.md)
matched. All 32 match now. On Linux 851 engine tests passed in debug and
release, and 220 browser, protocol, session and script tests in debug. The
rebuilt guest matched native bytes in 140 release tests across all 47 groups.
Three of those first failed for want of a document type and passed after the
fixtures stated one. A guest page with 5,000 shapes drew the same pixels as one with a
single shape, and 6,000 shapes needed no further style or scene item. Strict
scoped Clippy, formatting, the source guard and the document check passed. The
workspace suite and Mac were not run.

**Two failures.** The same [paint pauses](decisions/071-paint-checkpoint.md) as
in revision 1.03-tree.1 fail for modes 2 and 8 with `checkpoint Output, no
adjacent partial frames in range`. The offsets were not moved.

**Open.** The Mac app does not read drawing labels yet. The
[quirks left out](decisions/250-foreign-content.md#quirks) include class names
ignoring case and percentage heights. The 32 pairs are not yet in the local
total or the serial isolation run. No UI, permission, network or distribution
change.

## HTML tree construction

**2026-12-25 · Revision 1.03-tree.1 · M6 · R01–R05, R08–R09, X1, S03, V01–V04**

Pages that omit or cross tags now get the tree the HTML Standard gives them.
[ADR 248](decisions/248-html-tree.md) replaces the tree builder with the
Standard's insertion modes. An omitted `</td>` no longer nests later cells, rows
get their `tbody`, unclosed formatting continues in the next block, and
content that a table cannot hold moves ahead of it.

**Gaps found first.** Only `p` and `li` ended by themselves. End tags had no
scope, so one inside a cell could close the table around it. Formatting was
never reopened or split. Rows and cells were accepted anywhere, late metadata
opened the body, `noscript` in the head did too, and repeated `body` attributes
were lost.

**Defaults checked.** The values of [ADR 247](decisions/247-html-defaults.md)
were compared with the Standard's rendering section.
[Seven differed](decisions/248-html-tree.md#corrections-to-the-defaults) and
were changed, among them border color, line height of `sub` and `sup` and the
margins of nested lists.

**Limits.** Tree depth, nodes, attributes and token size keep their ceilings. Two
new totals bound work that the Standard leaves open: 16,777,216 steps and
4 MiB of attributes copied into reopened elements. Beyond either the page fails.

**Changed fixtures.** Eleven test files placed links or cells where markup can
no longer put them, counted levels without a `tbody` or used a corrected
default. [The record lists each](decisions/248-html-tree.md#updated-fixtures).
Coordinates are unchanged in those that now build their tree through edits.

**Evidence.** At `6623239` 9 of 36 [pairs](../tests/compat/html_tree.md) matched.
All 36 match now, as do 87 hand-written trees. On Linux 830 engine tests passed
in debug and release and 220 browser, protocol, session and script tests in
debug. The rebuilt guest matched native bytes in 138 release tests across all
46 groups. Strict scoped Clippy, formatting, the source guard and the document
check passed. The workspace suite and Mac were not run.

**Two failures.** Both fixed [paint pauses](decisions/071-paint-checkpoint.md)
fail on the new guest with `checkpoint Output, no adjacent partial frames in
range`, for modes 2 and 8. Parsing now does different work before painting,
so the pause lands elsewhere. The offsets were not moved.

**Cost.** On 2,500 ordinary sections, style made 5,023 allocations and layout
245,140 before and after, with equal byte totals. Parsing made 3 fewer and
used 260 more bytes. Its best time went from about 9.2 to 10.4 ms on the shared
computer, too noisy for a firm figure.

**Open.** SVG, MathML, frames and quirks [came next](#foreign-content-and-quirks). The 36 pairs
are not yet in the local total or the serial isolation run. No UI, permission,
network, script or distribution change.

## Galley review

**2026-12-25 · Revision 1.02-galley.4 · M7 · D01, B01–B05, B10**

A full-size review of the captures found eight faults, all now corrected.

- Bookmark and Library were missing from most pictures, not from the app. The
  test windows had no records. Pictures now come from windows that do.
- Selecting a tab cut its title. It wraps instead, and the close control sits
  on the title's first line in every tab.
- Crowded tabs were sliced under the window buttons. The column now stops at
  whole tabs and counts the rest.
- Library had two heavy lines, a leftover hint and a reset that belongs to
  Settings. Row actions are now quieter than page names.
- The current Find result was the least readable word on a dark page. It is now
  white on the signal color, at 6.8:1 on any page.
- The new tab page repeated each title in bold above the page. One small line
  now labels it.
- A long address ran to the window's edge.

A second look moved the first row up 2 pt to the middle of the window buttons
and gave every tab the same space below it. Two older conditions trusted a
view's visible area, which current macOS no longer clips to the view. The rule
that keeps the selected tab in view and its check now compare whole rows.

On macOS 27.2.1 with Apple Silicon at `2bdf8aa` these passed: the native
self-test in debug and release, `live-path-test`, `signed-host-test`,
`local-file-test`, `navigation-test`, `actions-shell-test`, `desktop-rehearse`,
`app-access-test` and `script-shell-test`. The thirty stored captures come from
that commit. `packaged-test` first failed to compile, since two types shared a
name. It passed at `50b42e5`, which only renames one, as did the self-test again.

The signed relaunch check first failed, because it saved a window in the same
instant that a reading position was being written. It now waits for that write
and also requires the position to be saved, cleared and absent after recovery.
Nobody has used the window with a pointer, in full screen or with VoiceOver.

## Galley in the trial app

**2026-12-25 · Revision 1.02-galley.3 · M4, M7 · D01, B01–B05, N01–N02, S03**

Galley now sits on the batch with grids, generated content, the open panel fix
and the [offline trial app](decisions/244-live-path-app.md), which uses the same
window. The page session, its address handling and its limits are unchanged.

Joining them exposed one fault before any run. A tab's picture copies the
bundled reader's layout, and under a live page that reader still holds the
home page. The trial app would have shown the home page under a web address.
Live pages are now [pictured](../crates/platform-macos/Sketch.swift) from the
checked frames their tab already holds, with no request. A trial check compares
the picture's size and color with the page and counts the requests.

The words One-page trial stay in the first row of a trial build at every width,
since that state is exceptional.

On Linux all 116 browser tests passed in debug. The Mac runs of this combined
tree follow in this entry.

## Galley window

**2026-12-25 · Revision 1.02-galley.2 · M7 · D01, B01–B05, B08–B10, P01–P04, S03**

The app now uses [Galley](decisions/246-galley.md). The pine and cream palette,
Stillwater, the numbered sheets, the logo and the old start page are deleted.
[Drawings](design/galley/drawings.png) of 27 states came first. The window,
Library, Settings, Find, failures and the local file window follow them.

**Choices.** The Offline label and the Home button left the window, since one
never changes and the other stays in the menu. A narrow window starts at 640 pt
instead of 900, because the tab column is 84 pt narrower. Find now tints every
result and marks each on the tab's picture. Rulers last until the app quits,
because keeping them would need a new stored preference.

**Checks changed with the design.** The spoken order lists tabs, then New Tab,
then the address row, and no longer expects Offline or Home there. The private
label is checked in the tab column, or in the first row of a narrow window.
Start page order runs across instead of down. Library sections open from the
toolbar and menu instead of the rail. Leaving a visited page adds one exact
revision for its place. Contrast now also covers the line under a field at 3:1.
No assertion about drafts, commits, stale actions, consent or removal changed.

**Faults found.** A picture that arrived late could push the selected tab out of
view. A tab showed its previous page at full strength while the next one was
painted. Leaving a page while its visit was still being written lost the place,
which failed one run in two. Each has a check that fails without its fix.

On macOS 27.2.1 with Apple Silicon the native self-test passed three times in
debug and once in release. The navigation, reader action and desktop rehearsal
suites passed in full. Sixteen tabs held 4.4 MB of pictures. On Linux all 115
browser tests passed in debug and release. The signed suites follow separately.
Nobody has used the window with a pointer or VoiceOver yet.

## Galley groundwork

**2026-12-24 · Revision 1.02-galley.1 · M7 · D01, B01–B05, B10, P01–P04, S03**

Ayan chose Galley, with rulers off by default and one saved reading position.
[ADR 246](decisions/246-galley.md) records the rules. This step adds two parts
that the window does not use yet.

The profile keeps one position per visited page and moves to version 2. Tests
start from version 1 bytes and cover loading without a write, a cut or whole
unpublished upgrade, a process exit on both sides of the rename, stale and
private refusal, and removal with the visit or the history.

The engine's finished scene can be copied and painted on a worker as a
miniature. Tests check that this causes no dispatch, leaves the page's pixels
identical, joins bands exactly and refuses stale or oversized requests.

On Linux 28 profile and 12 bridge tests passed in debug. No Mac or release run
yet. No permission, network or script change.

## Three directions to replace Field Notes

**2026-12-24 · Revision 1.01-design.1 · M7 · D01, B01–B05, P01–P02**

Ayan said the shipped window looks vibe coded. The [audit](design/directions/README.md)
agrees and lists why, screen by screen. Three static directions differ in where
tabs live, how the address works, what a new tab is for and how a private
window is marked. [ADR 245](decisions/245-design-directions.md) is Proposed and
recommends B, Galley. The app is unchanged until he picks.

Recoloring the current window was rejected, since its composition is the fault.
Three rounds were drawn. The first two were dropped for stock private windows,
an unexplained B and an A with no idea of its own.

Nine 2,104 × 1,562 captures were rendered offscreen on the Mac with its fonts
and active window buttons. Page pixels came from the engine in this tree. Visits,
bookmarks and reading positions are sample data. Contrast was computed. Keyboard,
VoiceOver, narrow windows and dark appearance were not drawn. No Rust, Swift or
test file changed, so no build or test suite was run for this entry.

## Defaults, trial app and launch counts

**2026-12-25 · Revision 1.02 · M4, M6 · X1, A03, R05–R09, S01–S03**

Main reached `77a0ec8` with both full suites green: 1,573 Linux tests and
1,580 on Apple Silicon, none ignored. This batch joins the [offline trial
app](decisions/244-live-path-app.md), exact launch counts for the service
load and [HTML defaults](decisions/247-html-defaults.md), and registers
[1,254 local observations](../tests/compat/README.md). The
[paint pauses](decisions/071-paint-checkpoint.md) moved to 6,661,000.
Both suites now also run the trial app's checks. Public loading stays off.

## HTML defaults

**2026-12-25 · Revision 1.02-html.1 · M6 · X1, R05–R09, S03, V01–V04**

A plain `<table>` is now laid out as a table. [ADR 247](decisions/247-html-defaults.md)
adds one user-agent layer below author CSS for tables, definition lists,
figures, rules, field sets and small inline elements, with the legacy table
attributes as hints. It also settles the alignment question of
[ADR 233](decisions/233-table-spans.md#cell-alignment): HTML cells follow
their row, middle by default, and other cells start at baseline.

**Changed fixtures.** Nine existing test files relied on the old values.
[The record lists each one](decisions/247-html-defaults.md#updated-fixtures)
with its reason. Two alignment cases have new expected positions. The others
now write out the reset or placement that they had assumed.

**Evidence.** At `d9d19cb` 2 of 60 [pairs](../tests/compat/html_defaults.md) matched.
All 60 match now. On Linux all 799 engine unit and integration tests passed in debug and
release, with 216 browser, protocol and session tests in debug. The rebuilt
guest matched native bytes in 135 release tests across all 45 groups. Strict
scoped Clippy, formatting, the source guard and the document check passed. The
workspace suite and Mac were not run.

**Two failures.** Both fixed [paint pauses](decisions/071-paint-checkpoint.md)
fail on the new guest and passed on the `d9d19cb` guest. Each stops with
`checkpoint Output, review 6657000 fuel`, for modes 2 and 8. The guest
does different work before painting, so the pause lands elsewhere. The offsets
were not moved.

**Choices.** The values fill the cascade slots directly instead of a parsed
UA sheet, which would match selectors on every element. No element gained
storage. On 2,500 ordinary sections, style made 68 allocations and layout
70,444 before and after, with equal byte totals. Timings of the two builds
overlapped on the shared computer and support no claim about speed.

**Open.** `s` is not struck through, `sub` and `sup` shrink without
shifting, and `li` still shows no marker. `center` does not center
child boxes. The parser of this revision closed no cell or row by itself, so a
page that omitted `</td>` nested its cells ([since fixed](#html-tree-construction)). The trial app's
[own page](../tests/live-path/fixture/index.html) now lays out its table. Its Mac
checks were not rerun. The [page benchmarks](../benchmarks/page-cost.md) contain
a table, so earlier timings and output no longer compare with new ones.
The 60 pairs are not yet in the local total or the serial isolation run. No
UI, permission, network, script or distribution change.

## Counted service load

**2026-12-25 · Revision 1.01-count.1 · M4 · A03, S01–S03**

The [composition load check](../tests/composition/load.py) once reported eight
broker children and no renderer worker. The renderer had run. The check
read `ps`, and `ps` lists a process that ends while it is still reading as
`(Raster)`, not `Raster`. The old check did not know that form. In six
diagnostic runs of about 60 listings each, 42 to 47 held the renderer in
some form. The old match found it in only 5 to 10. On a busy Mac that could
fall to zero.

Neither a passing nor a failing listing proves much, so the check no longer
relies on one. The composition now builds a second signed copy in which each
[launch owner](../crates/platform-macos/Renderer/Launcher/PageHeld.c) counts
its own workers. A worker is gone only after its own final status and usage.
The load must report exactly these numbers.

| Service | Started | Confirmed gone | Alive at most |
| --- | --- | --- | --- |
| Renderer | 97 | 97 | 1 |
| Broker | 10 | 10 | 8 |

`ps` now only fails the check for too many workers, an unexpected process
or a worker above 256 MiB. Seeing too few is printed and never judged.
The ordinary copy still runs the same load. The check fails if that copy
contains the counters. It also requires the page guest to be in the renderer
worker and in no other program, so an accepted page cannot come from
anywhere else.

On macOS 27.2.1 arm64 the counted load gave the exact numbers in 11 of 11
runs in each composition, ad hoc and developer-signed. The renderer owner's
[own control](../tests/launch-pages/Child.c) expects nine started, nine gone
and one at most, and passed in debug and release. The Rust owner's control
expects eight at most and none left. It passed on both platforms. No product
behavior, permission, dependency or gate changed.

## Address bar to page session

**2026-12-24 · Revision 1.01-live.1 · M4 · A03, B06–B09, F02–F03, N01–N05, S01–S04**

A [separate trial app](decisions/244-live-path-app.md) connects the Field
Notes address bar and tabs to the existing page session and both offline
services. `make browser` and `make local-browser` gain none of it. This
finishes items 17 to 20 of the [first load list](first-load.md) as far as
they go offline. No permission changed, no host was contacted and no build
with a network permission exists.

- The [network child](decisions/093-live-broker.md) installs the worker
  limits before anything else and runs behind the same confirmed launch and
  accounting. Both were missing before.
- A new set of [compiled replies](../crates/broker/examples/trial-replies.rs)
  has a page in the candidate's shape and 13 bad answers. A ledger ends the
  child on any request it did not plan.
- The [network recipe](decisions/244-live-path-app.md#the-locked-recipe) is
  written and refuses at its first check, since the evidence bundle is empty.
  Starting the app needs one more step that only a person can type.
- The maintenance tool keeps the latest fetched CT schema in its private
  folder. The policy pages are still discarded under [ADR 160](decisions/160-trial-maintenance.md),
  so their exact text cannot be reviewed from a batch. A new
  [bundle tool](../maintenance/trial/bundle.py) turns a staged set into the
  compiled constant. The [runbook](trial-day.md) has commands for steps 9, 10
  and 12, and its hard stop at step 11 is unchanged.

**Mac.** On macOS 27.2.1 arm64, `make live-path-test` passed ad hoc and with
the local development identity at `50c62c2`, whose code this change set keeps.
Three variants of five programs each held exactly their sandbox grants. Only
the child of one variant contained socket code. In that run:

- A page in the candidate's shape loaded from the start page with one request
  per part. Redirect, Back, reload, scroll, zoom, a link, two tabs and both
  crossings to bundled pages passed.
- 13 bad answers kept the old page and pixels and sent one request each. The
  slow one ended at the 10 s header limit.
- Stop met a running load 32 and 33 times out of 40 and no late page
  appeared. Closing a tab or window ended the child too.
- The real network child failed at its first lookup of a reserved name. A
  probe in the child's place was refused both files, a connection and a
  listener that heard nothing.
- With history consent on, no web address or title was recorded.

`make browser` still holds only the sandbox grant and no session or service
code. The ordinary self-test and the Rust broker tests passed.

**One unexplained miss.** The first run of the existing [composition load check](../tests/composition/load.py)
failed with `Unexpected worker counts 8 and 0`. Its sampler never saw the
renderer worker. Three more runs of the same commit passed. The check was
not changed. The cause was not proven then. The [counted
service load](#counted-service-load) explains it.

**Found and fixed.** A closed tab that showed a web page could be reopened
with a dead session, because the reader keeps any tab while no history
removal is running. Three expectations in the new checks were wrong and were
corrected: a redirect to the visible page adds no history entry, parts from
another site are dropped before the broker sees them, and a page is drawn
again when the notice row changes its height.

**Linux.** All 81 broker unit tests, 18 driver tests and three example
self-checks passed in debug and release, with 65 maintenance tests, seven
lock and inspection tests and two bridge tests. The maintenance tests made no
network call under `strace`. The real child ran there under the service's
launch, limits and accounting, without a resolver. A filled synthetic bundle
compiled with both trial switches in a deleted copy, by `cargo check` only.

**Open.** The network recipe was never run, so its signing and the typed
start are checked by reading and by their refusals only. No person used the
app, and VoiceOver reads no text of a web page. The candidate's table will
show as running text, and a stylesheet or logo named by a full address will
be missing. The whole workspace suite was left to the lead.

## Panel folder records

**2026-12-24 · Revision 1.00-trace.1 · M5 · B12, S01–S02**

The full Mac suite at `f6e2a42` failed once in the local file trace check.
This was a real, short-lived trace and not a fault of the test. The open
panel saves its last folder in the app's preferences. The app removed that
record when the panel closed, but the preferences daemon writes files on its
own schedule. The failing scan ran about six seconds after the synthetic
record was set and removed. The file was rewritten empty two seconds later.

A small sandboxed probe timed a value that was set and removed at once. It
stayed on disk from about 7 ms to 8 s, and to 10 s with a forced sync. Only
the first write of a process reached the disk, which explains why most runs
passed. The app now [refuses the panel's keys](decisions/235-local-file.md#folder-records)
before the daemon receives them.

The check now reports the file and the kind of match without content. It
watches the container during the run and scans again from a new process at
once and after 15 seconds. It also covers UTF-16 in both byte orders and
fails on a file it cannot read. Results on macOS 27.2.1 with Apple Silicon:

| Build | Rounds | With a trace |
| --- | --- | --- |
| Filter disabled in a private copy | 3 | 2, both in the preferences file as text |
| `cbb8b7f`, quiet | 8 | 0 |
| `cbb8b7f`, six busy processes | 4 | 0 |
| `cbb8b7f`, complete signed check | 1 | 0 |

The third round without the filter met another fault. Run Again measured
the page while the stop reason still took space, so the first new frame
could be 48 pt short. The window now removes the notice first, and the check
asserts the size.

The first version of the filter was wrong. Foundation removes a key by
setting nil through the same method, so the filter also blocked removal of
older records. The new regression case caught it in the first round.

A stranded synthetic page from an earlier crashed run was unrelated, since
every run has its own marker. The check now clears its own old folders.

**Open.** The records above were written by the check as AppKit is expected
to write them. A person still has to use the real panel once and look at the
preferences file, as the [steps](verification/shell.md#open-file-package) say.

## Grid, content and effects

**2026-12-24 · Revision 1.01 · M5, M6 · X1, R05–R09, B12, S03**

Join explicit grid tracks, generated content, opacity, shadows and
visibility, and register them for [1,194 local observations](../tests/compat/README.md).
The [paint pauses](decisions/071-paint-checkpoint.md) moved to 6,601,000.

The batch with the picked local file stayed off main. At `b65628e` the
Mac suite failed a [bound broker study](decisions/131-bound-broker.md) that
closed its own child's input. At `f6e2a42` that passed, but the local
file check found a trace after a picked file. Both runs count as failures.
The trace was a real delay in deleting the open panel's folder setting. Its
fix and evidence are recorded separately in this log.

## Effects on explicit grid items

**2026-12-24 · Revision 0.99-content.6 · M6 · X1, R05–R09, S03, V01–V04**

Join [generated boxes and box effects](decisions/242-generated-content.md)
with [explicit grid tracks](decisions/243-grid-tracks.md). The new item
placement now closes an opacity group around each item, as the flex and
implicit grid paths do. Without that a faded item would have painted at
full strength. Hidden boxes, shadows and generated items needed no change.

On Linux at the joined tree all 787 engine tests passed in debug and
release and all 172 protocol and browser tests passed in debug, with
strict Clippy clean. The matrices hold 35 content and 55 effect rows. The
rebuilt guest matched native bytes in 62 release tests across 20 targets.
Both fixed [paint pauses](decisions/071-paint-checkpoint.md) still fail
with `Output`. They passed at 0.99-grid.2, so this guest needs new offsets.
The other five checkpoint tests passed. No offset moved. The workspace
suite, serial isolation run and Mac, including the changed Swift files,
were not run.

## Outer box shadows

**2026-12-24 · Revision 0.99-content.5 · M6 · X1, R05–R09, S03, V01–V04**

[Paint outer shadows](decisions/242-generated-content.md#outer-shadows)
with offset, spread, blur and color. Three box filters in closed form
replace a stored mask, and each visible layer is charged to a frame budget
before its first pixel. Inset shadows remain rejected.

All 53 [authored pairs](../tests/compat/box_effects.md) match, 16 of them
new. A rounded, offset and spread shadow stays within two levels of direct
integration. On Linux all 762 engine tests passed in debug and release,
and all 172 protocol and browser tests passed in debug. A display item
remains 112 bytes. The guest matched native bytes on 14 test targets.

The first budget of 4,194,304 units failed its guest test. Two 100 px
blurs exhausted the 500 million fuel before the refusal. At 2,621,440
units the guest refuses them and recovers. Twelve cards with two soft
layers used 180 million fuel at 960 × 640.

Both [paint pauses](decisions/071-paint-checkpoint.md) failed with
`Output` and found no adjacent partial frames in their review range. The
guest changed, so they need new offsets. They were not adjusted, and the
earlier commit was not rerun for comparison. No Mac run.

## Opacity groups

**2026-12-24 · Revision 0.99-content.4 · M6 · X1, R05–R09, S03, V01–V04**

[Fade an element with its contents](decisions/242-generated-content.md#opacity-groups)
by mixing painted pixels with a copy of the area beneath. Copies, depth
and mixed pixels are limited before the work. Positioned and sticky
descendants fade as separate groups, which differs from CSS where they
overlap a faded ancestor.

All 37 [authored pairs](../tests/compat/box_effects.md) match literal
colors, 24 of them new. On Linux every engine test and strict Clippy
passed in debug. The guest matched native bytes for nested groups, both
sides of the depth limit and the earlier sticky and float pages. No Mac run.

## Hidden boxes

**2026-12-24 · Revision 0.99-content.3 · M6 · X1, R05–R09, B04–B05, S03, V01–V04**

[Inherit visibility](decisions/242-generated-content.md#hidden-boxes) as
visible or hidden in the spare bit beside alignment and wrapping. Hidden
text stays out of the scene, which removes it from find, copying and
accessibility together. Painting it transparent was simpler but would
have left it searchable.

All 13 [authored pairs](../tests/compat/box_effects.md) match plain boxes.
On Linux all 545 engine unit tests, both new test targets and strict
Clippy passed in debug. The new [guest test](../crates/isolator/tests/box_effects.rs)
matched native bytes under each style mask. No Mac run.

## Counters in generated text

**2026-12-24 · Revision 0.99-content.2 · M6 · X1, R05–R09, S03, V01–V04**

Add `counter-reset`, `counter-increment` and decimal `counter()` under
[ADR 242](decisions/242-generated-content.md#counters). One walk after
the cascade numbers boxes in document order and only runs when a box
reads a counter. Numbering inside the cascade was rejected because it
visits a trailing box before its owner's descendants.

All 34 [authored fragments](../tests/compat/generated_content.md) match,
ten of them new. On Linux the 164 CSS unit tests and the eleven controls
passed in debug. The guest matched native bytes for a counter under each
style mask, and its three earlier tests passed again. No Mac run.

## Generated boxes

**2026-12-24 · Revision 0.99-content.1 · M6 · X1, R05–R09, B04–B05, B10, S03, V01–V04**

[ADR 242](decisions/242-generated-content.md) adds `::before` and
`::after` with strings, `attr()`, `none` and `normal`, plus `clear: both`.
Generated boxes join their owner's children only while layout runs, so
every existing display role applies and the document stays unchanged.
Copying the whole document was the simpler alternative and would have
doubled its text on each reflow.

Generated text paints and wraps. A mark on its runs keeps it out of find,
selection, copying and link names. Accessibility exposes it as static
text. The frame ABI is now version 5.

All 24 [authored fragments](../tests/compat/generated_content.md) match
documents that write each box out. On Linux all 545 engine unit tests
passed in debug and release, along with the nine controls, the pinned
observations and the debug browser and protocol suites. The three new
[guest tests](../crates/isolator/tests/generated_content.rs) match native
bytes under every style mask and with 400 generated list markers. One
existing assertion listed `p::before` as unsupported and now names
`p::first-line`. The Swift changes and their new projection check were
not compiled, since no Mac was used. The paint pauses were not run.
## Definite column item heights

**2026-12-24 · Revision 0.99-grid.2 · M6 · X1, R05–R09, S03, V01–V04**

Partly close the column gap in [ADR 232](decisions/232-flex-layout.md#columns).
In a flex column of definite height, an item with a definite basis and an
explicit minimum height now formats after its siblings, once, with its
flexed height definite. An item with an automatic minimum, including plain
`flex:1`, still exposes only its declared height. Formatting it twice
was rejected because the cost doubles with each nested column.

On Linux the full engine suite passed 764 tests in debug. The library and
seven affected integration groups passed 612 in release. The rebuilt guest
matched native bytes in 36 release tests across eight groups. All seven
paint-checkpoint library tests passed without moving an offset. Strict
scoped Clippy passed in both engine profiles and for both guest tests, as
did formatting, the source guard and the document check. The workspace
suite, serial isolation run and Mac were not run.

## Explicit grid tracks

**2026-12-24 · Revision 0.99-grid.1 · M6 · X1, R05–R09, S03, V01–V04**

Offline grids accept sized and repeated tracks, line and span placement,
column flow and alignment on both axes. [ADR 243](decisions/243-grid-tracks.md)
records the two paths, the compressed lists and the shared
[slot ceiling](decisions/233-table-spans.md). Plain grids keep their
streamed rows, except that alignment now applies to them through the new
path. Names, areas, dense packing and subgrid stay rejected as whole
declarations.

Forcing the older grid tests through the new path found a table item that
opened a row in the wrong grid. A regression case now covers it alone and
inside an outer plain grid. With that fixed all 27 passed once anchors used the
content edge as before. The new path points an `id` at the border edge.
Three expectations in the new tests were derived wrongly and corrected
against the specification, not the output: one spanning share and two rows
after a flexible one.

On Linux the full engine suite passed 762 tests in debug. The library and
seven affected integration groups passed 610 in release. The rebuilt guest
matched native bytes in 38 release tests across nine groups, including
1,000-track lists repeated 70 times. Strict scoped Clippy, formatting, the
source guard and the document check passed. The workspace suite, paint
diagnostics and Mac were not run for this step.

The 107 fragments are not yet in the local total or the serial isolation
run. No UI, permission, network, script or distribution change.

## Bound broker study after the worker contract

**2026-12-24 · Revision 1.00-bound.1 · M4 · A03, S01–S04**

The resistant phase of the [bound broker study](decisions/131-bound-broker.md)
ended with an XPC error on `b65628e`. The study's own owner closed the
child's request pipe while asking it to stop. Since the
[worker contract](decisions/236-worker-contract.md#as-built) the child takes
that as the loss of its parent and leaves within about 120 ms. The study
then found no running child at 250 ms and ended its service on purpose.

Three runs on the Mac separate the causes. The unchanged study failed again.
It passed with only the child's pipe watch turned off. It also passed twice
with that watch on and the study keeping the pipe open until the child is
gone. The Rust owner has always done that, so no product code changed.

No assertion changed. The study still requires a child that ignores SIGTERM
to be running at 250 ms, to exit 1 by itself and to block any replacement.
[ADR 131](decisions/131-bound-broker.md#after-the-worker-contract) lists where
the verified launch covers each of its cases and why the study stays. The
signed access run also passed on this tip under its new flag, `--signed`.

## Local file and verified workers

**2026-12-24 · Revision 1.00 · M4, M5, M7 · A03, B12, J01–J03, N01–N02, S01–S04**

Main reached `8bde023` with both full suites green: 1,506 Linux tests and
1,513 on Apple Silicon, none ignored. This batch joins the [picked local
file](decisions/235-local-file.md) and the [verified worker launch](decisions/236-worker-contract.md).
Their two new source guards met in one file and both stay. The Mac suite
now also runs the full local file check and the launch study in both
profiles. Open File remains a separate package. No gate closes here.

## Services on the verified launch

**2026-12-24 · Revision 0.98-launch.2 · M4, M5 · A03, N01–N02, S01–S04**

The page service and the broker service now start only [confirmed workers](decisions/236-worker-contract.md#as-built).
The old v4 launch is deleted, and the broker bridge has no way to make a
pool without the check. A [source guard](../tests/single-engine.sh) refuses
a service that names an unchecked owner. The compositions and the
instrumented access build use the same launch. The sealed v2 diagnostic,
the Foundation-bound study and older studies keep their own.

A new [load check](../tests/composition/Load.swift) runs against the two
ordinary services. Eight tabs hold a full origin while a ninth waits. One
stuck load is stopped and its slot goes to the ninth. The renderer draws 96
exact pages for eight tabs, stops one more and refuses five changed
headers without a worker. A [sampler](../tests/composition/load.py) requires
eight broker children and one renderer worker at the peak, each at most 256 MiB.

On macOS 27.2.1 arm64, the page service, paint stop and broker owner suites
passed in debug and release. The ad hoc and developer-signed compositions,
the signed access run, the packaged broker suite and the Rust broker tests
passed too. The compositions and the access run build release only. In the
signed access run all five roles were denied all six file and socket operations.

The first load check did not compile. The next one passed, but its sampler
saw no process, because `ps` cut long paths and a worker reports only its
bare name. It then found workers by their parent, but the full state
lasted only milliseconds and could fall between two samples. The load now
holds that state for a second. The expected counts never changed. No
permission, dependency, UI or public access change.

## Verified worker launch

**2026-12-24 · Revision 0.98-launch.1 · M4, M5 · A03, N01–N02, S01–S04**

Ayan accepted [ADR 236](decisions/236-worker-contract.md) for both workers,
offline only. The new owners start the real renderer and the real broker
child paused, check the running image and only then send anything.

The [study](verification.md#verified-launch-study) passed all its cases in
debug and release on macOS 27.2.1 arm64 with the local development identity.

| Case | Observed for both workers |
| --- | --- |
| Wrong hash, wrong identifier, wrong team, other team | Refused with no request sent. Ad hoc control without the team rule passed. |
| File swapped before launch, swapped and restored, or swapped under a running worker | Refused with no request sent |
| Killed while held, or an unapproved image woken early | Refused with no request sent |
| Approved image woken early | Not noticed. It passed the check and worked. |
| Early exit, stale reply | Nothing published |
| Ignored SIGTERM, then Stop | Ended by our SIGKILL with usage |
| Over 3 CPU seconds or 256 MiB | Ended by its own limit, refused by the parent and admission closed |
| Parent killed while the worker was held, idle or busy | Worker gone after 1.5–112 ms. No status or usage. |
| 24 documents and 24 pages at once | 16 documents at most, the rest waited, 6 loads stopped and recovered, no child or descriptor left |

The renderer alone also covers caller loss, an expired or lost caller during
the hold, and exec or fork. The last two retire the service but can come
after the page was sent. An unapproved broker image that was woken early
was denied all six file and socket operations. In two quiet release
runs of 150 launches the page left after a median 1.5–1.7 ms and at most
4.0 ms, counted from the start of the launch. On a heavily loaded Mac the
median was 10.6 ms and the largest 27.2 ms.

**A gap in the first study.** The first full run left a paused worker alive
after its parent was killed. The C study had never killed a parent during
the hold. Held workers now lead their own process group, so macOS ends them.

Other failed runs came from the study itself. A fixed 300 ms wait for a busy
worker was too short on a loaded Mac, so it now reads the kernel's record of
the ignored signal. Timing 150 debug pages took longer than a minute, so
that measurement is now limited by time. No expected result was relaxed.

A broker child that crashes or passes a ceiling still closes the broker until
the app is reopened. That is safe but costs availability.

## Field Notes for local files

**2026-12-24 · Revision 0.99-file.5 · M5, M7 · D01, B04, B12**

The [local file window](decisions/235-local-file.md#window) now uses the
Field Notes colors, type, page mark, offline label, buttons and notice line.
It adds no action and no authority. The main window and this one share one
[frame setup](../crates/platform-macos/ChromeLayout.swift), moved out of the
reader without a change. The work was joined to the combined tree and keeps
the source guards of both sides.

The [running](design/app-local-light.png) and [stopped](design/app-local-stopped-dark.png)
captures were compared with the main window's [reading](design/app-reading-light.png)
and [retry](design/app-retry-dark.png) ones. Bar height, colors, page mark,
address type, offline label, notice line and filled button match. A 440 pt
window keeps the status, Stop and the full file name on two rows.

The first run found a layout fault. The header chose its taller form during
layout, one pass late, and clipped the file name after a resize. The window
now decides before layout, as the main window does. The page mark also moved
8 pt away from the window buttons.

On macOS 27.2.1 with Apple Silicon at `37bcbb5`, `make local-file-test`
passed in full in a package signed ad hoc, with the native window, hostile
page, worker probe and changed-worker checks. The recipe commands ran
directly under the shared Mac lock. This record and the two captures came
after that run. Full keyboard and VoiceOver use of this window has not been
checked by a person, and neither has the real open panel.

## Open File package

**2026-12-24 · Revisions 0.96-file.3 and 0.96-file.4 · M5 · A03, B12, J01–J03, S01–S04**

`make local-browser` packages the browser with File, Open File. The
[host files](implementation/shell.md#open-file) read one picked file once,
start the [page worker](#local-page-worker) through a new service and show
its frames in a separate window under a `file://` label. The ordinary
package keeps its single sandbox entitlement and has no menu item.

A new window keeps the page away from tabs, history, saved tabs and
bookmarks by construction. The cost is no Back, find or text selection.
The bar uses system colors and native controls beside the existing reader.
No chrome mockups were made, since the [M7 study](decisions/191-reader-chrome.md)
owns that design.

The [source guard](../tests/single-engine.sh) now allows one named file to
hold the grant, one named file to hold the chooser and one recipe to select
them. Any other use fails. The existing entitlement checks are unchanged.

On macOS 27.2.1 with Apple Silicon, worker input tree `41ad196f` passed
these [native checks](verification/shell.md#open-file-package) in a package
signed ad hoc:

- Exact grants on three roles, two code pins and VM linkage in the worker only.
- Host refusal of an unpicked sibling, a synthetic profile and loopback. One
  read, then refusal of a second. Links, a FIFO, a directory, size and
  encoding limits.
- The menu as the only route to the chooser, clicks, typing, six hostile
  pages, Stop in 58 ms during native work and recovery with the file gone.
- No page text or name in the app's container.
- A probe in the worker's exact place refused a synthetic sibling, a
  synthetic profile, the test app's container and loopback. The same probe
  reached the synthetic targets and loopback without a sandbox.

On Linux x86-64 the same tree passed eight page and 14 hostile tests in
debug and release.

**A crash found and fixed.** The next run, at a load average near 60, ended
the whole test app with an uncaught exception. A page can end just before
its next operation reaches the pipe, and a closed `FileHandle` raises when
asked for its descriptor. A five-line program reproduced that exception on
the same Mac. The pipe now checks for closure on its own queue first.

Three checks were too weak or wrong. One page built 45 MB of text inside a
100 ms task and failed on a busy host. It now builds 12 MB and hangs in the
same native search. The trace check read the person's global preferences and
now reads only the app's own. A second click could satisfy the timer check,
so timers now have a page that receives no input.

**Final Mac run.** At `c4d73eb` the complete native suite passed at a load
average below four. It added the closed pipe regression, timers on a page
without input, and an unconfined worker that refused itself against an empty
synthetic folder. A changed worker was refused twice. The host turned the
command off for a broken service seal, and the service refused a worker
outside its own pin. Stop reaped a hung worker in 13 ms.

**Open.** Nobody has used the real open panel, since only a person can
answer it. The [steps](verification/shell.md#open-file-package) take one
file. Signing was ad hoc, which proves matching code but no publisher.

## Local page worker

**2026-12-23 · Revision 0.96-file.2 · M5 · J01–J03, S01–S03**

The [VM reservation](decisions/224-vm-queue.md) moved from its study into
the [script crate](implementation/script.md#local-page-worker) and now
builds one extra executable. The ordinary worker, reader and shared
Cargo inputs keep the published wrapper. The lockfile gains one edge from
script to the existing libc package, used only by the new feature.

An ordinary script error is counted and the page continues. Stopping at the
first error, as the document study does, would blank many real pages. A
limit still ends the run and publishes nothing from that task.

On Linux x86-64 with Rust 1.88.0, input tree `b32b4409` passed the
[worker checks](verification/script.md#local-page-worker) in release. That
is eight page tests and 14 hostile tests, with strict Clippy on both
builds. The shipping build exited 20 without output, as it must without a
sandbox. Both overlay studies first failed because a reformatted line had
moved away from their patch anchor. With the anchor updated the
reservation study and the ordinary script tests passed in full. The
document study passed its five supervisor tests and six of seven worker
tests in debug. One timer case met the 100 ms task deadline before the
timer limit, on a host with a load average near nine. A later alternating
run of that case gave 60 of 60 correct exits on both trees, with equal
medians of 12 and 9 ms. The full study then passed in both profiles.

Two early test expectations were wrong and were corrected before this
record. The existing color setter rejects a style with other declarations,
and the depth limit throws an ordinary error instead of ending the run.
No Mac result yet. Nothing in the app can start this worker.

## Local file

**2026-12-23 · Revision 0.96-file.1 · M5 · A03, B12, J01–J03, S01–S04**

Ayan approved a read-only grant for one local HTML file that he picks.
[ADR 235](decisions/235-local-file.md) records its extent and the threat
review before any code. The worker gets its own sandbox through a
service, because a direct child would inherit the host's container and
profile. The grant uses a separate entitlement file and package, so the
ordinary reader and every existing recipe stay as they were. The cost is
a second package to build. No code, permission or package has changed yet.

## M04 issuer and trial runbook

**2026-12-24 · Revision 0.98-m04.1 · M4 · F03, S03–S04**

Ayan approved M04's revocation list in place of M03's.
[ADR 241](decisions/241-issuer-m04.md) pins that certificate, replaces M03 in
the maintenance tool and names the only two issuers the browser's bundle may
open for. Replacing M03 was chosen over allowing both, so no unused source
stays approved. The [trial runbook](trial-day.md) stops before step 1 today.

One TLS handshake from the Mac supplied the public certificates, with no HTTP
request, and its temporary folder was deleted. The pinned Root CA 3 verified
M04 in OpenSSL and ring. The leaf seen there passed our name, path, key,
validity and extension rules in a temporary test and is not committed. No
CRL, list or page was fetched. The bundle and `APPROVED` stay `None`.

Three problems now block the trial besides the missing build. The policy page
that answered 403 blocks every batch. The tool discards the schema that a
person must review. The root's list may be older than our 24-hour limit.

On Linux all 59 maintenance tests passed with and without Python optimization,
three of them new. All 145 TLS tests passed in debug and release, two of them
new. The runbook's certificate and deadline commands matched their expected
output against saved and synthetic input, after the first version of the
certificate split lost its files and was fixed. On the Mac only the record
check ran. It showed no snapshots and the daily limit clear. No batch, signed
build, Mac test suite or workspace suite was run.

## Flex, Field Notes and one-page evidence

**2026-12-24 · Revision 0.99 · M4, M6, M7 · X1, D01, B01–B05, F03, R05–R09, S03**

Join flex alignment, sizing, columns and wrapping, the [Field Notes window](decisions/234-field-notes-app.md)
Ayan chose on 2026-12-23, and the unused [one-page evidence bundle](decisions/240-trial-evidence.md).
Register the flex cases for [997 local observations](../tests/compat/README.md).
The [paint pauses](decisions/071-paint-checkpoint.md) moved to 6,325,000.

The previous batch passed both full suites at `fcd99fb` and is on main:
1,422 Linux tests and 1,429 on Apple Silicon, none ignored. At `6aaa276`
this batch passed 1,504 on Linux. Its Mac results follow separately.

Mac work now takes turns. An overlap of three helpers and the full suite
drove the owner's Mac to a load near 60 during a call, so that suite was
stopped and recorded as unrun. Heavy jobs share one lock, run at low
priority with two build jobs and wait while a call is active.

## Signed checks for Field Notes

**2026-12-24 · Revision 0.96-notes.6 · M7 · D01, S01**

On the Mac at `1934fb9`, the ad hoc signed page suite and signed host suite
passed with the new window. They reused fixed bundle names, and the set of
test containers under those names was the same before and after.

The packaged renderer suite failed at that commit. Its
[tab diagnostic](../crates/platform-macos/Renderer/PackagedTab.swift) opens
a tab with New Tab and then expects the home address after Stop, but a new
tab now shows the start page with an empty address. The successful open
case had already drawn the isolated page. The diagnostic now asks for a
document tab. Its assertions are unchanged.

At `30a1c6e` the corrected packaged suite passed, including Stop, close,
recovery and the four mismatched pins. The native self-test passed again,
and the test containers were still unchanged.

## Field Notes menus and settings

**2026-12-24 · Revision 0.96-notes.5 · M7 · D01, B01–B05, B10, P03–P04**

[Settings](../crates/platform-macos/SettingsRows.swift) opens with ⌘, or
from the foot of the rail. It is the Library sheet showing only Record
history, Allow saving tabs and their reset, with the same store revisions
and reviews. Private windows have no Settings. The address bookmark fills
when that exact page is saved and then opens its rename review. The menu
bar gains View, Settings, Stop and the Library sections. The
[page menu](../crates/platform-macos/MoreMenu.swift) repeats existing
commands with their shortcuts and has none of its own.

[Settings checks](../crates/platform-macos/SettingsChecks.swift) change
and cancel preferences in a temporary store, compare both menus, require
one owner per shortcut and open each rail section. The first Settings
capture put the reset above the switches, unlike its mockup. It is now the
last row.

Ten reviewed captures are in `docs/design`:
[reading](design/app-reading-light.png), [start](design/app-start-light.png),
[crowded tabs](design/app-crowded-light.png), [compact drawer](design/app-drawer-dark.png),
[private window](design/app-private-dark.png), [long draft](design/app-address-light.png),
[Find](design/app-find-light.png), [retry](design/app-retry-dark.png),
[Library](design/app-library-dark.png) and [Settings](design/app-settings-light.png).
They are quantized to 256 colors. The window buttons are gray because no
test window became key.

On the Mac the native self-test, navigation suite with fixture replies,
reader action shell and offscreen desktop rehearsal passed. The visible
desktop run, VoiceOver itself, full screen, the drawer animation, native
menu tracking and a second display were not run, so D1 stays open.

## Field Notes Library and notices

**2026-12-23 · Revision 0.96-notes.4 · M7 · D01, B04–B05, B08–B10, P03–P04**

The [Library sheet](../crates/platform-macos/LibraryView.swift), Find and
the [trusted notice](../crates/platform-macos/ReaderNotice.swift) now use
the Field Notes surfaces. Every prompt, revision check, stale-row refusal
and shortcut is the same code as before. Each saved page shows its number,
a name and its complete address. Short confirmations fit their contents,
and destructive ones use the warning color with the action's own words. An
empty section says so where its rows would be.

[Notice checks](../crates/platform-macos/NoticeChecks.swift) cover Stop in
place of Reload, a late delivery after Stop, a refused address together
with Find and, in the probe build, a transport failure with Retry. No
trusted line overlaps the page at 1,052 or 440 pt.

Corrected after comparing captures with the mockups: rows ended 8 pt before
the fields above them, confirmations left most of a sheet empty, and an
empty list had only a caption at the bottom. The native self-test and the
navigation suite with fixture replies passed in debug builds on the Mac.

## Compact and private window states

**2026-12-23 · Revision 0.96-notes.3 · M7 · D01, B01–B05, P01–P02**

[Window state checks](../crates/platform-macos/WindowStateChecks.swift)
run private windows at 1,052 × 781, 440 × 744 and 440 × 300 pt. No Library
control, bookmark, reopen action or menu entry is offered. The status text
stays whole and clear of the address. The rail says in the Library's place
that a private window keeps nothing.

A 270-character committed address keeps its scheme and host visible at both
widths. Editing selects all of it, changes the mark to a pencil and thickens
the edge. Escape restores the committed style. The checks also compute
contrast for 13 text pairs and the focus edge in standard and increased
contrast, light and dark: at least 4.5:1 for text and 3:1 for the edge.

Reviewed the captures against the mockups. The only difference corrected
was the missing pencil while editing. The native self-test passed in a
debug build on the Mac with every window offscreen. VoiceOver itself and
the system Increase Contrast switch were not turned on.

## Field Notes start page

**2026-12-23 · Revision 0.96-notes.2 · M7 · D01, B01–B05**

New tabs and windows open on the [start page](../crates/platform-macos/StartPage.swift)
with focus in an empty address field. [ADR 234](decisions/234-field-notes-app.md#start-page)
explains why it covers the tab's own home document instead of creating a
second reader. Stillwater, since removed, is
now drawn from path data, so no image file ships and dark mode has its own
evening palette.

[Start page checks](../crates/platform-macos/StartPageChecks.swift) cover
the empty address, unavailable document actions, spoken order, arrow keys,
commit, a retired chapter row, the already committed first chapter, reopen,
a refused address, a background commit and three 44 pt rows down to
440 × 300 pt. The first run dismissed the page on its first frame, which
the existing shell check caught. Three existing cases now ask for a
document tab or expect the title New Tab. Their address, draft and overflow
assertions are otherwise unchanged. The native self-test passed in a debug
build on the Mac, with every window offscreen.

## Field Notes rail and address row

**2026-12-23 · Revision 0.96-notes.1 · M7 · D01, B01–B05**

The owner chose Field Notes at 2:08 PM ET. [ADR 234](decisions/234-field-notes-app.md)
moves it into the app. Sixteen mockups of the states the study never
covered came first, in light and dark: crowded tabs, the compact drawer,
private and minimum windows, a long draft, failure with Find, Library and
Settings. The [rail](../crates/platform-macos/TabRail.swift) replaces the
tab strip and the [address row](../crates/platform-macos/Toolbar.swift)
replaces the toolbar. They land together because the old toolbar could not
fit 440 pt beside the native window buttons.

[Chrome checks](../crates/platform-macos/ChromeChecks.swift) cover native
buttons free of browser controls at two sizes, clicks through the hidden
title bar, 16 tabs, selection, closing, the drawer, focus and Escape.
Two existing checks changed with the design. The overflow check reads the
rail instead of the strip. The spoken order now lists the rail first at
1,052 pt and the tab count first at 440 pt. The signed diagnostics widen
their window by the rail so the raster stays 1,024 pt wide. No assertion
about addresses, drafts, history or stale actions changed.

On the Mac with Rust 1.88.0, the native self-test, the reader action shell
and the navigation suite with fixture replies passed in debug builds. All
windows stayed offscreen.

## Candidate first page

**2026-12-24 · Revision 0.98-page.1 · M4 · F03, S03–S04**

[Three Amazon hosts](first-load.md#candidate-first-page) were checked for
certificates and headers only, as Ayan allowed. Amazon's Root CA 3 test
page fits the size, TLS and content limits. Its issuer is M04 instead of
the approved M03, so it waits for his decision. A page from Amazon's own
test set was preferred to a public site because it is small, static and
exists to be opened by an unfamiliar client. No page was opened in this
browser, no list was fetched and no gate changed.

## CT list and trial evidence

**2026-12-24 · Revision 0.98-logset.1 · M4 · F03, S03–S04**

[ADR 240](decisions/240-trial-evidence.md) adds the offline parts of items
9 to 11 of the [first load list](first-load.md). A strict reader turns a
synthetic CT list into the verifier's log set. A compiled bundle for one page
rechecks the list, both CRLs and the clock before each lookup and again on
each certificate. The bundle is empty and no recipe builds it. No data was
fetched and no permission, dependency or gate changed.

Fields outside a fixed table refuse the list. That table was **not compared
with Apple's schema**, because the repository has no copy and this work was
offline. A mismatch would refuse a real list, never admit one. Compare them
when the schema is next fetched for review.

The bundle needs a feature and a compiler flag, like the network child. A
feature alone was rejected because another package could turn it on. The
checks keep no result between calls, which costs repeated parsing and was
chosen so that no answer can outlive its evidence.

On Linux x86-64 with Rust 1.88.0 all 143 TLS tests passed in debug and
release, 51 of them new. All 95 broker tests passed in both, six of them new.
Both crates passed again with the switches on. Each switch alone left the
ordinary test passing. In disposable copies, adding a marker value or a trust
source to an ordinary build failed with E0004, and the guard refused a
recipe, a default feature and a filled bundle. The child built with every
switch exited before claiming sockets, and a trace showed no network calls.
The release library contains none of the reader's field names.

Two new tests first failed on their own fixtures. One list was shorter than
the 64 KiB it meant to exceed. The other expected the path rule to refuse a
foreign root, but webpki refused its CRL signature first, so the rule is now
also checked alone. The workspace suites, Mac harnesses, signed builds and
the cost with real list sizes were not run or measured.

## Flex size limits

**2026-12-24 · Revision 0.95-flex.5 · M6 · X1, R05–R09, S03, V01–V04**

Rebase flex onto box limits, text spacing and table spans at `4beef5a`
and [join the limits](decisions/232-flex-layout.md#size-limits) to every
flexible step. The specified freeze loop replaces the sorted shrink.
Limits also bound stretched sizes, column widths and heights, line breaks
and automatic container heights. Split declaration routing into its own
module. The flex entries below record counts from before the rebase.

All 99 [authored fragments](../tests/compat/flex_layout.md) match,
including 26 that combine limits with growth, shrinking, bases, wrapping
and gaps. All 72 box limit pairs and 500 generated shrink rows still
pass. Release passed 544 engine library tests and 195 integration tests.
Debug passed the same library tests and 77 flex, limit, table, sizing,
text and pinned vector tests. Sixty release guest tests passed. Strict
scoped Clippy, formatting and the single-engine guard passed.

Layout and paint allocations match `4beef5a` on five documents. Guest
fuel, which includes parsing and paint, moved as follows.

| Document | `4beef5a` | Flex | Change |
| --- | ---: | ---: | ---: |
| One empty paragraph | 6,167,783 | 6,112,506 | -0.9% |
| Paint fixture | 6,911,628 | 6,810,444 | -1.5% |
| 300 paragraphs | 44,468,797 | 45,469,161 | +2.2% |
| 300 grid items | 34,940,759 | 35,520,380 | +1.7% |
| 300 default flex items | 41,210,100 | 43,310,564 | +5.1% |

Ordinary paragraphs take no new branch in layout. Shared helpers moved
in and out of line between the two builds, which is a likely but
unproven cause. Padding the binary did not move fuel. Marking the flex
entry points out of line changed nothing and was dropped. The same two
fixed [paint pauses](decisions/071-paint-checkpoint.md) fail on
`4beef5a` and here. Their offsets are unchanged.

No Mac run, signed build, live load, workspace suite or gate change.

## Flex wrapping

**2026-12-23 · Revision 0.95-flex.4 · M6 · X1, R05–R09, S03, V01–V04**

Add flex-wrap, flex-flow and align-content. [Rows break](decisions/232-flex-layout.md#wrapping)
before formatting and each line sizes, justifies and aligns on its own.
Wrap-reverse stacks lines from the bottom while text, links, paint and
hits keep source order. Columns stay on one line.

All 73 [authored fragments](../tests/compat/flex_layout.md) match. The
unmodified engine at `6cc221a` matched 8. One fragment first failed at
40.40 px instead of 40. A line height shorter than its font puts the
baseline below the item, and that negative descent had been clamped to
zero since 0.95-flex.1. Both extents are now signed.

In debug and release, 535 engine library tests, 10 matrix controls, 12
box sizing and mixed layout tests and 9 pinned vector tests passed. In
the release guest, 28 flex, grid, mixed, table, box sizing and image
admission tests and 18 position, float, form, page, overflow and sticky
tests passed. Strict scoped Clippy, formatting, documentation and the
single-engine guard passed.

Both fixed [paint pauses](decisions/071-paint-checkpoint.md) fail. The
base passes them with 230 then 25,280 pixels. Their offsets are unchanged
and need review. The same fixture takes 6,886,983 fuel instead of
6,784,169. Ordinary pages also cost more, at 300 paragraphs 44,172,129
instead of 42,185,937 and at 300 grid items 35,893,603 instead of
32,183,916. Inert padding moved these totals by less than 0.02%, so
binary layout does not explain them. The cause is still open.

Computed, declaration and specified styles remain 232, 176 and 568
bytes. An element that already carries effects gains one eight-byte
pointer in its heap extension. No Mac run, signed build, live load,
workspace suite or change to any gate.

## Flex directions

**2026-12-23 · Revision 0.95-flex.3 · M6 · X1, R05–R09, S03, V01–V04**

Add column, row-reverse and column-reverse. [Columns](decisions/232-flex-layout.md#columns)
reuse the line function on heights measured in one formatting pass.
Reversal subtracts from the far edge while visiting items in source
order. Text runs, link indices, paint and hits therefore keep source
order in both reversals.

All 56 [authored fragments](../tests/compat/flex_layout.md) match. A new
control first failed because a checkbox with `flex: 1` in a column
collapsed to its borders. Controls now report their face as content.
In debug and release, 534 engine library tests, 12 box sizing and mixed
layout tests and 9 pinned vector tests passed. Two hundred fifty nested
columns measure one word twice, once per pass. Guest replies, pixels
and hits match under all style masks, including an overlapped reversal.

Children do not see a flexed column height, so nested vertical centering
inside a grown item stays open. No Mac run, signed build, live load or
change to any gate.

## Flexible lengths

**2026-12-23 · Revision 0.95-flex.2 · M6 · X1, R05–R09, S03, V01–V04**

Add flex-grow, flex-shrink, flex-basis and the flex shorthand to the
offline row. One [line function](decisions/232-flex-layout.md#flexible-lengths)
takes a base, a minimum, a maximum and both factors. The maximum is
infinite until size limits join it. It replaces the sorted default
shrink with at most 64 linear passes.

All 37 [authored fragments](../tests/compat/flex_layout.md) match. In debug
and release, 533 engine library tests, 12 box sizing and mixed layout
tests and 9 pinned vector tests passed, including every earlier shrink
position. Guest replies, pixels and hits match under all style masks.

Percentage heights inside a grown item and overflow on flex items stay
open. No Mac run, signed build, live load or change to any gate.

## Flex gaps and alignment

**2026-12-23 · Revision 0.95-flex.1 · M6 · X1, R05–R09, S03, V01–V04**

[ADR 232](decisions/232-flex-layout.md) adds gaps, justify-content,
align-items and align-self to the single flex row, with automatic cross
margins, and applies the row gap to implicit grid rows. Rare values use
one optional pointer in the existing extended style. A row whose items
all stretch keeps the previous placement path. Any other row formats
each item once in its own scene and appends them in source order.

The [authored matrix](../tests/compat/flex_layout.md) compares 20
fragments with block documents that spell out each rectangle. All 20
match in scene, pixels and hits. In debug, 529 engine library tests, 12
mixed layout and box sizing tests, 9 pinned vector tests and the new
controls passed. The [guest](../crates/isolator/tests/flex_layout.rs)
matched native replies and literal pixels under all four style masks.
No Mac run, signed build, live load or change to any gate.

Leave static positions of absolutely positioned children, grid item
alignment and safe or unsafe overflow open. Flexible factors come next.

## Box, text, table and trust evidence

**2026-12-24 · Revision 0.97 · M4, M5, M6 · X1, A03, F03, J01–J03, R05–R09, S01–S04**

Join font cascade storage, positioned glyphs, the pinned shaper, the
offline document study, box limits, text spacing, table spans, CT list
check time, embedded timestamp verification and the proposed worker
contract. Register the three new CSS groups, for
[898 local observations](../tests/compat/README.md).

Box limits and collapsed borders met in table sizing. A limit measured
around the declared border would subtract it twice, so tables now use
the collapsed frame and cells use [their half of the shared line](../crates/engine/src/css/limits.rs).
[Two controls](../crates/engine/tests/table_borders/limits.rs) compare
hand-computed cell edges and limited tables with explicit sizes.

Both paint pauses missed on the combined guest and lay outside the
diagnostic range. The [calibration record](decisions/071-paint-checkpoint.md)
explains the wide scan and the new point of 6,427,000 units. On Linux v2
then counted 16,000 and 48,640 pixels. Limits, the second slice and the
pixel checks are unchanged. Flex alignment is still separate.

Ayan answered the [first load questions](first-load.md#questions-for-ayan)
on 2026-12-23. The [checklist](first-load.md) records each answer. Public
loading stays off, and the final go for one page and one build is still
asked separately on the day.

Signed studies had used a random bundle name on every run, which left
665 sandbox containers in the owner's Library. They now use
[fixed names](verification.md#effects-on-the-mac). With his separate
approval, 635 randomly named ones were removed on 2026-12-24 after a dry
run. Links were deleted as links, and all 668 recorded targets, nine of
them already absent, were unchanged afterwards. The other 30 stay.

At `85d3ec7` two clean Apple Silicon builds agreed on the [remapped guest](decisions/139-apple-inputs.md)
with the 66 other rows unchanged, and the [signed composition](decisions/140-signed-evidence.md)
passed. Their logs differ only in unit test duration. An earlier Linux
suite run at `d3324ed` failed once in the script supervisor, where the
100 ms deadline fired before the job limit on a loaded machine. The
script package was unchanged. It now waits for idle CPU and runs once,
with the same limits and assertions.

## Collapsed borders

**2026-12-23 · Revision 0.95-table.4 · M6 · X1, R05–R09, S03, V01–V02**

Before the change 7 of 18 [authored cases](../tests/compat/table_spans.md#collapsed-borders)
matched and three of the five controls failed. The caption control
passed because one cell looks the same either way. The first budget
control passed too, so its borders were changed until the two modes gave
different heights. [ADR 233](decisions/233-table-spans.md#collapsed-borders)
adds shared borders. All cases and controls now pass on Linux x86-64 with
Rust 1.88.0 in debug and release.

The [guest controls](../crates/isolator/tests/table_spans.rs) matched
native bytes. A lattice that uses all 65,536 slots finished within the
fixed fuel, the next size kept separate borders and a replay recovered.
One new guest fixture first failed because its reference blocks had the
wrong height. The reference was corrected by hand and the engine was not
changed for it.

The [allocation example](../crates/engine/examples/viewport-alloc/main.rs)
printed identical layout and paint counts to `099e3ef` for index,
guide, color, 1,000 and 10,000 nodes. It does not cover the style pass.

In release, the same two [paint checkpoints](decisions/071-paint-checkpoint.md)
that failed after [positioned glyphs](#positioned-rtl-glyphs) failed on
this guest too. The other five library tests passed. No sample offset
was searched for or changed.

No dependency, permission, UI or gate change.

## Border spacing

**2026-12-23 · Revision 0.95-table.3 · M6 · X1, R05–R09, V01–V02**

Before the change 2 of 16 [authored cases](../tests/compat/table_spans.md#border-spacing)
matched. Five of the first six controls failed. The sixth only bounds
extreme values. [ADR 233](decisions/233-table-spans.md#separated-borders)
adds inherited `border-spacing`. Every case and control now passes on
Linux x86-64 with Rust 1.88.0 in debug and release, and the guest
matches native bytes.

`Computed` keeps its size and pages without the property allocate no more
than before. Elements that already carry effects have one more pointer in
their extension. No gate or limit change.

## Cell alignment

**2026-12-23 · Revision 0.95-table.2 · M6 · X1, R05–R09, V01–V02**

Before the change 4 of 20 [authored cases](../tests/compat/table_spans.md#cell-alignment)
matched and all four controls failed. [ADR 233](decisions/233-table-spans.md#cell-alignment)
adds four `vertical-align` values for cells. They now pass on Linux
x86-64 with Rust 1.88.0 in debug and release. Undeclared cells keep
the top placement that earlier fixtures and evidence use. This differs
from the CSS initial value and is the one open choice in this step.

Style storage keeps its size. Only tables that declare an alignment
separate a cell's targets. The [guest control](../crates/isolator/tests/table_spans.rs)
matched native bytes and explicit blocks. No gate or limit change.

## Table spans

**2026-12-23 · Revision 0.95-table.1 · M6 · X1, R05–R09, S03, V01–V02**

On Linux x86-64 with Rust 1.88.0 from `099e3ef`, 7 of 24 authored cases
matched before the change and all ten controls failed. [ADR 233](decisions/233-table-spans.md)
adds sparse placement, the shared slot budget, column and row growth and
layered paint for tables with a row span. All 24 cases and ten controls
then passed, along with the 225 existing styled layout tests. Tables without a row span keep
their previous item order, and pages without tables do no new work.

The [guest controls](../crates/isolator/tests/table_spans.rs) matched
native bytes, including 40 tables that together ask for six times the
slot budget. No limit, dependency, permission, UI or gate change. The
workspace suites and an Apple Silicon run remain with the integration.

## Embedded timestamp verification

**2026-12-23 · Revision 0.96-sct.1 · M4 · F03, S03–S04**

[ADR 239](decisions/239-sct-verifier.md) adds signature, log and count
checks for embedded certificate timestamps to the TLS crate, after webpki.
Production still supplies no log set and refuses every public session. The
type that marks a log set as verified has no values outside unit tests. A
control that gave it one stopped the ordinary build with E0004.

Ignoring an invalid timestamp follows the [count model](decisions/113-ct-model.md).
Refusing the leaf instead would be stricter, but one retired log would then
block a site with enough good ones. Fixtures live inside the TLS crate since
the Mac harnesses copy only that crate. The cost is a second copy of three
public keys, which the reference runner compares byte for byte.

On Linux x86-64 with Rust 1.88.0, ten of the 20 verifier tests first failed against
a rebuild step that refused every leaf. With the real one, all 92 TLS tests
passed in debug and release. That is 64 unit tests, 21 of them new, and
28 existing integration tests. Strict TLS Clippy passed in both profiles.
All 97 transport and broker tests passed in debug. The release certificate tests made
no network calls. The [OpenSSL reference](verification/network.md#historical-ct-reference)
verified three historical and two synthetic timestamps with its expected refusals.

[The first load list](first-load.md) orders 30 items from here to one live
page and states nine questions for Ayan. It changes no approval.

The workspace suites, Mac harnesses, signed builds and timing were not run.
No real log set or live certificate was used. No dependency, permission or
gate change.

## CT list check time

**2026-12-23 · Revision 0.96-ct.2 · M4 · F03, S03–S04**

At 14:25 ET Ayan chose to count the CT list's age from our own verified
fetch and to read Apple's policy from its GitHub repository.
[ADR 238](decisions/238-ct-freshness.md) defines both, the residual risk
and the reviewer's record. It replaces the publication intervals, so the
old diagnostic and its interval tests were removed with that rule. Cases
that still apply moved to the new review and restart tests.

Defining a verified connection exposed two weak points. The tool trusted
Homebrew's root bundle, which the user account can write. On the Mac it
also held a Norton root that Apple's bundle lacks. The tool now uses only
Apple's bundle. It also accepted a body with no length or chunk framing,
where a cut connection looks complete. That is now refused.

A Mac check found Norton's network extension active. Whether it intercepts
these hosts was not tested. If it does, the fetch will now fail closed.

On Linux with Python 3.12.3 all 56 offline tests passed with and without
Python optimization, and a trace recorded no network system calls. The
Mac loaded all 123 certificates from its system bundle with the same steps.
The full suite was not run there. No list or CRL was requested. Public
documentation was the only network read. `APPROVED` stays `None` and
public admission stays closed.

## Worker contract study

**2026-12-23 · Revision 0.96-contract.1 · M4, M5 · A03, N01–N02, S01–S04**

[ADR 236](decisions/236-worker-contract.md) proposes that the parent confirm
a held worker's running image before releasing any page bytes. It compares
that with kernel launch binding and with a managed service. The record is
Proposed. No production launch path, permission or gate changed.

On macOS 27.2.1 arm64 the [signed synthetic study](verification.md#worker-contract-study)
passed three times in debug and twice in release, with 15 launch cases, three
file swaps, caller and parent loss, a 64-launch storm and a full PID wrap
in each. The contract added a median 0.68–0.77 ms per worker over 4,500
pairs. Two results shape the proposal. Replacing the file
under an approved running worker is also refused. A worker whose parent
dies runs until its own alarm unless it watches the pipe, and its status
and usage are lost either way.

**Salvaged broker check.** The unfinished signed Rust owner test from
`6b17fe6` was reviewed and [ported](verification/network.md#signed-rust-broker-owner).
On the current code it failed twice at the refusal of document 5. After an
exchange whose child cleanup failed, a second tab could still open until
the first requested release. The service now closes admission before
sending that reply. The check then passed twice per profile, and the
packaged broker and bound broker suites passed. The bound study's owner
reports its cleanup result through the same callback. The abandoned
Rust-to-Swift terminal observation was dropped because checked release
already requires our SIGKILL or exit zero, with usage. Its unit tests
targeted a function that was never written. Number 152 stays unused.

The first draft consumed the early output it was checking for. It was
changed to poll before the first Mac run. Real renderer and
broker workloads, other macOS versions, access denials from an unapproved
image and the workspace-wide suites were not run. Next is the
[owner decision](decisions/236-worker-contract.md#the-question-ayan-answered).

## Text spacing and case

**2026-12-23 · Revision 0.95-spacing.1 · M6 · X1, R05–R09, B04–B05, S03, V01–V04**

[ADR 231](decisions/231-text-spacing.md) adds letter-spacing, word-spacing,
text-transform and text-indent. Runs keep source characters. One small
effect derives the rendered text, advance and prefix for layout, paint
and the reader bridge. Mapping scalars in order makes an offset table
unnecessary, at the cost of remapping when a case-mapped run is measured.
Spacing follows kerning. Trailing letter spacing remains at line ends,
unlike the CSS Text recommendation, so adjacent runs stay additive.
Bidirectional text, calculations, variables and locale rules are absent.

On Linux x86-64 with Rust 1.88.0 at `40fff81`, 45 of the 48
[authored pairs](../tests/compat/text_spacing.md) failed before the
change. All 48 and seven controls passed in debug and release. Three
controls first failed on wrong expected values in the tests: a fitting
40 px line, an unplanned wrap and ink outside the sampled view. The
first engine version also exceeded the span and suspended-line budgets
by eight bytes each. A one-based link index restored both ceilings.

In each profile the [scoped checks](verification/rendering.md#text-spacing)
passed 662 engine tests, including the 592 pinned observations, and
the three new guest tests with the existing overflow-wrap ones. Release
also passed the alignment, form and bundled face guests. The browser and
protocol packages passed 171 debug tests. Strict scoped Clippy, formatting,
documentation, the single-engine guard and staged whitespace passed.

Both profiles failed the same two [paint checkpoints](decisions/071-paint-checkpoint.md)
with `Output`. On the final guest the release diagnostic suggested
6,293,000 fuel for both, at 35,840 then 68,480 pixels for v2 and
37,120 then 69,760 for v4. The offsets are unchanged. Repeat on the
combined guest before choosing new ones. Debug guest tests and the
browser and protocol packages last ran before the final edits, which
only changed debug formatting.

Against `40fff81`, [short line](../benchmarks/short-layout.md) scenes and
frames were byte-identical on all 11 pages at two widths. Layout made the
same number of allocation requests. Each run grew by one pointer, which
raised requested bytes by 0.0001–1.8%. The unmodified script stops on
any byte difference, so the same probes were run directly. Repeated
[cascade](../benchmarks/cascade.md) captures requested identical bytes
except 400 more on the theme page, at equal call counts. Its paired
median changes ranged from −7.9 to 9.7% on a shared machine at load
5–6. Only the first narrow index row exceeded its own deviation, at
2.6 ± 1.3%. Most rows leaned slower, so these captures cannot exclude
a small cascade cost.
The first cascade attempt stopped on a debug dump that showed the new
absent field. Dumps now omit it.

No full workspace suite, signed build, Mac run or live loading.
Registration in the serial isolation run and the local corpus total
remain for integration.

## CT publication statement search

**2026-12-23 · Revision 0.96-ct.1 · M4 · F03, S03–S04**

Ayan approved a search beyond the fixed sources at 14:04 ET.
[ADR 237](decisions/237-ct-statement.md) records eight candidates. None
is an Apple-authenticated statement of the exact list's SHA-256 and
publication time. The closest is Apple's asset catalog. It names a
version, a SHA-1 for a converted archive and an undocumented posted day.

A third party reports that list version 525 was last modified on
2026-10-15. Our first batch saw the same version on 2026-12-22. If the
report is right, the seven-day limit refuses that revision regardless of
authentication. The next batch would need a newer revision to pass it.

Read-only checks on macOS 27.2.1 found two matching converted lists and
no copy of the JSON in the inspected bundle and asset directories. No list,
CRL, asset or catalog was requested. The asset signatures and manifests
were not decoded, and Last-Modified was not checked against Apple. No
code, target, permission or gate change. `APPROVED` stays `None`.

## Box limits

**2026-12-23 · Revision 0.95-limits.1 · M6 · X1, R05–R09, S03, V01–V04**

[ADR 230](decisions/230-box-limits.md) adds min-width, max-width,
min-height and max-height to the existing layout modes. On `40fff81`,
the [72 authored pairs](../tests/compat/box_limits.md) gave 8 passes and
64 failures on Linux debug.

Image width and height attributes moved from a layout fallback into the
cascade, because height:auto could not release them and a limited image
lost its ratio. A percentage image height without a definite basis now
stays auto instead of using the attribute. Limits sit in the optional
effects allocation, since inline fields would widen every style entry.

On x86-64 Linux with Rust 1.88.0, all 72 pairs and all 663 engine tests
passed in debug and release. No existing expectation changed. All 57
tests in 18 rebuilt guest suites passed, three of them
[new](../crates/isolator/tests/box_limits.rs).

Both fixed [paint checkpoints](decisions/071-paint-checkpoint.md) failed
against the rebuilt guest, with five other library tests passing. Their
diagnostic found partial frames at 6,305,000 fuel in both modes, with
counts 21 then 7,360 on v2 and 37 then 8,640 on v4. The samples remain
unchanged and need separate review.

[Style allocations](../benchmarks/cascade.md) matched the base on seven
of eight documents at both widths. The theme document declares a
max-width and needed four more calls and 1,146 more bytes. Style timing,
layout allocations, workspace suites and Mac checks were not run.

## Offline document study

**2026-12-23 · Revision 0.95-document.1 · M5 · A03, J01–J03, S01–S03, R08, V01**

[ADR 228](decisions/228-offline-document.md) sends one synthetic page
to a disposable worker and requires one exact frame. The app, ordinary
worker and renderer sources are unchanged.

Reviewing [ADR 224](decisions/224-vm-queue.md#refusal-review) first
found two defects in the overlay. All three new cases failed on the
original at `dda7541`. Two set a marker 20,000 loop turns after entry
1,001 was refused. The third lost a promise reaction to a full heap and
returned success. The queue itself never passed 1,000. The overlay now
interrupts the script and reports Jobs or Heap. In the ordinary worker
two patterns queued 1,998 and 5,500 jobs without a guard refusal. That
remains an open limitation of [ADR 034](decisions/034-job-admission.md).

On Linux x86-64 with Rust 1.88.0, input tree `ef0943a8` passed the
[document study](verification/script.md#offline-document-study) in debug
and release. That is five supervisor tests once and seven worker tests
per profile, with strict scoped Clippy. The reservation study passed its
four script test binaries and strict Clippy in both profiles, with all
six queue samples at 1,000. An unpatched worker at `dda7541` exits 2
without output for a valid document packet.

An earlier concurrent run failed `queue-study` with the 100 ms task
deadline on a loaded host. The unasserted task is unidentified. Heap
filling now spans several tasks so it cannot consume the measured one,
and the runs above were serial. No limit or assertion was relaxed. The
study's first run also stopped at a path guard that rejected its own
archive. The guard now refuses any tree with `.git`.

The Mac path, signed sandbox checks and resident memory were not run or
measured. The workspace-wide suites were not run here. S1–S3 stay open.

## Pinned complex shaping

**2026-12-23 · Revision 0.95-shape.1 · M6 · R05–R09, S03**

[ADR 229](decisions/229-pinned-shaper.md) feeds positions from the locally
installed HarfBuzz to the [positioned glyph method](#positioned-rtl-glyphs).
Python loads the library in a separate opt-in test process, so neither
Cargo nor the renderer links it. The cost is a digest pin per host that
needs review after a system update.

On Linux x86-64 with Rust 1.88.0 and HarfBuzz 8.3.0 the
[comparison](verification/rendering.md#pinned-complex-shaping) passed in
both profiles. Four Hebrew runs matched their literal records, including
shared mark clusters, a substituted letter and a vertical mark offset.
Every malformed packet was refused without output. The masks at 24 and
48 px were identical in debug and release.

| Run | Output bytes | SHA-256 |
| --- | --- | --- |
| 0 | 4,997 | `71352716e36f0cee55715ba395781d38e4ff2590b242e0d36ab3938060d37f2d` |
| 1 | 5,961 | `89f4251aa1ca40145cd4e01fd52047f3081cfbd01ae9ea63d6a982b018c11e56` |
| 2 | 5,540 | `02229c229cb91628ae0ed927b7fe5e81aa010c7d65e77f489117f6d23444122d` |
| 3 | 10,353 | `74e14f793207cae30a21709707efb33e4e6baa212e9cf4df00c37f75a17a5b1e` |

The runner now links the engine from `CARGO_TARGET_DIR` when set. It
previously assumed `target` and could have linked a stale build. The
driver also refuses a wrong header and an unknown case number. The
Apple Silicon library pin has not been exercised by this run. No engine
source, dependency, page behavior, permission or gate change.

## Positioned RTL glyphs

**2026-12-23 · Revision 0.95-glyphs.1 · M6 · R07, S03, V01–V02**

On Linux x86-64 with Rust 1.88.0 from `dda7541`, the first test build
failed on the missing input type and method. [ADR 227](decisions/227-positioned-glyphs.md)
accepts a supplied horizontal run separately from Latin shaping.
Applying vertical offsets before scan conversion preserves fractional
mark placement without adding a phase to the painter cache key. The
cost is repeated decoding within this offline path. A bounded temporary
vector lets the engine reject the last invalid position before decoding
the first outline. The caller owns face matching and vertical advance
refusal.

The [focused checks](verification/rendering.md#positioned-rtl-glyphs)
separate component limits from intermediate pen and origin limits.
Ten positioned cases, 58 Latin font and paint tests and strict engine
Clippy passed in both profiles. The Hebrew cases use authored glyphs
on the pinned face. External shaper output is a separate check.

Both profiles failed the same two [paint checkpoints](decisions/071-paint-checkpoint.md)
with `Output` at the unchanged 6,301,000 fuel. The other two checkpoint
tests passed. No growing pair appeared within 80,000 units. All four
tests passed in both profiles on the unmodified `dda7541` guest. A disposable
host then ran both guests at 3,000-unit steps over a wider range.

| Guest | v2 fill, pixels | v4 fill, pixels | Whole request, v2 and v4 fuel |
| --- | --- | --- | --- |
| `dda7541` | 6,301,000: 34,880 then 67,520 | 6,301,000: 36,160 then 68,800 | 6,768,146 and 6,777,704 |
| This change | 6,436,000: 28,160 then 60,800 | 6,436,000: 29,760 then 62,400 | 6,904,153 and 6,913,711 |

Each request costs 136,007 more units, about 2%, and the fill moves
later by a similar amount. The fixture draws no text, so rasterizing
glyphs does not explain the difference. Its source was not isolated.
The native and guest page windows and bundled font frames still matched.
Leave the checkpoint constants and both failures open for the combined
guest. No Apple Silicon run, dependency, runner, page behavior, public
access, scripting, privacy or distribution change.

## Font cascade storage

**2026-12-23 · Revision 0.95-font-cost.1 · M6 · X1, R05–R09, F04, S03, V01–V04**

On Linux x86-64 with Rust 1.88.0 at `dda7541`, the first checks
measured an 88-byte inheritance entry, a new allocation for the
finished rule list and owned lowercase lookup names. The zero-width
and unresolved-container control already passed. [ADR 226](decisions/226-font-cascade-cost.md)
groups presence flags to get back to 72 bytes while keeping the
original four-slot request. Finalize rule bodies in place once all
aliases are known, retaining spare capacity through matching. Borrow
lowercase single-token names and keep registration keys owned. All
four focused checks passed after the change.

Compiler probes measured 72 bytes per ancestor at `784d6a5`, before
bundled faces, and 88 at `dda7541`. Review found no change in source
order, media selection or forward references. The width control now
also covers a percentage of a zero basis and passes on both trees.

The [paired comparison](verification/rendering.md#font-cascade-storage)
matched 180,243,611 bytes in each capture. Its [inputs](../benchmarks/results/font-cost-inputs.txt)
name the measured trees. [Allocation reports](../benchmarks/results/font-cost-alloc.txt)
were identical between captures. Calls and requested bytes per pass:

| Page | Width | Calls before → after | Bytes before → after |
| --- | --- | ---: | ---: |
| index | both | 14 → 14 | 20,216 → 20,008 |
| guide | both | 12 → 12 | 10,680 → 10,472 |
| color | both | 273 → 270 | 77,034 → 76,264 |
| 1000 | both | 42 → 41 | 283,662 → 283,518 |
| 10000 | both | 46 → 45 | 2,386,254 → 2,386,110 |
| 100000 | both | 49 → 48 | 19,219,918 → 19,219,774 |
| theme | 1024 | 5,417 → 5,414 | 1,886,979 → 1,882,130 |
| theme | 320 | 5,436 → 5,433 | 1,890,171 → 1,885,226 |
| classes | both | 563 → 562 | 329,281 → 329,041 |

Index and guide each save 208 bytes, matching 16 bytes over stack
capacities of one, four and eight. The savings are small, under
2% of requested bytes on guide.

Timing is inconclusive. The shared VM had a one-minute load of 5.8–6.4.
Below are median paired changes ± unscaled MAD in µs per pass over
20 pairs, with every sample in captures [A](../benchmarks/results/font-cost-a.txt)
and [B](../benchmarks/results/font-cost-b.txt). Negative favors the change.

| Page | A, 1024 | A, 320 | B, 1024 | B, 320 |
| --- | ---: | ---: | ---: | ---: |
| index | 0.10 ± 2.09 | 0.05 ± 4.55 | -0.90 ± 5.31 | -0.29 ± 2.18 |
| guide | -0.24 ± 0.56 | -0.05 ± 0.43 | 0.24 ± 1.35 | -0.16 ± 0.35 |
| color | -2.66 ± 4.11 | -1.86 ± 3.59 | -3.62 ± 4.18 | -2.60 ± 1.50 |
| 1000 | -3.79 ± 7.15 | -0.45 ± 6.54 | 9.45 ± 15.70 | 3.89 ± 14.46 |
| 10000 | -50.28 ± 99.73 | -18.06 ± 84.77 | 119.99 ± 106.58 | 21.97 ± 90.88 |
| 100000 | -850.82 ± 586.84 | -779.97 ± 2410.09 | -1731.50 ± 7356.30 | 2658.20 ± 8630.32 |
| theme | -35.89 ± 191.94 | -26.96 ± 122.69 | 2.87 ± 63.11 | -18.85 ± 52.18 |
| classes | 5.64 ± 31.25 | 16.02 ± 37.40 | 0.56 ± 12.26 | 3.93 ± 13.14 |

Only three of 32 changes exceed their MAD, one of them slower.
Process peaks ranged from 88 KiB lower to 148 KiB higher. Claim no
latency or peak memory improvement.

In debug and release the scoped checks passed 211 engine library tests,
35 engine integration and example tests, one item storage test, five
guest tests and seven isolator library tests, including both paint
diagnostics. Checksums, scoped strict Clippy, formatting, documentation,
the single-engine guard and both benchmark self-tests passed. The
existing local target was reused and the guest rebuilt. No workspace
suite, Mac run, signed build or live load.

## Media and bookmark verification

**2026-12-23 · Revision 0.94 · M2, M5, M6 · B10, J02, R05–R09, S03, X1**

At `dda7541`, Linux x86-64 and Apple Silicon each passed 522 release
engine tests, [700 local cases](../tests/compat/README.md), the
[592 pinned observations](../tests/wpt/README.md#combined-observations),
53 reader and bridge tests and the serial guest integrations.
Both debug and release matched the existing paint samples without
recalibration. V2 counted 34,880 then 67,520 pixels and v4 counted
36,160 then 68,800. The isolated branch failures below did not
reproduce in the combined guest.

Two clean Apple Silicon builds agreed on the [remapped guest](decisions/139-apple-inputs.md).
All 66 other rows matched `784d6a5`. The ordinary [signed composition](decisions/140-signed-evidence.md)
passed both windows and caller checks. No new application import,
permission, file URL, public load or arbitrary script execution.

The Apple M3 Pro [cascade comparison](../benchmarks/cascade.md)
against `784d6a5` matched 180,243,611 bytes in each capture. Paired
median fresh-style time on index, guide and color fell 3.21–8.26%
across two captures and two widths. Index and guide requested 208
extra bytes each at the same call counts. Color requested 752 extra
bytes and one additional allocation. These measurements exclude
layout and paint. They cannot isolate the cost of any one feature.

## Combined media controls

**2026-12-23 · Revision 0.94-media.1 · M6 · X1, R05–R09, S03**

Register all [700 local observations](../tests/compat/README.md)
and both guest comparisons for bundled fonts. Run progressive JPEG
beside the packed PNG and existing image admission checks in
[serial isolation](../tests/isolated.sh). The [GIF selector](decisions/222-gif-frames.md)
remains native and explicit. Keep [external stills](decisions/225-local-codecs.md)
and [VM reservation](decisions/224-vm-queue.md) opt-in because they
use separate temporary builds. Neither changes the reader launch path.

## Bookmark actions

**2026-12-23 · Revision 0.94-bookmarks.1 · M2 · B10, P01–P04**

The offscreen test first failed when ⌘D on an existing bookmark
left the list open without an editor. [ADR 223](decisions/223-bookmark-actions.md)
uses the existing rename review. The Library now selects sections
with ⌘1 through ⌘3 and opens one unambiguous bookmark with ⌘Return.
Detached rows lose authority even when the profile revision is unchanged.

On Apple Silicon with Rust 1.88.0, both the development and release
reader self-tests passed [bookmark controls](verification/shell.md#bookmark-actions)
at widths 440 and 520. History controls, ordinary and private Library
checks, shortcut dispatch and profile tests also passed. No live
profile, physical input or public page was used.

## Progressive JPEG

**2026-12-23 · Revision 0.94-jpeg.1 · M6 · X1, R07–R08, S03, V01–V02**

On Linux x86-64 with Rust 1.88.0, starting from `784d6a5`, four of
five initial SOF2 tests failed with Unsupported. [ADR 220](decisions/220-progressive-jpeg.md)
keeps coefficients in interleaved order so the baseline and progressive
paths share one transform and pixel writer. This costs up to 16 MiB of
scratch and allows each scan to be decoded once. The scan parser counts
every block visit before
expansion. A full block charge for a narrow band can reject a valid
image early.

The first implementation reported document space exhaustion for a
sequential scan mislabeled SOF2. Check scan structure before the scratch
balance to preserve its original Unsupported result. Two additional
controls exposed early Huffman table rejection and a DC correction
outside the transform range. Remember progressive codes until the frame
type is known and bound approximation indices at ten. The positive
two-block control also caught the wrong symbol offset in its initial
hand-coded table. All 11 unchanged baseline and nine new native tests
then passed in debug and release, as did the three protocol admission
controls.

An additional disposable comparison matched full RGBA buffers for 450
synthetic baseline and progressive pairs. Pillow 10.2.0 encoded gray,
4:4:4 and 4:2:0 at qualities 1, 25, 75, 95 and 100 over ten sizes from
1 × 1 through 128 × 91. Inputs were flat, byte ramps and Python random
bytes seeded with 220. The [committed comparisons](verification/rendering.md#progressive-jpeg)
also check independent corner samples. Both encodings share the Rust
transform and chroma replication.

Both [guest checks](../crates/isolator/tests/progressive_jpeg.rs)
passed in debug and release against the same release Wasm module.
Native and interpreted v2 and v4 replies matched, including the scrolled
band. The sixth 4:4:4 image painted
at 262,143 and 262,144 units and fell back at 262,145. Both profiles
also passed the solid baseline JPEG and near-limit dense controls.

Five of seven isolator library tests passed in each profile.
Both [paint checkpoints](decisions/071-paint-checkpoint.md)
returned Output at 6,301,000 fuel. Neither mode 2 nor mode 8 found a growing
pair in its 40 diagnostic observations within 80,000 units. No calibration,
runner or budget changes. Repeat the observations on the integrated guest.

Strict scoped engine and isolator Clippy passed in both profiles.
Formatting, the single-engine guard, all 16 shared fixture pins, 283
documents and staged whitespace passed. No workspace suite, Mac, signed
runs, live input or mid-decode cancellation checks. The offline subset
omits separate color DC scans, progressive 4:2:2, restarts and partial
previews. Public loading, scripting and distribution gates stay unchanged.

## Offline GIF selection

**2026-12-23 · Revision 0.94-gif.1 · M6 · X1, R07, S03, V01–V02**

[ADR 222](decisions/222-gif-frames.md) adds explicit frame and time
selection to the native decoder on top of `784d6a5`. The first test
build failed on the missing API. The [offline cases](verification/rendering.md#gif-selection)
exercise a single RGBA canvas, including transparent writes, local
interlaced frames, split sub-blocks and disposal. Resolving the target
before expansion lets the decoder discard restore-previous writes
without a backup canvas. It spends a structural pass and validates
even unselected frames. Each zero delay takes one centisecond to
keep all frames observable without imposing a playback policy.

On Linux x86-64 with Rust 1.88.0, both profiles passed strict engine
Clippy and 34 focused engine cases. The 11 existing GIF checks, 14
new selection checks and nine image store checks ran serially. An
initial invocation placed both filters before the separator and ran
no tests. Passing them to the test harness included both groups.
Compressed fixtures yielded complete screens at 15,999,999 and
16,000,000 indices. One more index failed before expansion, even
with a corrupt first stream. The ordinary decoder still charged
six output pixels and one index for the sparse control with a
truncated second frame.

Both host profiles passed the four unchanged [checkpoint](decisions/071-paint-checkpoint.md)
tests and four GIF-related [admission controls](verification/rendering.md#gif-selection)
on the same optimized guest. V2 counted 15,360 then 48,000 pixels.
V4 counted 16,960 then 49,600. The counts shifted from revision 0.93
within the required partial fill. No calibration, admission rule or
runner changed. The checks establish no claim of identical fuel use.
Engine formatting, the single-engine guard, documentation validation
and staged whitespace checks passed.

No clock, automatic playback, new dependency, privilege or gate change.
No full suite, Mac, signed or public-input checks. Mid-decode Stop,
concurrent peak measurement and target verification remain open.

## Local image codecs

**2026-12-23 · Revision 0.94-codecs.1 · M6 · R07–R09, S03**

[ADR 225](decisions/225-local-codecs.md) keeps WebP and AVIF inside
a disposable signed Mac decoder. Its pixels pass into the ordinary Rust
image store only in the fixture test. The initial import test failed to
compile without a checked entry point. Both profiles on Linux and Apple
Silicon then passed ten store tests, one reply validation test and
the synthetic [paint controls](verification/rendering.md#local-image-codecs).

On Apple Silicon each codec matched 28,800 bytes, half-size layout,
a clipped band and link hits before and after five silent refusals in
both profiles. No new native linkage in the app or guest. Coverage is
limited to the synthetic lossless stills. Other bitstreams, peak resource
usage and production isolation remain unverified.

## VM queue study

**2026-12-23 · Revision 0.94-queue.1 · M5 · J02, S03**

[ADR 224](decisions/224-vm-queue.md) compares a disposable QuickJS
build against the [ordinary observer](decisions/034-job-admission.md).
Earlier bursts reached 2,497 and 3,327 entries before a VM poll.
The [new controls](verification/script.md#native-job-reservation)
count actual linked entries without draining failed jobs. Each of
the six samples reached exactly 1,000 jobs. With a pending timer,
999 jobs filled the shared limit and entry 1,000 was refused.
A direct dispatch after refusal left all entries in place. Cancelling
a timer and dispatching an ordinary job each returned usable capacity.

On Linux x86-64 and Apple Silicon both profiles passed all four
script integration binaries and strict scoped Clippy. The signed
Mac supervisor repeated the queue checks. The separate transfer
observer counted 1,024,160 reply bytes on the catalog and no other
transfers. This overlay is opt-in. It changes no ordinary dependency
or capability and supplies no evidence for arbitrary document input.

## Bundled font faces

**2026-12-23 · Revision 0.94-faces.1 · M6 · X1, R05–R09, F04, S03, V01–V02**

[ADR 221](decisions/221-bundled-faces.md) binds author aliases to the
eight pinned files. Defer declaration parsing until all eligible sheets
are known. This keeps forward references and a single lookup per link
at the cost of temporary rule storage. Hold the requested traits during
inheritance because the file supplying a parent's ink may differ from
its requested weight or slant. No new lookup, dependency or gate.

On Linux x86-64 with Rust 1.88.0 at `784d6a5` before implementation,
all 16 positive [matrix cases](../tests/compat/bundled_faces.md) and
the first five controls failed. The 32 rejections retained serif. An
additional test caught an attempted override of sans-serif during
development. Reserve generic names as well as the existing built-ins.
All 48 cases and six controls passed in both profiles. With four 20 px
digits in a 44 px column the serif run used 40 px and the mono alias
wrapped after three digits. Its scene and ink matched direct mono.

In debug and release the [scoped checks](verification/rendering.md#bundled-faces)
passed 207 engine library tests, the separate item check, 48 shorthand
and 48 width cases with their controls, 592 pinned observations and
11 allocation example tests. The two guest tests passed in each profile.
All four masks on the new page produced distinct pixels matching direct
face references. Native and guest scans agreed on one linked sheet and
no images. Computed styles, declarations, specified styles and items
used 232, 176, 568 and 112 bytes respectively on this host. The temporary
specified style grew from 552 bytes. Both profiles passed scoped strict
Clippy. Both checksum manifests, formatting, documentation, the
single-engine guard and staged whitespace checks passed.

Both profiles failed the same two [paint checkpoints](decisions/071-paint-checkpoint.md)
with `Output` at the unchanged 6,301,000 fuel. The other five isolator
library tests passed. Diagnostics found v2 at 6,261,000 with 43,840
then 76,480 pixels and v4 at 6,257,000 with 19,200 then 51,840.
These observations leave the fixed checks open. Repeat on the combined
guest before considering a calibration. No full suite, signed build,
Mac verification or live loading.

## Reader and image verification

**2026-12-23 · Revision 0.93 · M5, M6 · B04–B09, J01–J03, R07–R09, S03**

At `e2a357f` Linux x86-64 and Apple Silicon with Rust 1.88.0
passed 498 release engine tests, 53 reader and bridge checks,
[652 local](../tests/compat/README.md) and
[592 pinned](../tests/wpt/README.md#combined-observations)
observations. Both hosts passed the [catalog](verification/script.md#catalog-session)
and [packed PNG](verification/rendering.md#packed-png) cases.
Register the two additional image controls in the serial guest suite.
Count them separately from CSS observations.

Both protocols missed the original paint pauses on both hosts.
The [diagnostic pairs](decisions/071-paint-checkpoint.md) agreed.
Change only the first observation points to 6,301,000 units.
Two clean Mac rebuilds agreed on the [remapped renderer](decisions/139-apple-inputs.md)
with the other 66 rows unchanged from `53b4cf6`. The [signed
inventory](decisions/140-signed-evidence.md) matched all five sets
of direct imports and both fixture windows. The new reader fragment
layout is private to the archive and AppKit client. No renderer
protocol, script source channel, new dependency or permission change.

At the new first pauses both profiles on both hosts counted
22,720 then 55,360 pixels on v2 and 24,000 then 56,640 on v4.
All seven isolator library checks passed. Both debug runs also
passed 498 engine tests, the two observation groups and both
packed image comparisons. Each profile on each host passed 53
reader and bridge checks, 20 protocol checks and four script test
binaries. Strict scoped Clippy, six script hashes, the single-engine
guard and 27 audit checks passed. No public or arbitrary local page
script was executed.

## Restored reader actions

**2026-12-23 · Revision 0.93-travel.1 · B04–B09, N01–N02, V04**

A [restored layout](decisions/217-reader-restore.md) can be visually
identical while its [reader actions](decisions/219-reader-projection.md)
must be new. The [AppKit control](../crates/platform-macos/TextChecks.swift)
retains the first link and the guide's measurement callback across
both directions. A URL-only check could miss a revived action.
Exercise forward and reverse Find on the guide before and after
the trip. The test uses the existing two bundled pages without
changing application behavior or retaining any private document.

At `6b7232f` the [compiled catalog](verification/script.md#catalog-session)
passed on Apple Silicon in both profiles and under the signed
supervisor. The observer counted 1,024,160 reply bytes and zero
other transfers. Eight exact frames and two idle headers cover
selection, cancellation and replacement. Both profiles passed all
four script tests and strict Clippy. All six pinned inputs matched.
These fixed cases do not accept page source from the reader.

With the one-layout slot and projection together, both Mac builds
passed 53 focused reader and bridge cases each. The two offscreen
self-tests and the separate development navigation probe passed
the restored action, text interaction, accessibility order, native
navigation and profile checks. No live window or user profile was used.

## Reader text projection

**2026-12-23 · Revision 0.93-text.1 · B04–B05, R08–R09, V04**

[ADR 219](decisions/219-reader-projection.md) uses the same scroll
amount as CPU paint for each display item. The new Rust test first
failed because neither displacement nor stretch crossed the reader
bridge. Each profile on Linux then passed 43 bridge and reader tests,
23 transform, sticky and interaction tests, and strict scoped Clippy.

On Apple Silicon both profiles passed the 43 focused Rust tests
and [offscreen self-tests](verification/shell.md#reader-text-projection).
They exercised double-click selection, match retention through zoom,
drag and release, stale action and frame rejection, wrapped links,
fractional scroll at 2× and grapheme boundaries under horizontal
stretch. The development binary is in the debug directory but Cargo
uses the dev profile. Repeating with the correct profile completed
the first interrupted Rust run. The chrome study stayed offscreen.
Physical VoiceOver and multi-display behavior remain unverified.

## Catalog session

**2026-12-23 · Revision 0.93-catalog.1 · M5 · J01–J03, R03, R05, R08, S02–S03**

On Linux x86-64 with Rust 1.88.0, the new supervisor check on
`53b4cf6` first failed at Open. The old worker closed without a
reply. [ADR 218](decisions/218-script-catalog.md) adds one
[compiled page](../crates/script/fixtures/catalog.html) and one
fixed click to the existing session harness. Reusing Input keeps the
target inside the VM and lets the supervisor delay a real frame.
The cost is a fixed order and width. The host uses ordinary blocks
to check the buttons without reusing the page's CSS or script.
Both paths still share the engine, fonts and painter.

The [ten operations](verification/script.md#catalog-session) matched
eight complete 320×100 frames and two idle replies. A rapid second
click cancelled the first preview. Replacement refused the first
document's preview while a fresh click with the same operation
number remained pending. Retired input and turn requests each gave
status 2 with no reply. All catalog replies reported zero fixture
reads and submissions.

An initial Linux diagnostic assumed one write each for the ten
headers and eight frames. The worker issued 19 writes. A pipe
write need not coincide with a packet boundary. Compare bytes
instead. With an empty environment and the worker in `/`, decode
the ten replies using the [observer](../crates/script/macos/observe.py)
packet helpers. Before closing stdin, compare the child's
`/proc/PID/io` counters with the decoded length. Both profiles
reported 1,024,160 bytes in `wchar` and zero in `write_bytes`.
A separate strace 6.8 summary using the [transfer filter](verification/script.md#offline-request-observation)
showed only execve and those writes. The two form controls each
returned 128,032 bytes. These samples cannot establish isolation.

All four script tests passed in debug and release, none ignored
or filtered. Strict Clippy passed on all script targets in both
profiles with the [documented commands](verification/script.md#catalog-session).
All six script pins including both unchanged MDN pages and their
license matched, as did the 16 shared fixture pins. Script formatting,
the single-engine guard, validation of 279 documents and staged
whitespace checks passed. Repeat the registered supervisor
and transfer checks on a signed Mac worker. No Mac, workspace-wide
suite or live loads here. J1–J3 stay closed for compiled fixtures
only. S1–S3 remain open. No change to the reader, wire, budgets,
permissions or public gates.

## Reader traversal

**2026-12-23 · Revision 0.93-restore.1 · M2, M6 · B06–B10, N01–N02, P01–P04, R05–R09, V01–V04**

On Linux x86-64 with Rust 1.88.0, the first two [traversal tests](../crates/browser/src/reader/provisional/restore.rs)
that forbade repeated measurement failed on the original reader at
`53b4cf6`. The zoom and scroll control passed. Both new work checks
initially observed an extra layout on Back.

[ADR 217](decisions/217-reader-restore.md) retains one displaced bundled
layout per reader. Reinstalling the old root could admit stale input.
Keep the parser and the existing dispatch and commit counters. Move the
previous scene and image store to one job and rebind style and picture
keys after parsing. A stopped or failed job can cost the next hit.
Successful fragment branches evict the slot so discarded keys cannot
be reused. Profile behavior is unchanged.

[Measured calls per operation](verification/shell.md#reader-traversal)
exclude initial reader construction. The color page uses 1,734 HTML
bytes, a 745-byte linked sheet, embedded styles and three images.
Counts use synchronous jobs and fixed metrics. The resize happens
before dispatch in the 640 px case.

| Operation | Parses | Cascades | Decode attempts | Layouts |
| --- | ---: | ---: | ---: | ---: |
| Fresh color or reload | 1 | 1 | 3 | 1 |
| Back or Forward to color at 320 CSS px | 1 | 0 | 0 | 0 |
| Back to color at 640 CSS px from 320 | 1 | 0 | 0 | 1 |
| Second Back beyond the saved layout to color | 1 | 1 | 3 | 1 |
| Local fragment | 0 | 0 | 0 | 0 |

All three image buffers kept their addresses on same-width hits.
With the pinned fonts each 320 × 200 image band matched a fresh
reader byte for byte. The fresh scene comparison also passed after
resize and zoom during traversal. Tests covered substituted markup,
a parse limit, Stop, stale input, foreign completion, redirects, retry,
branching and reload. No latency or peak memory claim.

Both debug and release passed 68 scoped browser library tests and
24 overlapping navigation-probe tests. The two filters excluded 34 and
78 cases respectively, with no failures or ignored tests. Strict browser
Clippy passed with and without the probe in both profiles. Browser
formatting, all 16 fixture checksums, the single-engine guard,
documentation validation and staged whitespace checks passed.
No profile I/O, workspace suite, native Mac, signing or live checks
ran here. Repeat the native navigation and Library checks on the Mac.
No gate changed.

## Packed PNG

**2026-12-23 · Revision 0.93-png.1 · M6 · X1, R07–R08, S03, V01–V02**

On Linux x86-64, Rust 1.88.0, base `53b4cf6`, the six new
[image tests](../crates/engine/src/image/png/tests/packed.rs) initially
failed with Unsupported. The first implementation exposed an error in
the two-bit expectation. Key 2 selects gray 170, so the test now names
the transparent level independently at each depth.

[ADR 216](decisions/216-packed-png.md) retains the two packed rows for
byte prediction instead of allocating an unpacked image. The per-pixel
bit extraction keeps low padding out of palette checks while preserving
it for the next row. The exact filtered length counts padding and filter
bytes. Admission and storage still count all visible pixels.

[Offline checks](verification/rendering.md#packed-png) passed all
47 engine image tests and both packed replay tests in debug and release.
The 5 × 3 v2 raster and v4 band matched native replies and exact expected
pixels. The 2,086,000-pixel black image painted natively in all three
cases. In the guest it painted at 262,143 and 262,144 units and fell
back locally one unit above. Both profiles also passed the existing
`solid_png` and `dense_images_near_the_estimate_still_paint` controls.
These are local vectors outside the WPT and combined page counts.
Strict scoped Clippy passed for the engine
and packed replay in both profiles. Formatting, fixture checksums,
the single-engine guard, documentation and staged whitespace passed.

Both profiles passed five of seven isolator library tests. Both original
6,338,000-unit pauses failed with `Output`. The unchanged
[diagnostic](decisions/071-paint-checkpoint.md) found 29,120 then 61,760
pixels on v2 and 30,720 then 63,360 on v4 at 6,302,000 units in both
profiles. These are diagnostic samples only. Repeat on the integrated
guest before reviewing checkpoint positions. No checkpoint, dependency,
permission or gate change. No full suite, signed run, target hardware,
cancellation during decode or public input.

## Inline storage verification

**2026-12-23 · Revision 0.92.1 · M6 · R06, R08, V01–V04**

At `34abf7c`, two fresh Apple Silicon builds produced the same
[remapped guest](decisions/139-apple-inputs.md). The other 66 rows
matched `666529f`. Both [signed windows](decisions/140-signed-evidence.md)
matched the expected frames. The change retains document ownership
of the ID during layout. No wire format, permission or gate changed.

In debug and release the Apple M3 Pro matched the Linux storage
and paint checks below, including the 492 engine tests, 61 integration
tests, 11 allocation tests and 17 guest comparisons. Strict engine
Clippy passed. The 6,338,000-unit pauses counted 29,760 then 62,400
pixels on v2 and 31,040 then 63,680 on v4. Both Mac cascade captures
matched 180,243,611 bytes against `666529f`. On each host the six
allocation rows below were constant over all 100 measured resizes.
The reduction concerns cumulative requested bytes during narrow layout.
These checks do not establish a reduction in peak memory or wall time.

## Inline storage

**2026-12-23 · Revision 0.92-span.1 · M6 · R06, R08, V01–V04**

On Linux x86-64 with Rust 1.88.0, [static controls](decisions/210-form-paint.md)
increased the largest inline payload by eight bytes. The new
[storage test](../crates/engine/src/styled/atomic/placement_tests.rs)
failed at 96 bytes per span. A pending word and its line both use
vectors of spans, so ordinary text pages paid for the new variant too.
An [inline box](../crates/engine/src/styled/inline.rs) can borrow
the existing DOM String through layout using a single pointer.
Looking up an ID now reads the length through that pointer. No new
allocation, owned text, unsafe conversion or additional lifetime in
the finished scene. Keep the same representation for flex items.
The edge shrank from 48 bytes to 40 and the span returned to 88.

[Viewport allocation checks](verification/rendering.md#inline-storage)
recorded identical totals across 100 measured resizes per case.
Counts stayed fixed and requested bytes returned to the `87b1f41`
values. These are cumulative requests during layout, excluding paint.

| Page | Calls | Bytes at `666529f` | Bytes with compact anchors |
| --- | ---: | ---: | ---: |
| Index | 1,343 | 150,431 | 142,303 |
| Guide | 650 | 74,183 | 70,215 |
| Color | 753 | 104,940 | 100,428 |
| 1,000 nodes | 521 | 536,433 | 536,369 |
| 10,000 nodes | 5,029 | 7,277,253 | 7,277,189 |
| 100,000 nodes | 50,035 | 62,544,909 | 62,544,845 |

Against `666529f` both cascade captures matched 180,243,611 bytes,
including the generated theme with borders. Both profiles passed
492 engine tests, 61 integration tests including 592 pinned observations,
11 viewport allocation tests, 17 guest comparisons, all seven isolator
library tests and strict engine Clippy. The unchanged v2 and v4 pauses
observed 29,760 then 62,400 pixels and 31,040 then 63,680 respectively.
This entry covers Linux only. Repeat the Apple rebuild and signing
checks before accepting the new guest.

## Visual and DOM verification

**2026-12-23 · Revision 0.92 · M5, M6 · J01–J03, R05–R09, S03, X1**

At `5586e47`, Linux x86-64 and Apple Silicon with Rust 1.88.0 passed
491 release engine tests, all [652 local observations](../tests/compat/README.md),
[592 pinned observations](../tests/wpt/README.md#combined-observations)
and the [five mixed checks](../crates/engine/tests/mixed_effects.rs).
Release guest comparisons, 35 reader checks, three broker preflight
checks and the compiled DOM, keyboard, timer and delegation cases
also passed on both hosts. The two fixed paint studies failed at
their original positions on both machines. Neither diagnostic found
a partial pair within 80,000 units.

Two clean Apple builds agreed on the [remapped guest](decisions/139-apple-inputs.md).
All other 66 rows matched `87b1f41`. The [ordinary signed build](decisions/140-signed-evidence.md)
matched both windows and rejected both mismatched callers.

The [offline measurement](decisions/071-paint-checkpoint.md)
located both fills around 6,338,000 fuel on independent fresh calls.
Only the two first pauses in the study changed. Keep the 5,000-unit
second slice and all runtime limits.

On the Apple M3 Pro the [cascade comparison](../benchmarks/cascade.md)
against `87b1f41` stopped on the generated theme. It now applies
one-pixel bottom rules to 25 headings and four-pixel left rules to
25 notes at both widths. Replacing only those two declarations
with equal-length spaces in disposable inputs restored exact agreement
between builds and with the old theme. The original theme required
104 additional allocation requests and 19,214 more requested bytes
per width. No timing comparison is claimed for that changed input.

For unchanged index, guide and color, outputs and allocations matched.
Across two captures at both widths, median paired style time ranged
from 1.22% lower to 1.04% higher. The direction varied between runs.
This measures fresh styling on parsed documents, excluding layout
and painting. The checked-in benchmark and inputs remain unchanged.

Both debug and release on both hosts matched the new single-attempt
observations. V2 counted 21,760 then 54,400 body pixels. V4 counted
23,360 then 56,000. The debug runs repeated the 491 engine tests,
both observation groups and the local guest suites. Both profiles
passed 35 reader checks, 20 protocol checks, all four QuickJS test
binaries and direct execution of both MDN examples and the five
compiled interaction cases. Fixture checksums, scoped Clippy and
the single-engine check passed. Ordinary page scripts, public
access and distribution remain disabled.

## Mixed visual effects

**2026-12-23 · Revision 0.92-mixed.1 · M6 · R05–R09, X1**

The [combined checks](../crates/engine/tests/mixed_effects.rs)
compare link ownership and RGBA at two scales for a translated
scrollport, sticky rounded gradient, transparent translated cover
and sticky children in clipped and transformed blocks. Check stretched
glyph run coordinates against item bounds after a local scroll.
Keep all five checks separate from the [652 local observations](../tests/compat/README.md)
and 592 pinned observations.

A transparent transformed box now has an inert hit surface below its
descendants. A cancellation test assumed a lone text item and failed
when it saw two. It now checks both owners and cancels on the second
ink row after accounting for the extra surface. The [combined rules](contracts/rendering.md)
keep sticky descendants attached to a clipped or transformed ancestor.
The six new native groups passed together on Linux x86-64 with Rust
1.88.0. No UI, service, wire format, input or budget change.

## Block overflow

**2026-12-23 · Revision 0.92-overflow.1 · M6 · R05–R06, R08–R09, S03, X1**

[ADR 212](decisions/212-overflow.md) keeps element offsets local
to one Rust layout and intersects clips before decoration. The existing
item geometry serves both native and guest hits. This revisits items
at each enclosing clip but avoids retaining node handles or a second
hit index. Visible remains the default. Each non-visible mode uses
independent block containment in this fixture, including clip.

On Linux x86-64 6.8.0-147-generic, Rust 1.88.0, base `2d54691`,
the initial native padding case produced height 10 instead of 7.
The original guest returned 4 instead of 2 for auto and 10 instead
of 5 with both inline sources enabled. Additional regressions caught
an auto-height port taking the overflowing grandchild's height as
its own and a transparent port passing hits to an earlier link.
Measure the normal flow end separately and keep an inert owner surface.

The [scoped checks](verification/rendering.md#block-overflow) used
one build job at nice 12 and disabled incremental compilation.
Both profiles passed 361 CSS and styled tests. Computed, Declaration
and Specified measured 232, 176 and 552 bytes. A temporary probe with
the [allocation counter](../crates/engine/examples/viewport-alloc/counter.rs)
compared two linked rules on 8 and 8,192 empty divs. The first control
used display, whose shorter property name saved one byte per sheet.
Using equal-length `div{position:initial}` and `div{overflow:visible}`
gave equal maps and 23 calls for 7,035 bytes then 33 for 4,737,387.
Ordinary layout and an empty offset map matched in both profiles
with four requests each, for 2,352 then 1,180,848 bytes. Computed
also satisfied Send.

Each profile passed ten native overflow tests, six gradient tests,
nine WPT tests and eleven viewport allocation tests. All
[24 overflow cases](../tests/compat/overflow_scroll.md), 32 gradient
cases and 592 pinned observations matched with zero failures and
zero skips. The 24 WPT checksums, scoped strict Clippy in both
profiles, changed-file rustfmt, the single-engine guard, 272 documents
and staged whitespace passed.

Both debug and release passed the two guest checks. All 18 replies
matched native bytes, independent pixel and hit expectations and
document heights. Five of seven isolator library tests passed per
profile. The two [unchanged checkpoints](decisions/071-paint-checkpoint.md)
returned `Output` at 6,097,000 fuel for v2 and 6,102,000 for v4.
Each diagnostic reported no adjacent partial frames across the
40 positions within 80,000 fuel. No recalibration, threshold change
or substitution. Guest SHA-256 was
`a78fcc0f4bc59555ebd1f783a96888e32f8f228b53a20103dc4fc2434b6cedca`.

Repeat the fixed studies on the integrated guest. Aggregate registration
is separate. No Mac or workspace-wide run, new dependency, guest packet,
script API, user access or gate change.

## Sticky block flow

**2026-12-23 · Revision 0.92-sticky.1 · M6 · R05–R06, R08–R09, S03, X1**

[ADR 214](decisions/214-sticky-flow.md) keeps sticky headers in normal
block layout. Moving the completed item group avoids a second formatting
pass and leaves the next sibling in place. This costs temporary storage
for header items and final range lookups on scroll. Apply the initial
shift before v4 hit collection so a new document band cannot repeat a
header. The existing position grammar test now accepts sticky without
blockifying an inline and rejects a repeated keyword. Earlier fixtures
remain unchanged.

On Linux x86-64 6.8.0-147-generic with Rust 1.88.0 at base `2d54691`,
the [matrix](../tests/compat/sticky_flow.md) first matched 11 of 32.
The stacking and clipped focus controls also failed before the change.
The [offline checks](verification/rendering.md#sticky-block-flow)
used one job at nice 12 with incremental compilation disabled. In debug
and release all 32 sticky inputs, 32 gradient inputs and 592 pinned
observations matched with zero failures or skips. Each profile passed
387 selected library tests (104 filtered out), six sticky, six gradient,
five mixed-context and nine WPT integration tests. Computed, declaration
and specified sizes were 232, 176 and 552 bytes. Both profiles passed
strict scoped Clippy. Both checksum lists, rustfmt, the single-engine
guard, 272 documents and staged whitespace checks passed.

Release guest SHA-256
`5b761e7d1fa6fd8f30199cd62dbb10cc48c325f39bef228749a2c4d386c9aab7`.
Both Linux host profiles passed five position and two sticky
integration tests. All four masks matched native v4 replies and expected
band hits. A 1,025th region failed with Layout after 1,023 and 1,024
succeeded. The fresh request succeeded.

**Open** — In each profile the isolator library passed five tests and
failed two. Both [unchanged checkpoints](decisions/071-paint-checkpoint.md)
returned `Output` at 6,097,000 fuel (v2 mode 2) and 6,102,000 (v4 mode 8).
Each diagnostic reported `no adjacent partial frames in range` across
40 probes within 80,000 fuel. No new calibration or limits. Repeat
on integration. No workspace-wide, Mac, signed or live checks. Separate
scroll containers, nested sticky constraints and keyboard reveal changes
remain outside this slice. No permission, network or publication change.

## Basic block transforms

**2026-12-23 · Revision 0.92-transforms.1 · M6 · X1, R04–R09, S03**

[ADR 213](decisions/213-basic-transforms.md) resolves border-relative
shifts at block close, after decoration. Moving the flow cursor would
also move siblings. A separate anchor tree avoids guessing ownership
from overlapping coordinates. Nested scopes revisit their descendants.
Replay uses the scaled vertical font size and resamples coverage only
when axis scales differ. The extra paint variant keeps text indices
available to child placement and reader metadata without a new wire field.

On Linux x86_64 6.8.0-147-generic with Rust 1.88.0 at base `2d54691`,
the initial five tests failed. The [authored matrix](../tests/compat/basic_transforms.md)
matched 4 of 36. A further regression exposed missing hits on an
empty transparent block link. Keep its border-box hit surface during
decoration. The ordinary text-only shortcut remains available without
a transform.

[Scoped checks](verification/rendering.md#basic-block-transforms) use
one job at nice 12, offline and locked, with incremental compilation
disabled. Debug and release each passed 12 transform, six gradient
and nine WPT tests. The 36 transform, 32 gradient and 592 pinned cases all matched
with zero failures or skips. Both guest tests for each feature passed
on the same release module. For transforms the four masks covered 16
complete native and guest comparisons, including 864 independent
pixel and hit checks. The guest SHA-256 was
`ffea9ebec613a90aa3f3d024e0126960d2a3f828f7faac7ed2d8d7ed0831fc53`.

Each profile also passed 387 CSS, styled and paint tests, 11 viewport
allocation controls, seven browser bridge tests and scoped Clippy with
warnings denied. Computed, declaration and specified values measured
232, 176 and 552 bytes. The scene used 136 bytes and each item 112.
Scoped rustfmt, single-engine, 272 documents and staged whitespace passed.

In both profiles, five isolator library tests passed and two failed.
The [unchanged checkpoints](decisions/071-paint-checkpoint.md)
returned Output on mode 2 at 6,097,000 fuel and mode 8 at 6,102,000,
with the 5,000-unit second slice. Neither diagnostic found adjacent
partial frames in its 40 attempts within 80,000 fuel of the original.
Retain both failures for integration. No change to permissions,
limits, access, scripting or distribution. Combined suites, registration
and Mac checks remain separate.

## Rounded borders

**2026-12-23 · Revision 0.92-radius.1 · M6 · R05–R09, X1, S03**

[ADR 215](decisions/215-rounded-borders.md) adds physical border
shorthands, side colors and a common elliptical corner pair. Paint
and hit testing share row intervals. Underlying links remain reachable
outside the arc. Straight strips for unequal borders, hard edges
and rectangular child clips remain limitations.

On Linux x86-64 with Rust 1.88.0, both profiles passed all 24
[local cases](../tests/compat/rounded_borders.md), 491 library tests,
592 pinned observations, 11 allocation checks, 12 wire and window
checks and two rounded guest tests, including exact recovery after
exceeding the region ceiling. The existing storage checks and
strict scoped Clippy passed. Both unchanged paint pauses returned
`Output` with no adjacent samples within the diagnostic range.
Defer measurement to the combined renderer.

## Forms and gradients

**2026-12-23 · Revision 0.91-paint.1 · M6 · R04–R09, X1, S03**

Apply control defaults in the same cascade that now resolves background
layers. Resetting the optional image must leave control sizes and disabled
states intact. The [local cases](../tests/compat/README.md) now cover
536 inputs, counting each control and gradient once. On Linux the
merged source passed the eight form, six gradient and seven sizing
tests in debug. All 24 form and 32 gradient inputs matched. The engine,
reader, protocol and script targets also passed cargo check.

## Combined DOM checks

**2026-12-23 · Revision 0.91-dom-integration.1 · M5 · J01–J03, S03**

Move the event subclasses into a separate bootstrap after the shared
Event dispatcher. This keeps both input and dataset support in the
same page context without growing the binding into one large file.
Register both fixed cases in the shared supervisor and signed transfer
observer. No change to accepted runtime input or privileges.

Linux debug and release each passed key-events, dom-lists, both MDN
controls, the earlier DOM, timer and reading queue cases, and the
combined four script integration tests. Scoped script Clippy, formatting,
five fixture checksums and documentation passed. The Mac observer and
integrated form rendering checks remain separate.

## Synthetic keyboard and input events

**2026-12-23 · Revision 0.91-key-events.1 · M5 · J01–J03, S03**

[ADR 209](decisions/209-key-events.md) reuses the compiled worker's
dispatcher and checked value setter. The fixture explicitly edits
after two cancellation checks. An automatic edit in dispatch could
apply the same change twice. A hidden form keeps the rendered trace
independent of control painting. The test covers synthetic behavior
only, with no keyboard access, session action or new worker privilege.

On Linux x86_64 6.8.0-147-generic, Rust 1.88.0, base `87b1f41`, the
new integration test first saw unknown case status 2, then status 3
against the original bindings after registration. With the constructors
installed, the [compiled case](verification/script.md#synthetic-keyboard-and-input-events)
kept s after both cancellations and the rejected 8,193-byte edit.
The accepted edit produced sA. The first VM expired after KBIUmqpZTab.
Its replacement started idle and reached KBIUmqpZTabPNLDE over seven
timers with zero reads and submissions. The debug strace 6.8 summary
counted one execve and no other [monitored call](verification/script.md#offline-request-observation).

With one build job at nice 12 and incremental compilation disabled,
`cargo test --offline --locked -p script -- --nocapture --test-threads=1`
passed all three integration tests in debug and release with no skips.
Both workers returned silent status 0 for the case and silent status 2
for each refused invocation. Both profiles passed
`cargo clippy --offline --locked -p script --all-targets --all-features -- -D warnings`.
The five fixture pins, script rustfmt, single-engine guard, 265 documents
and staged whitespace checks passed.

No Mac, signed observer, workspace-wide suite or public loads here.
Repeat on the combined worker. The reader, network policy, scripting
gates and task limits are unchanged. M5 still needs S1–S3.

## Scoped DOM lists

**2026-12-23 · Revision 0.91-dom-lists.1 · M5 · J01–J02, R03, R05, R08, S03**

[ADR 208](decisions/208-dom-lists.md) uses the engine's compound matcher
behind a strict single-test grammar. A frozen sequence preserves membership
without a live index. A page-only Proxy captures additions and deletions
that fixed accessors would miss. Hide its constructor before fixture code
runs. Preflight all proposed moves before changing a parent. The sets
cost temporary memory but avoid rescanning every sibling for each move.

Against `87b1f41`, the [dedicated test](../crates/script/tests/dom_lists.rs)
first returned 2 for the unregistered case. A compiled probe requiring
Proxy returned 3 in the original VM. The new case also returned 3 with
the previous bindings. A receiver check caught document queries ignoring
an unrelated receiver. Both query methods now reject it with TypeError.

[Reproduction](verification/script.md#scoped-dom-lists) on Linux x86-64
6.8.0-147-generic with Rust 1.88.0, offline and locked, one build job,
incremental compilation disabled. The five fixture pins matched.
The new case returned 0 and both refused forms returned 2, all silent.
Five frames matched, including the restored X A B after replacement.
A nine-byte edit with eight bytes left failed cleanly. Eight bytes then
succeeded and deletion restored no credit. The debug [strace filter](verification/script.md#offline-request-observation)
recorded one execve and no other selected call. This samples only the
listed operations.

Debug and release each passed all three script tests, including the
existing worker suite and both unchanged MDN cases. Both profiles passed
36 engine library tests selected by `html::` and `css::selector::` with
455 filtered out, zero failures and zero ignored. Strict Clippy passed
for script and engine in both profiles with all targets and features.
Changed-file rustfmt, the single-engine guard, validation of 265
documents and staged whitespace passed.

No workspace suite, Mac sandbox, signed supervisor or observer run here.
Repeat the shared supervisor and signed checks on integration. No session,
reader, network privilege or gate change.

## Offline form paint

**2026-12-23 · Revision 0.91-form-paint.1 · M6 · X1, R04–R09, S03**

[ADR 210](decisions/210-form-paint.md) uses replacement boxes for
static fields, toggles and simple buttons. The cascade supplies
overridable fixture colors and borders. Retaining only a bounded
password length keeps raw values out of measurement and display
items. Synthetic marks cost multiple fills but need no new primitive
or image handle. The controls add no action, script API or authority.

At `87b1f41` all five initial native tests failed, including missing
intrinsic boxes and a styled hidden field that could still claim a
link. After paint landed, the prior MDN reference returned status 15
and the timer control failed its first text assertion. The reference
now retains one collapsed space before each field and the “Submit”
caption. Both timer frames include the unchanged input run. The
five fixture checksums matched. Both MDN examples and timer-control
returned zero silently in debug. No pinned input changed.

Linux x86-64 6.8.0-147-generic, Rust 1.88.0, one offline job with
incremental compilation disabled. [Debug and release](verification/rendering.md#offline-form-paint)
passed all 24 [control cases](../tests/compat/form_paint.md), 24 box
sizing cases and 592 pinned WPT observations with zero skips. Each
profile passed 360 CSS and styled layout unit tests, eight native
form tests, seven box sizing tests, nine WPT tests, three guest form
tests and two guest box sizing tests. The portable script supervisor
including both MDN cases and the timer turns test passed on both.
All seven isolator library tests passed. Without recalibration, v2
counted 269 then 28,480 pixels and v4 counted 221 then 24,320 on
both profiles. Each first pause is within the first row. Recheck
both after integration. The local guest SHA-256 was
`a3ce972e3d84f1b15e6b6da4e931b16cdbbcbe4a32c1d780e6a40130cad3b126`.
The [scoped Clippy checks](verification/rendering.md#offline-form-paint)
passed with warnings denied. Scoped formatting, the single-engine guard,
documentation links and staged whitespace passed.

The separate Mac signing, sandbox and observer checks remain unrun.
No aggregate registration, workspace-wide suite or gate change.

## Gradient backgrounds

**2026-12-23 · Revision 0.91-gradients.1 · M6 · R05–R09, S03, X1**

[ADR 211](decisions/211-gradients.md) uses two premultiplied
endpoints and samples the uncut box. The original native renderer
painted white on the red-to-blue case. The first native pass matched all
[32 authored cases](../tests/compat/gradients.md). The clipped
inline guest control initially sampled three rows too early.
The pinned font places the inline block at y = 3.3984375 px.
Start the band at row 3 to observe all four covered pixel centers.

On Linux the first implementation increased paired style times
on several ordinary pages. Keep the optional image choice out of
ordinary drafts. This changed the specified size from 584 to 552
bytes. Computed styles remained at 232 bytes and declarations at 176.
Both implementations produced the same 180,206,427-byte comparison
as `87b1f41` in the [cascade study](../benchmarks/cascade.md).
The revised version also matched all 16 allocation rows on Linux
and Apple Silicon. Both hosts ran two sets of 20 alternating pairs
per width under Rust 1.88.0. On Apple Silicon the paired increase
was 1.69–3.65% for index, 1.37–1.54% for guide and −0.74% to +0.30%
for color. The 100,000-node case fell by 2.09–6.07%. On shared Linux
the color changes ranged from +1.88% to +4.79%. These controls check
the ordinary style path. They exclude gradient painting and do not
establish an improvement in elapsed time.

The revised Linux debug and release runs each passed six native
gradient checks, both guest checks, 488 library and eleven allocation
tests, 592 pinned observations and strict scoped Clippy. The two
unchanged paint checkpoints trapped on this isolated guest. The v2
diagnostic found 309 then 32,640 pixels at 6,121,000 fuel. V4 found
261 then 28,480 at 6,126,000. Recheck both after integration.
No change to limits or policy.

## Interaction and style verification

**2026-12-23 · Revision 0.90 · M5, M6 · J01–J02, X1, R05–R09, S03**

At `203aea0`, Linux and Apple Silicon passed all 488 release engine
tests, 480 [local observations](../tests/compat/README.md) and 592
[pinned observations](../tests/wpt/README.md#combined-observations)
with zero skips. The separate [QuickJS worker](verification/script.md#reading-queue-controls)
passed dom-actions, timer-turns, reading-queue and MDN delegation in
release on both hosts. These cases take only fixed names. The reader
does not load scripts.

The [combined comparison](../benchmarks/cascade.md#apple-silicon-and-integrated-checks)
matched 180,206,427 bytes per capture. On the Apple M3 Pro, median
paired style time fell 3.21–6.55% across the three ordinary pages.
Linux color timings were inconclusive. Color requested 272 allocations
instead of 330. Index and guide retained their original counts.
The timing covers fresh style computation on an existing document.

The original paint pauses passed without recalibration on the combined
guest in debug and release on both hosts. V2 counted 16,960 then 49,600
pixels and v4 counted 13,120 then 45,760. Two fresh Apple builds
matched on the [remapped guest](decisions/139-apple-inputs.md) and
the other 66 rows agreed with `51a8ca1`. The ordinary [signed
composition](decisions/140-signed-evidence.md) matched both windows.
No worker lifetime, permissions, public script or network change.

The debug replay on each host also passed 488 engine tests and
both observation groups. In debug and release, each host passed
24 local guest tests across thirteen groups, 35 reader and 20 protocol
checks, the script supervisor and the separate interval test. Both
pinned MDN examples and all three new cases ran directly as well.
The three cascade report checks passed under ordinary and optimized
Python. Scoped Clippy, source checksums and the single-engine check
passed. These are fixture results only. The signed script observer
runs separately during full Mac verification.

## Reading queue controls

**2026-12-23 · Revision 0.90-reading-queue.1 · M5 · J01–J02, S03, R05–R09**

The [compiled queue](verification/script.md#reading-queue-controls)
uses a one-shot listener to start an interval. Class edits change CSS
variables. Compare the resulting text and every pixel with a fresh
script-free literal page after each task. A final-frame comparison
alone could miss reordering or an intermediate paint. The independent
renders cost more and stay in the test worker. All three new cases
run under the shared supervisor and Mac observer. No new shell,
session protocol, runtime script input or service operation.

A Linux trial with the combined DOM, timer and variable box sources
passed both profiles of the worker and timer tests. The three new
cases and both pinned MDN cases each exited zero. Scoped Clippy
passed. Under the existing debug strace filter each new case recorded
one execve and no other monitored call. This evidence covers only
the named operations. Repeat after integrating the CSS optimization.

## Offline DOM actions

**2026-12-23 · Revision 0.90-dom.1 · M5 · J01–J02, R03, R05, R08, S03**

[ADR 204](decisions/204-dom-actions.md) adds listener removal, once,
immediate stops and live classes to the compiled fixture worker. Store
registration records so a removed callback in a snapshot cannot run
even if added again. Reparse classes on demand to avoid keeping a cache
coherent with direct attribute writes. Share the [integration check](../crates/script/tests/supervisor/dom_actions.rs)
with the signed supervisor so both use the same deadline and silent
exit checks without a second process owner.

With the new check on `51a8ca1`, the unknown case returned 2. After registration, the compiled
checks returned 3 against the previous bindings. A conversion test also
returned 3 when contains read the attribute before converting its
argument. Convert first so a write during conversion is visible.

Linux x86-64 6.8.0-147-generic, Rust 1.88.0, one offline build job,
incremental compilation disabled. The [DOM action checks](verification/script.md#offline-dom-actions)
matched all seven interaction frames, including blue before replacement
and green after the new timer. Both refused invocations returned 2
and the compiled case returned 0, all silent. A seven-byte write
passed below and at the 1 MiB edit boundary. One byte over, neither
write dirtied the document and the remaining six bytes still worked.
The debug strace 6.8 summary showed one execve and no other selected
calls. This samples only the [listed calls](verification/script.md#offline-request-observation).

Debug and release each passed the single Cargo test `guarded_scripts`
with zero failures, ignores or filters. This includes the 47 original
status cases, both MDN pages among them, timer cancellation, measurements,
the new three invocations and session checks. Both profiles passed
`cargo clippy -p script --locked --offline --all-targets --all-features -- -D warnings`.
All five fixture pins, script rustfmt, the single-engine guard,
validation of 259 documents and staged whitespace checks passed.

No Mac, workspace-wide suite or live load here. Repeat the signed
supervisor on Apple Silicon. The Mac transfer observer has its own case
list. No change to session identity, worker lifecycle, VM or task
limits, dependencies, privileges, network policy or public gates.

## Virtual timer turns

**2026-12-23 · Revision 0.90-timers.1 · M5 · J01–J02, S03**

[ADR 205](decisions/205-timer-turns.md) keeps the running interval in
the virtual queue. Chaining timeouts would temporarily refund its slot
and lose the original handle. Reinsertion costs an ordered insert for
earlier deadlines but preserves the order of callbacks, rearming and
jobs. A zero interval can hold virtual time still. The existing turn
ceiling stops it. Neither the 100 ms task budget nor the two-second
watchdog changes.

On Linux x86_64 with Rust 1.88.0 and base `51a8ca1`, the new test
first saw unknown case status 2, then script failure 3 with the case
registered against the old queue. The [portable checks](verification/script.md#virtual-timer-turns)
passed in debug and release with one Cargo job at nice 12. The ten
turns produced `ZJT0KZJA1MB1C1D1A2PE2`. Both timer functions rejected unsafe inputs,
the interval stayed charged through the callback, and the retired
page released its DOM owner. The original worker suite also passed.

Both profiles passed two integration tests with no skips. Both reported
queue counts of 1,000, 1,000, 1,000, 1,001, 2,497 and 3,327 in the
[original probes](verification/script.md#script-limits-in-bytes-and-time).
The release loop interrupt maximum was 13,749 µs over the deadline.
Its eleven-sample median was 48 µs, below the 10 ms median limit.
Strict Clippy for the worker and both tests passed in each profile.
All five fixture hashes, rustfmt, the single-engine guard, 259 documents
and staged whitespace passed. Mac, signed probes and the full workspace
are separate checks. M5 still needs S1–S3. No change to reader scripting,
public access, IPC or permissions.

## Variable box values

**2026-12-23 · Revision 0.90-variable-edges.1 · M6 · X1, R05–R09, S03**

[ADR 207](decisions/207-variable-edges.md) applies the same bounded
custom property environment to sizing, margins, padding and border
styles and widths. The parser admits a pending value only when the
exact property supports unset. Preserve the token sequence for additive
sums. A string substitution could silently join a number and unit.

Before implementation 46 of the [48 local pairs](../tests/compat/variable_edges.md)
failed. Two malformed references were already ignored correctly.
Both Linux profiles then passed all 48 pairs, three extra controls,
487 library tests, ten allocation tests and all 592 separate pinned
observations. The style, declaration and specified sizes remained
232, 176 and 592 bytes. Both guest checks and the earlier logical edge
check passed with complete reply parity and independent pixels and
destinations. Strict scoped Clippy passed on both profiles.

Both profiles passed five of seven isolator library checks. The
unchanged v2 and v4 paint positions returned Output. Diagnostics
found 34,240 then 66,880 pixels at 6,093,000 fuel and 29,760 then
62,400 at 6,098,000 respectively. Leave integration to check the
combined guest. No change to runtime ceilings. The local corpus
now has 480 cases. The limit and guest controls add no rows.

## Cascade costs

**2026-12-23 · Revision 0.90-cascade.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

The [baseline profile](../benchmarks/results/cascade-profile.txt) at
`51a8ca1` showed selector work on repeated rows and the theme. The new
allocation control failed before implementation. Over the empty sheet,
eight siblings added 81 requests for 9,938 bytes and 8,192 added 32,817
for 2,530,610 bytes. [ADR 206](decisions/206-cascade.md) keeps two
vectors for one style pass and the first matching class outside the
set. Retaining both capacities costs space until the pass ends but
avoids allocating on each sibling without caching matching decisions.
Preserve the full selector and declaration order. With one matching
class, the same test now adds 52 calls and 7,698 bytes at both sizes.

The [paired comparison](../benchmarks/cascade.md#linux-results) used
two release captures on Linux x86-64 with Rust 1.88.0, one offline
job and nice 12. Both matched styles, media flags, sheet lookups,
picture callbacks, scenes and recovered RGBA at 1,024 and 320 px on
all eight pages. Median paired time on the wide theme fell by 166
and 185 µs. Index and guide kept identical allocation requests. Color
fell from 330 to 272 calls. Timing was noisy on all three ordinary
pages and the largest repeated tree. No general latency claim.

The [focused controls](verification/rendering.md#cascade-costs) in
debug and release each passed 146 CSS tests, 11 allocation tests and
17 native integration tests. All 192 selected local observations and
592 pinned observations passed, with zero skips. Computed, Declaration
and Specified measured 232, 176 and 592 bytes. Matching nested media
blocks added nine requests for 526 bytes at both sibling counts.

The optimized guest SHA-256 was
`3fa5eef468935dd7af7b3f045ec37914c115656b16f80b4038b4db3394be1e44`.
Both profiles passed all seven guest comparisons, including discovery,
media breakpoints and each style mask. Five of seven isolator library
tests passed in each profile. Both original [paint observations](decisions/071-paint-checkpoint.md)
failed with Output at 6,097,000 fuel for v2 and 6,102,000 for v4.
The diagnostics found 37,440 then 70,080 pixels at 6,033,000 and
32,960 then 65,600 at 6,038,000 respectively. Leave the positions,
5,000-unit second slice, acceptance checks and budgets unchanged.
Recheck on the integrated guest before reviewing either position.

Strict engine Clippy in both profiles, Rust formatting, shell syntax,
16 fixture and 24 WPT checksums, 19 benchmark report tests, the
single-engine guard, documentation and staged whitespace checks passed.
No Mac, full workspace or live page checks here. No dependency, gate
or permission change.

## Responsive verification

**2026-12-23 · Revision 0.89 · M6 · X1, B04–B05, R05–R09, S03**

At `a875c5d`, Linux and Apple Silicon each passed 487 release engine
library tests and 35 reader tests. The [local matrix](../tests/compat/README.md)
passed 432 cases, including 48 screen width queries. The separate
[pinned corpus](../tests/wpt/README.md#combined-observations) passed
592 observations. No skips. Reader zoom and late navigation use the
same logical width as reflow. The [packet checks](verification/renderer.md#responsive-packets)
verify selection of image names and visible targets without new
resource requests on resize.

Two clean Apple builds produced the same [remapped guest](decisions/139-apple-inputs.md)
and matched all other 66 rows from `4931bb7`. The separate
[signed composition](decisions/140-signed-evidence.md) matched both
windows. Both hosts missed the previous [paint samples](decisions/071-paint-checkpoint.md)
and reported identical diagnostics for each protocol.

With test positions at 6,097,000 and 6,102,000 fuel, both hosts
passed all seven isolator library checks in debug and release.
V2 grew from 24,320 to 56,960 painted pixels and v4 from 19,840
to 52,480. The same invocation continued for 5,000 units. No
runtime budget, retry behavior or pixel criterion changed.

Debug also passed all 487 engine tests, 432 local and 592 pinned
observations on each host. The two profiles each passed 35 reader,
20 protocol and 22 local guest tests across twelve groups, including
the resize case with a missing image. Scoped Clippy, offline audit
and benchmark archive checks passed. No live navigation or new
permission was involved.

## Responsive packets

**2026-12-23 · Revision 0.89-width-packets.1 · M6 · X1, R05–R09, S03, V01–V04**

[ADR 203](decisions/203-width-packets.md) threads the existing packet
width through all four protocols. The fixture runner originally
selected full.gif at 63 px and the narrow label at 64 px. The
[packet checks](verification/renderer.md#responsive-packets)
use the original GIF and hand-calculated colors, hits and reference
lists. Respect the style mask when choosing images and reuse the
same width when moving between bands. Resize has no authority to
collect a newly visible image. The missing pixel must remain white
until a separate discovery pass and an attachment supply that name.

Register the guest comparison in the serial suite. The 48 width
queries bring the [local matrix](../tests/compat/README.md) to 432
observations. Keep the 592 pinned observations independent.

On Linux, debug and release each passed 20 protocol checks and
three guest comparisons, including every policy at 63, 64 and 65 px.
Both profiles passed strict Clippy for the protocol library and
media guest test. The engine and protocol source matched the earlier
test checkout byte for byte. The guest's first image pixel was white
after a resize exposed the missing full image and red when supplied.
No wire format, runtime limit or lookup permission changed.

## Screen width queries

**2026-12-23 · Revision 0.89-media.1 · M6 · X1, R05–R06, R08–R09, F04, S03, V01–V04**

[ADR 201](decisions/201-media-width.md) evaluates media blocks before
indexing selectors. Rebuilding styles on a possible width dependency
costs a pass on resize, including some false positives, but avoids
retaining or checking conditions on each element. Separate sheet
collection from candidate selection and keep the whitespace mode with
its existing packing code to make room for the new API. Neither
widthless entry point activates media rules.

On `4931bb7` the new API was absent. With a temporary adapter to the
widthless pass, the initial [computed checks](../tests/compat/media_width.md)
passed 19 and failed 29 of 48 with zero skips. The rail, allocation
check and three of the first four policy and recovery tests caught the
missing dependency flag. Adding full-box hit checks initially failed
all 48 cases. The transparent link produced only its 56 px text run.
Give the archive a solid fill so the complete box enters the display
list. Keep both edge checks and leave transparent hits unchanged.

Linux x86-64 6.8.0-147-generic, Rust 1.88.0, one offline job.
The [debug and release checks](verification/rendering.md#screen-width-queries)
each passed 145 CSS tests, both native media tests, ten allocation checks
and strict engine Clippy. All 48 distinct rules passed at three widths
each with zero failures, skips, crashes or timeouts. The reading rail
reached 320, 280, 336 and 639 px with exact hits, cancellation and
replacement pixels. All four style policies preserved linked importance.

Computed, Declaration and Specified measured 232, 176 and 592 bytes.
At 8 and 8,192 items the ordinary linked rule used 39 calls for
8,730 bytes and 16,417 calls for 6,048,522 bytes respectively through
both APIs. The matching nested rule added nine requests and 526 bytes
at each size. These are synchronous style allocation requests only.

The rebuilt release guest had SHA-256
`c08dfc74816e5e52dd9ba6d62123da3bc95f588fe3f0afd0c743799e1d324c81`.
Both profiles passed five of seven isolator library checks. Both original
[paint observations](decisions/071-paint-checkpoint.md) failed with
`Output` at 6,021,000 fuel for v2 and 6,026,000 for v4. The automatic
diagnostics found 34 then 8,640 pixels at 6,089,000 fuel for v2 and
294 then 30,720 at 6,098,000 for v4 in both profiles. Leave both
positions and the 5,000-unit second slice unchanged. Recheck the
integrated guest before reviewing either position.

Rustfmt, the single-engine guard, documentation validation and the
staged whitespace check passed. No reader, protocol, guest test, WPT,
prior corpus, runtime budget, dependency, permission or public gate
changes. Caller integration and its guest coverage
remain separate. No Mac, live site or workspace-wide checks here.

## Reader media widths

**2026-12-23 · Revision 0.89-reader-width.1 · M6 · X1, B04–B05, N01–N02, R05–R09, S03**

[ADR 202](decisions/202-reader-width.md) uses one logical width for
the cascade and layout. A changed width on delivery follows the same
path as a resize of the displayed page, after ticket validation. Keep
ordinary styles and decoded pixels. Preparing all referenced bundled
pictures for a page with media rules can spend space on a hidden image
but keeps decoding off the main thread. Clear keyboard focus if the
ordered link targets change, even when the focused index still fits.

On `4931bb7` all three new [media tests](verification/rendering.md#reader-media-widths)
failed. Two kept the home link and one retained the only link after zoom.
The ordinary reuse control passed. An initial engine stub still missed
those three cases. A separate static layout check exposed whitespace
between image tags in the synthetic markup. Adjacent tags isolate the
fallback text from collapsed spaces.

Linux x86-64, Rust 1.88.0, one offline build job. In a private archive
of the base with the candidate engine sources and this reader, all 35
reader tests passed in both debug and release. The 400 px transition
changed the link at index zero, exposed two placements of one PNG and
painted the expected coral pixel. A stopped completion left the old
page installed. Strict browser Clippy on all targets with `--no-deps`
passed in both profiles. Scoped rustfmt, the single-engine guard,
documentation and staged whitespace checks passed.

The reader commit depends on the engine's `compute_for_width`. Repeat
against the integrated tree. No workspace-wide, protocol, guest or
Mac checks here. No fixture, shell, dependency, permission or gate change.

## Reading list and tab verification

**2026-12-23 · Revision 0.88 · M6, M7 · X1, D01, R05–R09, S03**

At `03f947f` both Linux and Apple Silicon passed 482 release engine
library tests. The [local corpus](../tests/compat/README.md) passed
384 of 384 cases. The three added groups cover functional selector
lists, font shorthand and logical edges in horizontal LTR layouts.
The [pinned corpus](../tests/wpt/README.md#combined-observations)
passed 592 of 592 observations separately. Neither group had skips.
The [tab checks](decisions/200-study-tabs.md) are an offscreen study.
The shipping window is unchanged.

Two fresh Apple builds produced the same [remapped guest](decisions/139-apple-inputs.md).
The remaining 66 rows matched `d52b878`. The separate [signed
composition](decisions/140-signed-evidence.md) matched two reference
windows and refused both mismatched callers. Both hosts missed the
two previous [test pauses](decisions/071-paint-checkpoint.md) with
identical partial fills in the offline diagnostic.

After moving only the two test positions, both hosts passed all seven
isolator library checks in debug and release. The first observations
at 6,021,000 and 6,026,000 fuel showed 26,240 and 22,400 painted pixels
respectively. V2 reached 58,880 pixels and v4 reached 55,040 after
the original 5,000-unit slice. The desktop tests still require a
single attempt, strict growth and an untouched white suffix.

Debug also matched all 384 local cases and the separate 592 pinned
observations. All 19 guest tests across the eleven local groups passed
in each profile, including both offsets and every style policy in the
[reading list](../tests/compat/directory.md#reading-list). Scoped
Clippy and the archive checks passed. No runtime limits, policy
permissions, dependencies or pinned sources changed.

## Reading list checks

**2026-12-23 · Revision 0.88-reading-list.1 · M6 · X1, R05–R09, V01–V04**

The [reading list](../tests/compat/directory.md#reading-list) joins
functional selectors, logical padding and font shorthand. Render the
same two links with both inline sources permitted, each permitted
alone and both blocked. A matching native and guest reply can conceal
the same layout error in both. Check every pixel and destination
against independent rectangles for offsets 0 and 13. The two offsets
and four source policies add no corpus rows.

The previous engine at `d52b878` returned 40 px for the first case
instead of 74. With the three candidate CSS changes applied together
in a separate Linux build, both directory tests and strict scoped
Clippy passed in debug and release. The integrated engine source
matched that test tree. Register the three new groups for the serial
guest run. Together they add 144 local observations for a total of
384, with the upstream 592 unchanged.

## Offscreen tab selection

**2026-12-23 · Revision 0.88-study-tabs.1 · M7 · D01, B01–B05**

[ADR 200](decisions/200-study-tabs.md) keeps one local reader per
tab. Reopening a chapter on every selection would lose the reader's
position. Retaining it costs one scene per tab. Only the selected
reader remains attached. No preference, history or reopen storage.

On Apple Silicon the [offscreen comparison](verification/shell.md#reader-chrome-study)
restored zoom and scroll and ignored retired controls in both ordinary
and private runs. A background delivery updated its rail title without
taking selection. Two readers with the same guide URL stayed distinct.
A fragment updated the committed location without a new delivery.
Leaving a pending chapter and closing a loading reader each preserved
the selected guide through late delivery.

Reviewed both new captures against the wide Field Notes reference.
The first row held the selected sheet, the address and article
matched it, and the Library appeared only in the ordinary window.
Both titles fit. The second run matched all 14 previous image hashes.
The study uses a wide rail with up to three readers. Compact and
overflow controls, real key focus and production adoption remain open.

## Functional selector lists

**2026-12-23 · Revision 0.88-selector-lists.1 · M6 · X1, R03, R05–R06, R08–R09, S03, V01–V04**

[ADR 197](decisions/197-selector-lists.md) reuses the cascade and
preorder sibling positions for compound alternatives. Keeping a bounded
predicate tree avoids expanding combinations, at the cost of checking
every candidate for selectors without a mandatory outer key. Only
positive lists forgive invalid arguments. Rejecting uncertain exclusions
also rejects some nested lists that a fuller parser could support.

On `d52b878` the [new matrix](../tests/compat/selector_lists.md) failed
all 36 accepted cases and passed all 12 rejections. The first edited
link measured 5 px instead of 9. Four of five new CSS tests failed.
The mask 0 guest and native bytes agreed, but both painted blue instead
of white at (10, 0). The independent pixel check caught the error.

Linux x86-64 6.8.0-147-generic, Rust 1.88.0, one offline build job.
The [debug and release checks](verification/rendering.md#functional-selector-lists)
each passed 140 CSS tests, two selector list tests, two each for attributes
and structural selectors, nine WPT tests and nine allocation tests.
All 48 new rows, the separate 48 attribute and 48 structural rows and
592 pinned observations passed without skips, crashes or timeouts.
All 24 WPT and 16 fixture checksums matched.

Computed, declaration and specified sizes remained 232, 176 and 592
bytes. The ordinary 8 and 8,192 sibling controls matched the baseline
at 31 requests for 7,706 bytes and 8,225 for 4,999,946 bytes respectively.
The structural rule added two requests and 224 bytes at each width.
The separate nested rule added 20 requests and 3,142 bytes over the
ordinary rule at both widths. Only style computation was measured.
No timing or peak memory claim.

Both profiles passed the guest test, including complete reply, title,
pixel and hit checks under all four masks with release guest SHA-256
`624077c320622b3a2fadb5aedc4c0796fbb370c060e57ec55eacac663e43784c`.
Each profile passed five of seven isolator library checks. Both original
paint observations failed with `Output` in both runs. V2 at 6,012,000 fuel reported
a diagnostic at 6,008,000 with 31,040 then 63,680 pixels. V4 at
6,017,000 reported 6,013,000 with 27,200 then 59,840 pixels.
Leave both open for integration without changing checkpoints or limits.

Scoped rustfmt, strict debug Clippy on the engine library, tests and
allocation example and the isolator library and selector list test,
the single-engine guard, 249-document validation and staged whitespace
checks passed. Suite registration and combined totals remain with
integration. No workspace-wide or Mac run. No gate changes.

## Font shorthand

**2026-12-23 · Revision 0.88-font.1 · M6 · X1, R05–R09, S03, V01–V04**

[ADR 198](decisions/198-font-shorthand.md) keeps the five typography
choices in one declaration. Applying separate entries would risk
changing the face when a required container width is unavailable.
Pass the borrowed element name through the cascade for rollback.
This adds an argument but avoids storing UA choices for every element
and preserves heading and code defaults. Keep the existing family
aliases, numeric weight threshold and typed line heights.

At `d52b878` the [new matrix](../tests/compat/font_shorthand.md)
missed all 24 valid values and retained all 24 invalid controls.
The four initial native controls failed and the guest gave 77 px
instead of 68 px with both inline sources enabled. An additional
control found the first parser accepted an unquoted `default` after
a recognized family. Reject that reserved identifier while retaining
quoted fallbacks.

Linux x86-64 6.8.0-147-generic, Rust 1.88.0, one offline job.
Debug and release passed all 48 rows without failures or skips, five additional
native controls, 135 CSS tests, nine WPT tests covering all 592
observations and eight allocation tests. All 24 WPT checksums matched.
The 64-bit computed, declaration and specified sizes were 232, 176
and 592 bytes. Ordinary allocation counts matched the prior controls
at 31 requests for 7,706 bytes with eight siblings and 8,225 requests
for 4,999,946 bytes with 8,192 siblings. Both profiles passed the
embedded guest test with complete v4 replies and all 4,608 pixels
and hits per mask under all four policies. The local release guest
had SHA-256 `cb045034cf0f99b3208908a7d4c29050f9246941fef7c71650717a18be4b8844`.
The 48 inputs match the documented rows in order. Strict Clippy passed
in both profiles for the engine library and both font test targets.
Rustfmt, the source guard, documentation and staged whitespace checks
passed.

Both profiles passed six of seven unchanged isolator library tests.
The v2 [paint checkpoint](decisions/071-paint-checkpoint.md) failed
with `Output` at 6,012,000 fuel. Its diagnostic reported 20,800 and
53,440 pixels at 6,008,000 plus 5,000. V4 passed at 6,017,000 plus
5,000 with 42,880 and 75,520 pixels. Keep both original settings and
repeat on the integrated guest. The earlier 240 local rows, combined
build, workspace suite and Mac checks were outside this run. No
permission, budget or gate change.

## Logical edges

**2026-12-23 · Revision 0.88-logical.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 199](decisions/199-logical-edges.md) maps the four margin and
padding shorthands and eight longhands onto physical slots in horizontal LTR.
Parsing a pair as one declaration keeps a bad second component from
overwriting the first side. Keeping separate logical winners until
layout would lose source order across the two sets of names. This
choice assumes fixed writing direction. Rollback can rebuild the
element defaults for a winning side to preserve the existing style
budget. No new layout path, dependency, permission or gate change.

With the new [local cases](../tests/compat/logical_edges.md) on
`d52b878`, Linux debug failed all 32 positive cases and passed the
16 rejection controls. Typed lengths and the calculation boundary
control failed too. The first nested document was 6 px tall instead
of 20. The 200 px guest with mask zero reported 21 px instead of 23.

On x86-64 Linux 6.8.0-147-generic with Rust 1.88.0 and one offline
job, [scoped checks](verification/rendering.md#logical-edges) in
debug and release passed 375 CSS, styled layout and paint tests, five
logical edge tests, seven box sizing tests, nine WPT tests and eight
allocation tests each. All 48 unique logical rows, the separate 24 box
sizing rows and 592 pinned observations passed in each profile with
no failures, skips, crashes or timeouts. The 16 fixture and 24 WPT
checksums matched. Computed, declaration and specified sizes remained
232, 176 and 592 bytes. Ordinary sibling checks still requested 31
allocations and 7,706 bytes at eight siblings and 8,225 allocations
and 4,999,946 bytes at 8,192. All six release viewport allocation
streams matched `d52b878` byte for byte over three warm-ups and 100
measured cycles each. These counts cover retained scroll, reflow and
paint. They give no timing or peak memory estimate.

Both host profiles passed the embedded guest test on the same release
module. All eight complete replies and 96,000 independent pixel and hit
pairs matched per profile. The [unmodified paint study](decisions/071-paint-checkpoint.md)
passed five of seven library tests per profile. V2 and v4 returned
Output at 6,012,000 and 6,017,000 fuel. V2 found 185 then 21,760 pixels from 6,024,000.
V4 found 137 then 17,600 from 6,029,000. These diagnostics leave
both tests failing. Keep the fixed checks for integration.

Strict scoped Clippy passed for both crates in both profiles.
Formatting, the single-engine guard, 249-document validation and
staged whitespace checks passed. No workspace suite, full local
corpus, Mac checks or live loads ran. Repeat the guest and paint
checks on the combined changes before updating aggregate evidence.

## Directory and layout verification

**2026-12-23 · Revision 0.87 · M6, M7 · X1, D01, R05–R09, S03**

At `d241d6a`, Linux and Apple Silicon each passed 477 release engine
library tests. The [local corpus](../tests/compat/README.md) grew
from 108 to 240 observations. All 48 structural selectors, 48 HSL
colors, 24 emergency wraps and 12 directory rows passed alongside
the original 108. The [pinned corpus](../tests/wpt/README.md#combined-observations)
remained separate at 592 passes. Neither group had skips. The
[offscreen start](decisions/196-field-notes.md) changes no app defaults.

The [Apple Silicon comparison](../benchmarks/row-cost.md#integrated-apple-silicon-comparison)
against `070da2c` recovered the repeated-row slowdown at both widths
in both runs. The 1,000-node median paired savings were 4.23–7.23 µs
and the 100,000-node savings were 0.60–1.13 ms. Ordinary pages gave
mixed results. On the isolated block change the color guest used
1.19–1.21% more fuel, while the other 14 requests used less. Allocation
counts and requested bytes matched across all 22 rows.

Two clean Apple builds agreed on the [remapped guest](decisions/139-apple-inputs.md)
and the remaining 66 rows matched `df839db`. The separate
[signed composition](decisions/140-signed-evidence.md) matched
both fixture windows and rejected mismatched callers. Both hosts
missed both previous [test pauses](decisions/071-paint-checkpoint.md)
and reported identical positions for the partial fills.

With the first pauses at 6,012,000 and 6,017,000 fuel, debug and
release on each host passed all seven isolator library checks.
V2 counted 20,480 then 53,120 pixels, v4 counted 16,320 then
48,960. Both used the original 5,000-unit second slice, strict growth,
same surface and all-white suffix. No runtime limit changed. The debug
reruns also matched the 240 local and 592 pinned cases. Both profiles
passed all 15 guest tests across the eight local groups. The archive
checks recomputed both Apple layout and callback comparisons.

## Directory rows

**2026-12-23 · Revision 0.87-directory.1 · M6 · X1, R05–R09, V01–V04**

The [12 directory examples](../tests/compat/directory.md) combine
a positional rule on an ancestor, hidden siblings, an attribute filter,
HSL backgrounds, inherited alignment and narrow wrapping. Use two
widths with one computed map per input. The six-digit guest control
checks every pixel and destination under all four style policies.

At `df839db` all 12 native rows missed. The guest returned one line
instead of two. With the structural, theme, wrapping and block edge
changes combined, Linux debug and release passed all 12 native rows,
the separate guest check and strict Clippy for both test targets.
Repeat these checks after integration. No runtime or permission change.

## Offscreen Field Notes

**2026-12-23 · Revision 0.87-field-notes.1 · M7 · D01, B01–B05**

The [start study](decisions/196-field-notes.md) opens one of three
bundled chapters through the existing reader. On Apple Silicon all
three committed their exact URL and title. Closing during delivery
retained the previous reader. A retired row and close action had no
effect on a later picker. The earlier eight captures matched their
previous hashes.

Reviewed the [wide start screen](design/start-light.png), the dark
private variant and both compact captures. The landscape retains
its proportions. The compact rows drop filenames while preserving
the numbers, titles and arrows. At 440 × 300 the list still fits
with 50 pt targets. Private captures omit the Library. No window
was shown. The production application is unchanged. D1 remains open.

## Structural selectors

**2026-12-23 · Revision 0.87-structural.1 · M6 · X1, R03, R05–R06, R08–R09, S03, V01–V04**

[ADR 192](decisions/192-structural.md) adds child positions to the
existing compound matcher. Count each sibling group once on descent
and retain the ordinal and total only along the open path. This avoids
both repeated searches and a document-wide index. The extra traversal
applies even when an admitted child predicate never matches. Parse
the raw bounded function body once to preserve signed integer syntax.
Reject unsupported forms as a list, including filtered nth-child.

On `df839db` with the new tests, all 32 valid rows failed and all 16
rejections passed. Four of five new CSS tests failed. The first edit
fixture lost empty transparent links. Giving them a white background
made the missing first-link hit observable at 19 px before implementation.
The initial allocation comparison underflowed because the unsupported
rule was dropped. Signed differences exposed the unequal candidate costs.

On x86-64 Linux 6.8.0-147-generic, Rust 1.88.0, one offline job,
the first debug pass matched all [48 local cases](../tests/compat/structural.md),
both native tests, 468 engine library tests and eight allocation tests.
The ordinary rule requested 31 allocations and 7,706 bytes at eight
siblings and 8,225 allocations and 4,999,946 bytes at 8,192, unchanged
from the baseline. The structural rule added two requests and 224 bytes
at either width. These counters exclude HTML parsing and give no peak
or timing estimate. Computed, declaration and specified sizes stayed
at 232, 176 and 592 bytes.

[Scoped checks](verification/rendering.md#structural-selectors) in
debug and release passed 126 CSS units, two structural and two attribute
tests, nine WPT tests and eight allocation tests. Both profiles matched
the same sizes and allocation counts, 48 structural cases, 48 attribute
cases and 592 independent pinned observations. No skips, crashes or
timeouts. All 24 WPT and 16 fixture checksums matched.

Both profiles passed both structural guest tests, including byte equality,
four masks, table stripes and exact pixel and hit checks. They used
the same release guest with SHA-256
`a3c96d08745d281974cf8acc327a4fb5436b44b22d4f3a254dc269d28d5bf4b7`.
Each passed five of seven isolator library checks. Both fixed paint
observations failed with `Output` at 5,991,000 fuel for v2 and 5,996,000
for v4. In both runs the diagnostic reported v2 at 5,971,000 with
26,240 then 58,880 pixels and v4 at 5,976,000 with 22,080 then 54,720.
Keep both failures open for integration. No checkpoint or limit change.

Scoped rustfmt, strict debug Clippy for engine library, tests and
allocation example and isolator library and structural test, the
single-engine guard, validation of 239 documents and staged whitespace
checks passed. Suite registration and aggregate counts remain with
integration. No Mac or workspace-wide suite, live pages, external
reference results, new permissions or gate change.

## HSL theme colors

**2026-12-23 · Revision 0.87-hsl.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 193](decisions/193-hsl.md) shares the existing color list parser,
alpha math and token substitution. Convert finite angles in their
original units to avoid overflow. Immediate conversion keeps paint and
style storage unchanged at the cost of losing sub-byte precision and
the original coordinates. Defer relative colors, missing components,
escaped angle units and HSL expressions.

On Linux 6.8.0-147-generic x86_64 with Rust 1.88.0 at `df839db` plus
the tests, all 24 literal and eight variable rows failed. All 16
rejections preserved the prior color. The first native border pixel
was black instead of green. The accepted raw and expanded budget cases
failed. Both guest tests saw black where the first mask and the
shallow depth control expected #00ff7f and #336699 respectively.

With HSL enabled, the first debug guest mask returned no destination
at (0, 4) for an empty transparent block. The
[decoration path](../crates/engine/src/styled/boxes/decoration.rs)
omits its surface without borders, padding or independent layout.
Added exact hex comparisons for clear and solid plain blocks and
used [linked flow roots](decisions/155-flow-root.md#margins-and-hits)
for the four masks. These guarantee full-box hits. No layout change.

An additional rounding check caught early division at 110°, 50%, 25%.
The red channel was 42 instead of 43. Keep both interpolation terms
on one scale through byte conversion. The regression now gives red
43, 43 and 42 at 109.999°, 110° and 110.001° without a tolerance.

After the fix, the [scoped checks](verification/rendering.md#hsl-theme-colors)
passed in debug and release. Each profile passed 125 CSS units,
three native HSL, three modern RGB, nine WPT and seven allocation
example tests. The [48 authored observations](../tests/compat/hsl.md)
and all 592 separate pinned observations matched with zero failures,
skips, crashes or timeouts. Computed, declaration and specified storage
stayed at 232, 176 and 592 bytes.

Both profiles passed seven isolator library, three HSL and five RGB
guest tests using the release module with SHA-256
`f09be96b5b31c80453812f8b36724271ff093fc657d9a2697cbe9779f9143885`.
The unchanged checkpoints saw 21,120 then 53,760 pixels on v2 and
16,960 then 49,600 on v4. All HSL guest replies matched native bytes.
Depth 257 returned the document refusal and a fresh shallow frame
matched the original. Fuel and final linear memory matched in both
profiles. No operation exhausted fuel.

| HSL guest requests in order | Fuel per request | Linear memory in bytes |
| --- | --- | --- |
| Plain block, clear hex and HSL, solid hex and HSL | 6,473,772 / 6,504,534 / 6,484,322 / 6,507,098 | 4,128,768 each |
| Flow roots, masks 0–3 | 6,989,137 / 6,760,524 / 6,814,225 / 6,554,619 | 4,128,768 each |
| One div before and after refusal | 6,787,315 each | 4,128,768 each |
| Depth 255 and 256 | 22,093,351 / 22,163,751 | 4,325,376 each |
| Depth 257 | 4,036,399 | 4,063,232 |

All six release viewport allocation streams matched `df839db` byte
for byte across three warm-ups and 100 measured cycles per workload.
A separate style-only allocation check matched equivalent RGB and HSL
declarations in both host profiles. One div requested 3,865 bytes
in 12 calls and 1,024 divs requested 1,977,736 bytes in 6,160 calls.
These are synchronous requests only. No timing or peak memory claim.

Both profiles passed scoped strict Clippy. Rustfmt, all 24 WPT and
16 fixture checksums, the single-engine guard, validation of 239
documents and staged whitespace checks passed. Suite registration
and combined local counts await integration. No workspace suite, Mac,
live loads, UI, permission or gate changes.

## Emergency text wrapping

**2026-12-23 · Revision 0.87-wrap.1 · M6 · X1, R05–R09, S03, V01–V04**

[ADR 194](decisions/194-overflow-wrap.md) adds an inherited choice for
overflow-wrap and its word-wrap alias. Take natural breaks first. Search
complete clusters on an overflowing fresh line using growing steps
and refinement. Scanning every prefix repeats the longest measurements.
Splitting up front would lose both kerning and the original run check.
Only anywhere affects the minimum width. Break-word can still split at
a definite used width. General Unicode segmentation remains open.

On `df839db` with the [authored tests](../tests/compat/overflow_wrap.md),
7 of 24 matched, all five initial native controls failed and the guest
returned unsplit heights of 24, 48 and 24 px in its depth, mask and
run controls. The first temporary typography field raised specified
storage to 600 bytes. Grouping the choice beside the other properties
restored 592. Computed, declaration and suspended flow sizes stayed at
232, 176 and 712 bytes. A malformed-value test initially closed its
own HTML attribute with a CSS quote. A separate float regression exposed
a stranded cluster at x = 30 in a fully excluded 30 px column. Clearing
the first cluster before choosing the slice restored the 30 px line
below the float.

[Scoped verification](verification/rendering.md#emergency-text-wrapping)
used Rust 1.88.0 on Linux x86-64 6.8.0-147-generic, one Cargo job and
locked offline inputs. In debug and release, 364 selected CSS, styled and paint
checks passed (102 filtered), along with 11 overflow-wrap, six alignment,
five mixed context, nine WPT and seven allocation tests. All 24 new
local rows and the independent 592 pinned observations matched. All
16 fixture and 24 WPT checksums passed. The 4,096-letter measurement
control counted 16,382, 20,477, 38,942, 58,364 and 55,295 bytes at
capacities 1, 3, 127, 2,049 and 4,095. This counts callback input,
without a timing claim. All six ordinary release allocation streams
matched the base with three warm-ups and 100 measured cycles apiece.
Combined stdout SHA-256 was
`1941b024bb2fb197e2dd3507d9ce9793d5994cc364089807015db82bf2435dcb`.

The first run control expected 64 lines. The pinned serif kern table
subtracts 76 design units for each pair of ones. At 20 px, 69 fit
in 640 px, giving 60 lines and the observed height of 1,440 px.
The three [guest tests](../crates/isolator/tests/overflow_wrap.rs)
passed on both host profiles with the same release guest. Complete
native v4 replies matched under all four masks and at both offsets.
At 4,096 scalars the guest used 25,329,362 fuel and 4,194,304 bytes of
linear memory. At depth 256 it used 18,230,859 fuel and 4,456,448 bytes.
The next scalar failed Layout and the next depth failed Document.
Both recovered on new requests. Guest SHA-256 was
`83a11dc17acbace0b6dbad97389ffe7cd086d6e5aa20b15f9e1ef90c136958f8`.

Both host profiles passed five of seven isolator library checks.
The unchanged [fixed paint checks](decisions/071-paint-checkpoint.md)
failed with Trap at 5,991,000 fuel on v2 and 5,996,000 on v4.
Diagnostics found v2 at 6,011,000 with 36 then 8,640 pixels and
v4 at 6,020,000 with 296 then 30,720. Keep both open for integration.
Scoped strict Clippy passed in both profiles. Rust formatting,
the single-engine guard, 239-document validation and staged
whitespace checks passed. No Mac, signed build, workspace suite or
live page. No permission,
dependency, checkpoint, budget, scripting, public access or gate change.

## Block edge costs

**2026-12-23 · Revision 0.87-row-cost.1 · M6 · R05–R06, R08–R09, S03, V01–V04**

[ADR 195](decisions/195-row-cost.md) checks the packed
units at block entry and reads just the bottom margin on close. The
[Linux study](../benchmarks/row-cost.md) compares against `df839db`.
Expanding pixel edges to tagged lengths first gave mixed timing results.
Using the coefficients directly avoids those temporaries. A mixed side
still requires the current width. No change to computed storage, text
flow, resource budgets or gates.

In the [two full Linux comparisons](../benchmarks/row-cost.md#linux-results)
all four 1,000-node paired medians fell. The [fresh process runs](../benchmarks/row-cost.md#fresh-process-pairs)
saved 18.15 µs at 1,024 px and 16.84 µs at 320 px across 20 pairs
of processes. At 100,000 nodes the two full comparisons disagreed on
direction at both widths. No general speed claim. Both captures matched
all scene and frame bytes, all 22 allocation rows and 16 guest replies.
Guest linear memory matched throughout. Fuel fell on 14 requests.
Color rose by 391,765 units wide and 392,549 narrow, about 1.2% each.
The new archive test initially assumed no increases. It now checks both
exact increases, reductions elsewhere and the unchanged budgets.

The [scoped checks](verification/rendering.md#block-edge-costs) ran on
x86-64 Linux with Rust 1.88.0. The new tests first failed to compile
against missing accessors. Debug and release each passed 363 selected
engine units, 23 integration tests including 24 local rectangles,
12 page patterns and 592 separate WPT observations, strict engine
Clippy and three guest integrations. Depth refusal, recovery and
the four policy masks held.

Both host profiles used release guest SHA-256
`7a0a99b9ec3c7d20dad178b07dddfde12b2af2517d71fb468c82c0f29b52f052`.
Each passed five of seven isolator library tests. Both fixed paint
checks failed with `Output`. Diagnostics at 5,971,000 fuel on v2 saw
31,680 then 64,320 pixels. At 5,976,000 on v4 they saw 27,840 then
60,480. These readings do not pass the original checks. Leave them
open for integration without recalibration.

Formatting, 16 fixture and 24 WPT checksums, 17 paint and seven short
benchmark tests, the single-engine guard, documentation and staged
whitespace passed. No workspace suite, Mac run in this worktree,
signed build, public load or change to permission decisions.

## Local compatibility verification

**2026-12-23 · Revision 0.86 · M6, M7 · D01, X1, R05–R09, S03**

At `d4e4da3` both Linux and Apple Silicon passed 463 release engine
tests, the [108 local observations](../tests/compat/README.md) and
the [592 pinned controls](../tests/wpt/README.md#combined-observations).
No skips. The two tallies have different origins. Both hosts passed
the embedded guest cases, 31 reader tests, compiled MDN delegation
and three broker preflight checks. The [two fresh builds](decisions/139-apple-inputs.md#combined-renderer-replay)
changed only the guest row. The dependency comparison stayed identical.
Both windows in the [signed build](decisions/140-signed-evidence.md#combined-build-at-d4e4da3)
matched 2,097,152 RGBA bytes. No change to browser access or privileges.

The [isolated Mac comparison](../benchmarks/short-layout.md#apple-silicon-replay)
saved 4.7–7.0% in ordinary measurement callbacks. Whole-page timings
were mixed. The 1,000-node full layout regressed in all four Mac
comparisons. The [integrated replay](../benchmarks/short-layout.md#integrated-comparison)
confirmed the cost on repeated rows. All output bytes and allocation
requests matched. Keep the CPU regression open.

Both previous [paint positions](decisions/071-paint-checkpoint.md)
missed the fill on both hosts. After changing the test-only first
positions, Linux and Apple Silicon debug and release passed all seven
checks and observed 22,720 then 55,360 pixels on v2 and 18,560 then
51,200 on v4. The second slice, pixel requirements and runtime limits
stayed unchanged. Debug also passed 463 engine tests, both corpora
and the six local embedded cases on each host. The [M7 study](decisions/191-reader-chrome.md)
remains a separate offscreen executable.

## Local page patterns

**2026-12-23 · Revision 0.86-page-patterns.1 · M6 · X1, R05–R09, V01–V04**

The [12 combined patterns](../tests/compat/README.md#page-patterns)
exercise the existing selector, sizing and line paths together. Eleven
failed on the selector and sizing build before alignment. After adding
alignment all twelve matched at 320 and 160 CSS px. The single
start-aligned control matched both builds. Reusing styles across widths
checks the percentage basis. Constant text advances isolate layout,
while a [separate interpreted toolbar](../crates/isolator/tests/page_patterns.rs)
checks pixels and destinations with actual style restrictions.

Both Linux profiles passed 16 native tests covering 108 local cases
and nine WPT tests covering the original 592. No omissions. Six
release guest tests passed, including the mixed toolbar under four
masks. The mixed guest and scoped strict Clippy also passed in debug.
The [serial suite](../tests/isolated.sh) now requires all four
local guest groups. No source fixture, permission or budget changed.

## HTML attribute selectors

**2026-12-23 · Revision 0.86-attribute.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V02**

[ADR 187](decisions/187-attributes.md) extends the compound matcher.
A required attribute name costs an extra index but keeps unrelated
elements out of attribute-only rules. Balanced tokens protect quoted
commas and brackets. Limit repeated comparisons per arm and retokenized
bytes per group. The former unsupported `p[attr]` list now has a
positive regression. Its missing-value counterpart remains a rejection.

On x86_64 Linux 6.8.0-147-generic with Rust 1.88.0, the initial run on
`070da2c` with the [authored tests](../tests/compat/attributes.md)
failed all 36 valid rows and passed the 12 rejections. The active
link occupied 20 instead of 70 px. The specificity, token separation,
budget and allocation controls also failed before implementation.

[Scoped checks](verification/rendering.md#html-attribute-selectors)
in each profile passed 114 CSS units, two native tests, nine WPT tests and
seven allocation example tests. All 48 local rows and all 592 separate
pinned observations matched. Style and declaration sizes remained
232 and 176 bytes. Allocation requests matched when the word test
scanned one or 8,192 preceding words. All 24 WPT and 16 fixture
checksums matched.

Debug and release both passed the guest test for discovery, pixels and
hits under all four v4 masks. Both used the same release guest with
SHA-256 `aabdde8899d2fb2b79636ea1b2ee23823f1b9abccb17504d52326e5fc89c6a65`.
Each passed five of seven isolator library checks. Both fixed paint
pauses missed. The failure diagnostic reported v2 at 6,020,000 fuel with
125 then 16,320 pixels and v4 at 6,025,000 with 74 then 11,840.
Both checkpoints remain unchanged and open for integration.

Scoped formatting, strict debug Clippy for engine library, tests,
viewport allocation example and isolator library and attribute test,
the single-engine guard, validation of 228 documents and staged
whitespace checks passed. No Mac, workspace suite or external rendering.
No network, scripting, UI or gate change.

## Box sizing

**2026-12-23 · Revision 0.86-box-sizing.1 · M6 · X1, R05–R09, S03, V01–V04**

[ADR 188](decisions/188-box-sizing.md) keeps computed lengths and applies
one content conversion to definite axes before layout and image ratio
transfer. Converting earlier would bake percentage padding into reusable
styles. Pairing axis tags costs a lookup and holds the 64-bit computed
style at 232 bytes. Declarations stayed at 176. Keeping the choice inside
the dimensions aggregate initially grew temporary specified state from
592 to 600 bytes. Grouping it with the other choices restored 592.

At `070da2c`, 20 of [24 local rectangles](../tests/compat/box_sizing.md)
differed. A full-width form reached 332 px at 320 px. In a separate
control a 60 px image painted 60 by 30 px inside its edges. With
border-box those results are now 320 px and 50 by 25 px respectively.

The [focused Linux checks](verification/rendering.md#box-sizing) used
Rust 1.88.0 on x86-64, one job and locked offline builds. Both debug
and release passed
349 selected engine tests, seven sizing tests, five mixed layouts, one
nested replay and nine WPT tests. The 24 authored rows and 592 pinned
observations all passed separately. The four masks matched native replies.
The depth test reached 256, rejected 257 and recovered. The two guest
tests and five other interpreter tests passed. Strict scoped Clippy
passed in both profiles. Rust formatting, 16 fixture and 24 WPT checksums,
the single-engine guard, documentation and staged whitespace passed.

All six release allocation streams matched the base byte for byte
(three warm-ups and 100 measured cycles each). Their concatenated SHA-256
was `1941b024bb2fb197e2dd3507d9ce9793d5994cc364089807015db82bf2435dcb`.
This measures retained viewport requests, excluding style construction,
timing and peak memory. On the release guest, the mask runs consumed
5,844,085–6,671,841 fuel and 4,194,304 bytes of linear memory. At depth
256 the guest consumed 17,253,951 fuel and 4,325,376 bytes. No ordinary
request exhausted fuel.

Both host profiles used the same 3,491,813-byte release guest with SHA-256
`73951b558ac45363cfc4f7a89b6f43c8b09c5cb25b46c75e9e74b33dbd9b980c`.
Both existing partial paint positions failed with `Output` in each profile.
The v2 diagnostic at 5,976,000 fuel saw 30 then 8,320 pixels. The v4
diagnostic at 5,985,000 saw 290 then 30,400. Leave both original checks
open for integration. No checkpoint, budget, dependency or gate changes.
No workspace suite, Mac, signed build, external rendering or public load.

## Reader chrome study

**2026-12-23 · Revision 0.86-chrome.1 · M7 design only · D01, B01–B05, B08–B10**

Compared [Field Notes and Ribbon](decisions/191-reader-chrome.md) using the
same real offline article. The frontend and design reviews informed a
pine sidebar at wide sizes and a compact tab selector with separate
private status. The illustrated start page is a mockup. The active
location and previous page remain distinct from a failed destination.
The first mock review caught a compressed PNG and a missing caption.

Both [offscreen AppKit runs](verification/shell.md#reader-chrome-study)
passed on Apple Silicon with Rust 1.88.0. After comparing the first
eight screenshots with the mockups, added second lines to crowded
tabs and removed the unavailable compact sidebar toggle. Reviewed all
eight revised captures in light and dark at 2× backing scale. At
staged tree `8d776cca7218efd60d2c0459e2fead422f8cf2a9`, the sidebar
button preserved the committed URL and changed the page width from
820 to 1,044 pt and back. A long fragment retained its complete value
and room for the origin at minimum width.

No normal window, profile, clipboard, network or permissions changed.
The other controls in this study are visual samples. D1 requires
real keyboard and accessibility flows and the remaining browser surfaces.

## Horizontal text alignment

**2026-12-23 · Revision 0.86-text-align.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 189](decisions/189-text-align.md) keeps five inherited values and
positions each completed horizontal LTR line once, after float exclusions.
That preserves one origin for continuation decoration, text, hits and
images. Shifting text alone would miss those other surfaces. Count
pre-wrap suffixes independently of joined paint styles, at the cost
of an extra prefix measurement on some soft breaks. A forced pre-line
break initially missed 4 px of padding when dropping a separator.
Counting the retained edges before emission restored the link boundary.

At `070da2c`, 4 of [24 local fragments](../tests/compat/text_align.md)
matched and the wrapped link control missed its hit. The first version
of the line builder widened a suspended context from 712 to 720 bytes.
Borrowing the style and using a one-word outside marker handle keeps
the two suffix counts within 712 bytes. Computed styles and declarations
remain 232 and 176 bytes. The line-height byte stores both tags, with
no changes to the float or box tags.

On x86-64 Linux with Rust 1.88.0, locked offline and one Cargo job,
[debug and release](verification/rendering.md#horizontal-text-alignment)
each passed 324 CSS and styled library checks (125 filtered), six
text alignment tests, five mixed contexts, nine WPT tests and six
viewport allocation controls. All 24 authored fragments and separately
all 592 pinned calls passed with no failures or skips. A [local allocation
comparison](../tests/compat/text_align.md#allocation-control) using the
existing counter gave identical 1,261 calls and 345,372 requested bytes
for each alignment in both profiles. This covers one synthetic reflow
per value, without timing or peak memory evidence.

In both host profiles the release guest passed both alignment tests.
It matched native replies under all four masks,
including every pixel and link in the 100 × 40 frame and overlapping
rows after a 10 px offset. Full 4,095 and 4,096 scalar runs rendered,
4,097 produced a layout refusal and the next valid request recovered.
The guest SHA-256 was
`7e4fea8062536871370e2e02fcd88a79ffa60f54a290129533fc1ac54210e1c2`.

Five of seven isolator library checks passed in each profile. Both [fixed paint
observations](decisions/071-paint-checkpoint.md) failed with `Output`
at 5,968,000 fuel for v2 and 5,973,000 for v4. The review diagnostic
found 193 then 22,080 pixels at 6,004,000 for v2 and 145 then 17,920
at 6,009,000 for v4. The earlier 720-byte prototype also missed both
pauses. Diagnostic positions do not pass the failed checks. Leave
calibration and all budgets unchanged and repeat after integration.

Strict engine and scoped isolator Clippy passed in both profiles,
as did formatting, all 16 fixture and 24 WPT checksums, the single-engine
guard, documentation and staged whitespace checks. No workspace-wide
suite, Mac verification, live loads, new dependencies, permissions
or gate changes. Keep public access, scripting and distribution disabled.

## Short line measurement

**2026-12-23 · Revision 0.86-short-layout.1 · M6 · R06–R09, S03, V01–V04**

[ADR 190](decisions/190-short-layout.md) leaves the admission rules,
font tables, layout order and scalar limits intact. Wait until a
candidate qualifies before borrowing or initializing the prefix.
Measure standalone printable bytes once, continuing into mixed text
with the original glyph and pen at the first miss.

The [profile and trials](../benchmarks/short-layout.md#profile) at
`070da2c` put 39.77% of index samples in four font routines.
Deferring the prefix alone passed eight focused debug tests but gave
mixed layout results. A shared per-byte pen passed 39 focused tests
yet increased index callback time 18–39%. Retain the separate advance
loop and allow inlining at the cost of potential code growth. Starting
mixed words again from zero would repeat work after a late accent.
The continuation passed 39 focused tests including late misses.

In [two Linux captures](../benchmarks/short-layout.md#linux-results)
short Latin layout saved 3.0–7.5%. Index, guide and color callback
replay saved 7.2–17.6%. Their layout medians fell too, with most
changes inside paired dispersion. At 100,000 nodes all four paired
medians rose within dispersion. Both captures matched
85,527,647 scene and frame bytes, 22 allocation rows and 16 complete
guest replies. Fuel fell 0.71–5.16% at unchanged linear memory.

On Linux with Rust 1.88.0, the [scoped checks](verification/rendering.md#short-line-measurement)
passed 271 engine and four protocol window tests plus strict engine
Clippy in each profile. Release passed three embedded page tests and
all nine text packets, including the 32-byte refusal for 4,097 scalars.
The 17 historical and four new benchmark checks passed. Rustfmt, the
single-engine guard, documentation and staged whitespace checks passed.

**Open.** With the unchanged release guest build procedure, each host
profile passed five of seven isolator library tests. Both
[fixed paint observations](decisions/071-paint-checkpoint.md) returned
`Output` at the revision 0.85 positions. The built-in failure diagnostic
reported 32,000 then 64,640 pixels at 5,956,000 fuel on v2 and 27,840
then 60,480 at 5,961,000 on v4. Neither is a pass. No calibration,
budget, fixture or gate change. Repeat on the combined guest and
[compare the same local trees on Apple Silicon](../benchmarks/short-layout.md#reproduction).
No Mac, signed worker, full workspace or live run here.

## Placement verification

**2026-12-23 · Revision 0.85 · M4, M6 · R04–R09, S01–S04, V01–V04**

The [Mac replay](../benchmarks/scene-storage.md#apple-silicon-replay)
confirmed the 16-byte scene reduction and identical savings per case
across both platforms. Both runs agreed across 19 common streams,
the mixed layers case and 19 guest observations. The change trades
some additional guest fuel on 12 cases for smaller native scenes.

At `475d31b` Linux passed 954 workspace tests and 64 service and guest
checks. Mac verification passed 1,055 Rust tests. The separate ad hoc
debug two-service client failed after package validation. Release and
two isolated debug replays passed. The failure remains unexplained.
[Fixture diagnostics](decisions/161-service-seal.md#diagnosing-a-failed-fixture)
now distinguish typed session and commit failures from content
mismatches without reporting arbitrary errors or changing deadlines.

At `7e63eac` both hosts passed 445 release engine tests, the independent
[nested replay](decisions/186-flow-replay.md), five mixed layouts, all
592 pinned CSS observations and 31 reader tests. Two [fresh builds](decisions/139-apple-inputs.md#combined-renderer-replay)
agreed on the guest. All other compiler rows and the source comparison
were unchanged. The [ordinary signed session](decisions/140-signed-evidence.md#combined-build-at-7e63eac)
matched both windows and 2,097,152 RGBA bytes. Both services rejected
the mismatched callers.

Both prior [paint pauses](decisions/071-paint-checkpoint.md) missed
the fill. At the revised first positions all seven checks passed on
Linux and Apple Silicon in debug and release. Both saw 18,880 then
51,520 pixels on v2 and 14,720 then 47,360 on v4. The same hosts passed
445 debug engine tests and the 11 combined guest positioning, float
and mixed tests. Each ad hoc Mac profile passed seven frame comparison
controls, verified the four embedded constraints and delivered the
expected URL, title and 1,048,576 bytes in the two-service study.
Production readiness, trust decisions and all runtime budgets remain
unchanged.

## Nested float replay

**2026-12-23 · Revision 0.85-flow-replay.1 · M6 · R04–R09, S03, V01–V02**

[ADR 186](decisions/186-flow-replay.md) checks both nesting directions
on `475d31b`. An earlier float forces a new row at double zoom. The
inline origin moves from (94, 12) to (30, 24). Editing fixed to absolute
and restoring fixed preserved the image index, first ID, source link
order and fresh paint after cancellation. An independently calculated
[band](verification/rendering.md#nested-float-replay) catches shared
native and guest mistakes at the cost of a second small fixture.

All four masks gave the expected image placement, inert gap and
document height. The band from row 20 matched every pixel and hit
through row 51. The final permitted row was hittable at 1,048,576 px
content height. One more row returned a layout refusal. A fresh valid
request succeeded.

On x86-64 Linux with Rust 1.88.0, locked offline and one Cargo job,
both host profiles passed the native replay, nine corpus tests
([592/592 unchanged observations](../tests/wpt/README.md#combined-observations),
zero skips), five position tests, three float tests and seven isolator
library tests. On the same release guest the v2 paint samples were
8,640 and 41,280 pixels and v4 gave 4,800 and 37,440. Release also
passed all three mixed-context guest tests. Strict Clippy passed on
both changed test targets in both profiles. Formatting, fixture and
corpus checksums, the single-engine guard, documentation and staged
whitespace checks passed. No runtime, gate, budget or corpus change.
Repeat after integration. No Mac, full workspace or live page run.

## Scene storage

**2026-12-23 · Revision 0.85-scene-storage.1 · M6 · R06, R08–R09, S03, V01–V04**

At `475d31b` the new 64-bit ceiling failed with a 152-byte scene.
[ADR 185](decisions/185-scene-storage.md) shares the slot for temporary
origins and final fixed ranges. A box would add a request to populated
scenes. The tag keeps empty placement allocation-free at the cost
of a phase check. Float exclusions remain independent. On Linux the
scene fell to 136 bytes, a flow from 344 to 328 and a suspended atomic
layout from 728 to 712. Items remained 112 bytes and origins 48.
The shifted clip regression passed before and after the change.

Two [release comparisons](../benchmarks/scene-storage.md#linux-results)
matched exactly. All three engines matched 105,451,827 bytes across
19 complete scene and frame streams. All 38 allocation counts and
ordinary requests matched. Compared with `475d31b`, each nested
layout saved 64–16,256 bytes, leaving 160–36,544 above `4acc212`.
The separate 32-float case matched 1,971,392 scene, frame and hit
bytes and saved 4,160 bytes at each width with 964 calls. All 15
original guest replies and four mixed masks matched native. Guest
memory was unchanged. Fuel rose in 12 of 19 requests, by at most
0.108%. No timing or live heap measurement.

The [fixed paint checks](decisions/071-paint-checkpoint.md) failed
with `Output` in both host profiles at the original 5,975,000 and
5,980,000 fuel. The diagnostic for v2 saw 38,400 then 71,040 pixels
at 5,971,000. For v4 it saw 34,560 then 67,200 at 5,976,000.
Two [complete paints](../benchmarks/scene-storage.md#complete-paint-control)
per build matched 307,266 bytes per wire. Neither the final frames
nor the diagnostics pass the failed observations. Calibration, limits
and gates remain unchanged. Recheck after integration.

In [debug and release](verification/rendering.md#scene-storage)
on x86-64 Linux with Rust 1.88.0, each host passed 251 library tests
for styled layout, layout and paint (194 filtered), five mixed tests
and nine corpus tests. All 592 observations matched with zero skips.
The same release guest passed nine integration tests for floats,
positioning and mixed contexts plus five other isolator library
checks per profile. Strict scoped engine and isolator Clippy passed
in both profiles. Formatting, 16 rendering and 24 WPT checksums,
the single-engine guard, documentation and staged whitespace checks
passed. No workspace suite, Mac, signed build or public load.

## Full display sample

**2026-12-23 · Revision 0.84 · M4, M6 · X1, R04–R09, S01–S04**

Linux and Apple Silicon at `88ac377` matched all [592 observations](../tests/wpt/README.md#combined-observations)
without skips. The four former skips use Rust equivalents of the
computed display assertions, including successive edits to one parsed
target. No upstream script runs in that suite. This result describes
the selected sample. General positioning and float placement remain
outside the [tested subset](decisions/183-float-flow.md#scope-and-conflicts).

Both hosts passed 442 release engine tests, five mixed cases, nine
corpus tests, all embedded integration tests, 31 reader tests, the
compiled MDN delegation fixture and three broker preflight checks.
All seven paint checks passed in both host profiles without changing
either observation. The v2 counts were 8,640 then 41,280 pixels.
The v4 counts were 4,800 then 37,440. Each host passed the 17 benchmark
report checks under normal and optimized Python.

Two [fresh compiler builds](decisions/139-apple-inputs.md#combined-renderer-replay)
matched. Only the remapped guest row changed and the dependency
comparison remained byte-identical. Both windows in the
[signed session](decisions/140-signed-evidence.md#combined-build-at-88ac377)
matched 2,097,152 RGBA bytes, and the two caller controls passed.
The [service review](decisions/184-service-contract.md)
leaves selection, fresh execution and accounting open. No network,
certificate refresh, public access or distribution gate changed.

## Position and float integration

**2026-12-23 · Revision 0.84-position-float.1 · M6 · X1, R05–R09, S03, V01–V04**

All [592 pinned observations](../tests/wpt/README.md#combined-observations)
matched with no skips in Linux debug. Each of the four trigger groups
uses the same [17 assignments and reset checks](../crates/engine/tests/wpt/affected.rs).
The upstream JavaScript stays inert. These are computed observations
on a fixed sample. [Float placement](decisions/183-float-flow.md)
and [automatic positioning](decisions/182-position-flow.md) have
separate limits. The combined cascade removes floats from absolute
and fixed boxes before inheritance. It contains descendant floats
inside a positioned parent so transparent areas still block hits.

Linux debug passed 442 engine tests, five mixed layout cases, nine
corpus tests, 31 reader tests and the controlled MDN event worker.
The original 320 × 1,616 pixel expectation now places the final tile
in the fourth row. Both source checksums and scoped strict Clippy
passed. The release guest passed nine targeted tests including a
style mask that switches an overlay into a float. Both unchanged
paint positions passed. The v2 counts were 8,640 and 41,280 pixels.
The v4 counts were 4,800 and 37,440 pixels.

Compared with `4acc212`, all 19 [nested and ordinary cases](../benchmarks/nested-cost.md)
matched 105,451,827 scene and frame bytes. The 38 allocation rows
kept the same call counts. Ordinary byte counts matched. With extra
position and exclusion state, nested layouts requested 224–52,800
additional bytes. At 128 grids and 2,048 rows the increase was 14,112
bytes. The guest used 232,179,804 fuel and 8,781,824 linear memory
bytes there. All 15 guest replies matched native. No gate changes.

## Fixed link input

**2026-12-23 · Revision 0.84-fixed-input.1 · M6 · R09, V04**

At 2× zoom and 100 CSS px scroll the first click test opened the link
beneath the fixed link. Focusing the fixed link reset scroll to zero.
The [reader](decisions/182-position-flow.md#reader-input) now clips and
undoes zoom before the scene chooses which items move with scroll.
The first visible link fragment determines whether scrolling can reveal
the target. Existing document links still scroll into view.

Linux debug and release each passed all 31 reader tests, the fixed
scroll and clip replay, and strict engine and browser Clippy. These
are offline event tests with a synthetic scene. No UI or permission
change, application launch or public request.

## Managed service review

**2026-12-23 · Revision 0.84-service-contract.1 · M4 · A03, S01–S04**

[ADR 184](decisions/184-service-contract.md) compares the documented
lifetime and identity contracts of XPC, ExtensionFoundation and
BrowserEngineKit. A client can receive another reference to the same
process. The reviewed interruption callbacks do not carry final CPU
or peak memory. The existing offline studies remain separate. Keep
the current architecture and production gates unchanged.

Reviewed public Apple references against `4acc212`. Documentation,
formatting, the single-engine guard and diff checks passed. No runtime
experiments, SDK changes, grants, publisher refresh or public page loads.

## Automatic positioned boxes

**2026-12-23 · Revision 0.84-position-flow.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

Five new Linux regressions failed on `4acc212`. A styled span stayed
inline, and positioned content consumed sibling space. Cascade alone
then passed the keyword checks but still gave the auto box 100 px
instead of 64 px and inflated the sibling fixture to 104 px instead
of 60 px. [ADR 182](decisions/182-position-flow.md) uses one source
plan and an iterative work list for independent sizing. A recursive
walk per descendant would repeat measurements. Sparse fixed ranges
keep per-item storage unchanged at the cost of larger temporary scenes
and range lookups. Separate inline entry code keeps traversal below
the module limit. A test initially expected a click through the last
4 px of a transparent positioned parent. The revised case verifies
the inert region and the underlying link on both outer edges.

The [allocation probe](../benchmarks/README.md#viewport-allocation-requests)
matched all 624 output lines against `4acc212` on x86-64 Linux with
Rust 1.88.0, one Cargo job, incremental builds off, locked and offline.
That covers three warm-ups and 100 samples each of index, guide,
color and 1,000, 10,000 and 100,000 nodes. All twelve [scene and frame
comparisons](../benchmarks/compact-edges.md#reproduction) matched
312,483,160 bytes. No timing, mixed-context allocation or Mac claim.

Debug and release each passed 322 library tests filtered to CSS,
styled layout and CPU paint (100 filtered out), plus five mixed-context
tests. Computed styles used 232 bytes and declarations 176 bytes.
The [first guest checks](../crates/isolator/tests/position.rs) passed
in both host profiles, including four style masks, image discovery,
hit boundaries, 12-row band offsets and depth and text limits. Both
original [paint observations](decisions/071-paint-checkpoint.md) failed
with Output. The diagnostic saw 298 then 31,040 pixels for v2 at
5,983,000 fuel and 254 then 27,200 for v4 at 5,988,000.

Both profiles passed all 15 focused position tests after adding the
retained-edit case, with 408 other tests filtered out. At 100 and
60 px, each edit and clear matched a fresh scene and every RGBA byte
at 14.5 px scroll. Strict engine Clippy passed for library and tests.

The [final checks](verification/rendering.md#automatic-positioned-boxes)
passed all nine WPT tests and all three position guest tests in each
host profile. [Display](../tests/wpt/README.md#display-selection)
matched 273 of 275. Both groups on lines 187–188 passed 17 display
assertions each, with position set and both declarations cleared on
one target per group. Across 592 original observations, 590 matched
and only the two float groups were skipped. No known or unexpected
failures, crashes or timeouts in the corpus. All 24 WPT and 16 fixture
hashes matched. Package formatting, strict scoped Clippy in both
profiles, the single-engine guard, validation of 222 documents and
staged whitespace checks passed.

After adding inline origins and transparent hit surfaces, the final
release guest SHA-256 was
`3cd5d74e5f93178d3a214c829b910583317ba71ac5318dd2a54fe5f86f235019`.
In both host profiles five isolator library tests passed and the
two existing paint checks failed with Output at 5,975,000 and
5,980,000 fuel. The v2 diagnostic observed 32,640 then 65,280
pixels at 5,951,000 fuel. The v4 diagnostic observed 28,800 then
61,440 at 5,956,000. Both remain failures. No recalibration here.
Recheck both after integration. No workspace-wide suite, Mac,
live loads or script execution. The [limits](decisions/182-position-flow.md#limits-and-rollback)
include automatic insets and native viewport scroll only. The v4
offset still selects a document band. No change to permissions,
public access or distribution.

## Horizontal floats

**2026-12-23 · Revision 0.84-float-flow.1 · M6 · X1, R04–R09, S03, V01–V04**

At `4acc212` the four new placement cases failed. The first linked
line started at 0 instead of 30 px. [ADR 183](decisions/183-float-flow.md)
keeps the side independent from display, in two free bits beside the
trim flags. Reuse the iterative intrinsic pass for auto widths and
place complete margin boxes in source order. Ordered changes on each
side recover width when one of several floats ends. This costs local
tree storage and avoids stepping through arbitrary pixel heights.

The first placement passed those cases but missed a float starting
inside a taller line and allowed a following block background to hide
a floated link. Check crossed bands once the line height is known and
defer the floating items until the owning context closes. Keep text
indices in source order. The first list check exposed an inside marker.
Use the existing outside marker after blockification. The next debug
run passed 323 engine tests selected by `css:: styled:: paint::`.
The [inert MDN replay](../crates/engine/src/styled/tests/floats/replay.rs)
matched six 2,068,480-byte frames with four columns, including the
last tile at (236, 308). Update the independent rectangle in the
[compiled control](../crates/script/src/page/delegation.rs). Preserve the
full frame, original source, event trace and permissions. No script ran.

The [float callers](../tests/wpt/README.md#display-selection) now use
the original target and ordered attribute changes. Both full sequences
passed separately before counting. The initial release guest passed
three float tests and seven isolator checks in both host profiles,
including all four style masks, image discovery, scrolled bands, v2/v4
equality with native, and the limits at depth 256 and 4,096 scalars.
At the unchanged pauses v2 observed 201 then 22,720 filled pixels,
v4 203 then 23,040. These initial readings predate the marker fix
and transfer of an isolated float's item buffer.

On x86-64 Linux with Rust 1.88.0, one job, locked and offline, the
[final checks](verification/rendering.md#horizontal-floats) passed
325 engine library tests (100 filtered), five mixed tests and nine WPT
tests per profile. The 592 selected calls and rows gave 590 matches,
two positioning skips, zero known or unexpected failures, crashes or
timeouts. Display accounted for 273 of 275. All 24 WPT, 16 rendering
and five worker fixture checksums passed. Computed and declaration
sizes remained 232 and 176 bytes.

The [12 release comparisons](../benchmarks/compact-edges.md#reproduction)
matched all 312,483,160 bytes against `4acc212`. Direct release
`viewport-alloc` output agreed byte for byte on index, guide, color,
1,000, 10,000 and 100,000 nodes (three warm-ups and 100 samples each).
These count ordinary scroll, reflow and paint requests after cascade.
No float allocation or timing claim.

Both profiles passed all three float tests with the rebuilt release
guest (SHA-256 `706020a9b4cc5ed26b1048999de2bbeba10c4c19d124458c9584ccd8d40c10e7`).
Both failed the two [fixed paint checks](decisions/071-paint-checkpoint.md)
with `Output` at 5,975,000 and 5,980,000 fuel. Five other isolator
library tests passed per profile. The unchanged diagnostic observed
193 then 22,080 pixels for v2 at 5,979,000 and 196 then 22,400 for v4
at 5,984,000. Leave calibration and runtime limits unchanged. Recheck
both observations after integration.

Strict Clippy passed on the engine library and tests and the isolator
library and float tests with `paint-checkpoint` in both profiles, and
on the release Wasm module. Formatting, single-engine, documentation
and staged whitespace checks passed. No workspace-wide, Mac, signed,
live, script worker or UI checks. The compiled tile control still
needs separate event verification. No public, script or distribution
gate changes.

## Nested layout verification

**2026-12-23 · Revision 0.83 · M4, M6 · X1, R05–R09, S03, V01–V04**

The [Apple Silicon replay](../benchmarks/nested-cost.md#apple-silicon-replay)
isolated scene reuse at `7706800` from the computed line-height change.
The 2,048-row page in 128 grids took 1.84–1.85 ms at 1,024 px, down
from 26.14–26.70 ms. Both runs preserved 105,451,827 bytes. Native
allocation totals differed slightly across platforms, with identical
savings. All 15 guest observations matched Linux, including the two
baseline fuel stops. All 17 report tests passed on Linux in ordinary
and optimized Python.

At `19b5be5`, Linux compared the 19 combined scenes and frames with
`0428ff9` using the same probe. All bytes matched. All 38 paired
allocation rows reproduced the original Linux counts. Each of the 15
candidate guest replies matched the corresponding native frame. The
two cases that exhausted fuel before the optimization now used
229,240,185 units for 128 grids with 2,048 rows and 63,835,314 for
128 inline blocks with 512 rows. These counts include the combined
renderer changes. No fuel ceiling or runtime policy changed.

Linux and Apple Silicon each passed 408 release library tests, five
mixed layout tests, nine corpus checks, the embedded guest tests and
three broker preflight checks. The [592 observations](../tests/wpt/README.md#combined-observations)
now have 588 matches and four scripted display skips. The original
[paint positions](decisions/071-paint-checkpoint.md) failed on both
hosts. At the revised positions both profiles on both hosts passed all
seven checks and observed 20,480 and 53,120 filled
pixels for each protocol.

The [two clean compiler builds](decisions/139-apple-inputs.md#combined-renderer-replay)
agreed and only the remapped guest row changed. The dependency
comparison stayed byte-identical. The [signed composition](decisions/140-signed-evidence.md#combined-build-at-19b5be5)
matched 2,097,152 RGBA bytes, rejected both incorrect callers and
preserved failure handling, Stop, style policy and Back. No public
access, publisher refresh, production launch or trust decision changed.

## Computed normal line height

**2026-12-23 · Revision 0.83-line-normal.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

At `0428ff9` the new equality regression failed because `normal`
and `1.2` produced identical computed styles. [ADR 180](decisions/180-line-normal.md)
retains a keyword, full factor or resolved length through inheritance
and keeps used pixels for layout. A pixel comparison cannot identify
the keyword, especially with zero-size fonts or saturated products.
The style owns the value after the parent is gone. Moving the type
and coefficient into the map removes the temporary ancestor factor.
Packing each existing edge tag into four bits costs unpacking on
access and preserves the coefficient precision and range flags.

The initial 35 focused debug tests passed, including changes of font,
cascade priority and inherited line advances. Compared with the base,
all 12 [native comparisons](../benchmarks/compact-edges.md#reproduction)
matched 312,483,160 bytes. Direct release `viewport-alloc` output matched
byte for byte on index, guide, color and the 1,000, 10,000 and 100,000
node fixtures, with three warm-ups and 100 samples each. The counters
cover scrolling, reflow and repaint after style computation. No timing
or allocator claim outside those stages.

On x86-64 Linux with Rust 1.88.0, one job, locked and offline, debug
and release each passed 281 engine library tests filtered to `css::`
and `styled::` (125 filtered out), plus nine WPT tests. Computed styles
and declarations remained 232 and 176 bytes. All 625 edge tag combinations
round-tripped. The [31 line-height calls](../tests/wpt/README.md#line-height-selection)
matched, including computed line 24 over 17 px and both controls
with equal used pixels. The 592 original observations gave 588 matches,
four scripted display skips and zero known or unexpected failures,
crashes or timeouts. Both checksum lists passed (24 WPT and 16 fixture files).

Both host profiles passed all five [page style tests](../crates/isolator/tests/page_style.rs)
using the same release guest. All four masks agreed with native and
explicit-length frames, including link boundaries. The separate typed
style checks distinguished normal, normal, factor 1.2 and 48 px in
mask order while every used height was 48 px.

Both [fixed paint checks](decisions/071-paint-checkpoint.md) failed with
`Output` in both profiles. Five other isolator library checks passed.
The unchanged v2 diagnostic at 5,986,000 fuel observed 28,160 then
61,440 pixels. The v4 diagnostic at 5,991,000 observed 28,480 then
61,760. These readings do not pass the fixed observations at 6,050,000
and 6,055,000. Keep calibration unchanged and repeat on the integrated
guest. No changes to runtime limits, permissions or gates.

Strict Clippy passed in both profiles for engine library and tests and
isolator library and `page_style` with `paint-checkpoint`. Formatting,
the single-engine guard, documentation and staged whitespace passed.
No workspace-wide suite, Mac or signed runs, public loads, script
execution, CSSOM or UI work.

## Nested scene placement

**2026-12-23 · Revision 0.83-nested-cost.1 · M6 · R06, R08–R09, S03, V01–V04**

At `0428ff9` the new translated placement control passed, but the
buffer ownership check failed on the first run vector. In the initial
Linux release probe, nesting the same 512 linked rows under one, 32
and 128 grids requested 1,831,760, 7,980,296 and 26,604,952 bytes per
layout. All three measured 1,024 strings. At 128 inline levels requests
reached 51,210,168 bytes. The first transfer trial
passed the two placement controls and requested 2,256,360 bytes at
128 grids. With one, eight and 32 mixed groups it still requested
1,590,612, 2,560,988 and 5,740,956 bytes. Each one-item flex row
split off its full item list. The first layer assertion missed the
grid's transparent hit surface. Check it explicitly between the
background and child paint, as confirmed on the base.

[ADR 181](decisions/181-nested-cost.md) transfers child storage and
rotates a single flex layer in place. Keep explicit translation for
fractional offsets and rebasing for earlier runs. This retains work
at each such level but avoids changing rounding or text indices.

On x86-64 Linux, Rust 1.88.0, one job, offline and locked, both
profiles passed 207 engine tests filtered to `styled:: paint::`
(194 filtered out), five mixed tests and nine WPT tests. No change
to observations, masks or skips. Both host profiles passed the two
mixed tests with the release guest. In release the five selected
isolator suites passed 18 tests including 96 operations, with no
fuel exhaustion. The 32-level mixed test used 20,817,812 fuel and
4,325,376 linear memory bytes. Engine library and test Clippy and
release Wasm module Clippy passed with warnings denied.

Both profiles passed five isolator library checks and failed both
fixed paint checks with Output. The [complete controls](../benchmarks/nested-cost.md#paint-and-depth-controls)
matched all 307,266 bytes per wire. The unchanged diagnostics found
27,840 then 60,480 pixels at 6,018,000 fuel for v2 and 6,023,000 for
v4. Keep both original pauses and recheck after integration.

Two clean-build [paired captures](../benchmarks/nested-cost.md#linux-results)
matched 105,451,827 scene and frame bytes each. At 128 grids with
512 linked rows, both widths requested 4,370 allocations totaling
2,256,360 bytes. Wide layout saved 9.02 and 16.76 ms by paired median.
At 32 mixed groups the final flex change brought requests down to
2,070,940 bytes. All six ordinary controls retained allocation counts
and bytes. Their timings were noisy. All 15 guest replies matched
native on each pass, including both inputs that exhausted fuel on
the base. No ceiling changed.

Strict release Clippy passed for the selected isolator library and
tests. Both standalone probe configurations passed strict Clippy.
All 16 timing report tests, 16 fixture hashes, 24 WPT hashes, format,
shell syntax, single-engine, documentation and staged whitespace
checks passed. No Mac, signed, live, workspace-wide or UI checks.
Recheck both failed paint observations on the combined renderer.
No permission, trust, public loading, script or distribution changes.

## Display verification

**2026-12-23 · Revision 0.82 · M4, M6 · R04–R09, S01–S04, V01–V04**

Linux and Apple Silicon at `61ae755` each passed 399 release engine tests, three
mixed-layout tests, nine corpus tests, the embedded integration tests
and three broker preflight checks. The [592 observations](../tests/wpt/README.md#combined-observations)
gave 587 matches and the same five skips. Both host profiles on each machine passed all
seven isolator checks. The [paint study](decisions/071-paint-checkpoint.md)
observed 20,480 then 53,760 filled pixels on v2 and 20,800 then 54,080
on v4. Only the two fixed first positions changed. The second slice
and ordinary guest limits stayed fixed.

Both [clean compiler replays](decisions/139-apple-inputs.md#combined-renderer-replay)
changed only the guest row. Linux reproduced the preceding dependency
comparison byte for byte. All 27 evidence checks passed in ordinary
and optimized Python. The separate [signed build](decisions/140-signed-evidence.md#combined-build-at-61ae755)
matched 2,097,152 RGBA bytes across two windows and the original
direct imports. Its two caller refusals provide fixture evidence only.
Production launch binding, authenticated certificate publication dates
and reuse permission remain open. No publisher access or gate change.

## Mixed container layout

**2026-12-23 · Revision 0.82-display.1 · M6 · X1, R04–R09, S03, V01–V04**

The three display families add 48 matches to the previous 539.
Across [592 calls and rows](../tests/wpt/README.md#combined-observations)
the Linux debug run matched 587 and skipped five. Four scripted
position and float calls and the computed line-height keyword remain
unobserved. All 24 fixture checksums matched. No display gap exceptions
remain. Keep the [fixture layout limits](decisions/176-flex-flow.md#placement-and-limits)
separate from declaration coverage.

The first combined run panicked when the flex cursor passed children
to a grid without opening it. [Shared row entry](decisions/176-flex-flow.md#grid-items-inside-a-flex-line)
now uses the assigned flex width. All three native mixed tests passed
in debug and release. The nested image used one lookup per layout.
Linux debug passed 399 library tests, nine WPT tests and strict engine
Clippy. The release guest passed 15 selected layout tests and scoped
strict Clippy. At 32 alternating table, flex and grid levels the reply
matched the single group, using 20,904,750 fuel and 4,325,376 memory
bytes. The caption fixture matched ordinary lines at both offsets
under every mask, including destination checks at every pixel.

The old fixed paint study passed five checks and failed both partial
frames. [ADR 071](decisions/071-paint-checkpoint.md) records the two
diagnostics and the proposed earlier observations for both hosts.
No runtime limit, fixture byte, permission or public gate changed.

## Implicit grid rows

**2026-12-23 · Revision 0.82-grid-flow.1 · M6 · X1, R04–R09, S03, V01–V04 · Paint checkpoints open**

[ADR 177](decisions/177-grid-flow.md) uses the existing iterative
measurement and placement passes. A stack of local rows keeps direct
margins separate and delays decoration until the track height is known.
Grouping by rendered text instead of individual DOM nodes preserves
whitespace and boxless links. Auto-height grids place rows as they
finish. Definite heights need temporary scenes for surplus distribution.
Keep explicit tracks and general Grid alignment deferred.

At base `67d91f5` all six initial geometry cases failed and the declaration
check rejected display-valid line 19. The first implementation passed
those cases. An additional auto-margin test exposed an over-wide link.
Reusing measured content bounds centered the 54 px box in 100 px
and retained wrapping in 34 px. All eight spellings matched independent
stacked scenes and pixels at 320 and 1024 px after cancellation.
At depth 256 the test measured the text twice, once per traversal.
Forty alternating table and grid levels used one image lookup.

On x86-64 Linux with Rust 1.88.0, one job, locked and offline, debug
and release each passed 248 engine library tests filtered to `css::`
and `styled::` (125 filtered out) and all nine WPT tests. Computed and
declaration sizes remained 232 and 176 bytes. The [592 observations](../tests/wpt/README.md#combined-observations)
gave 555 matches, 32 known failures, five skips and no unexpected results,
crashes or timeouts. All 16 Grid calls matched. The remaining gaps
cover Flexbox and table roles. No changes to inputs or control styles.

Both profiles passed all four [grid guest tests](../crates/isolator/tests/grid.rs)
on the same rebuilt release module using `--features cost-probe` and
one test thread. All 18 native and guest replies matched, including
four masks, discovery, image pixels, stretched hits, both wires and
the scrolled band. One and 254 grids used 6,777,741 and 24,877,862
fuel with 4,128,768 and 4,521,984 bytes of linear memory respectively.
The 4,096-scalar case used 91,072,236 fuel and 5,046,272 bytes.
Depth 257 and 4,097 scalars returned document and layout refusals.
No fuel exhaustion. These are fixture observations only.

The [release comparisons](../benchmarks/compact-edges.md#reproduction)
matched 312,483,160 bytes across all 12 scenes and frame streams against
`67d91f5`. Direct `viewport-alloc` output matched byte for byte on all
six workloads, including three warm-ups and 100 samples per case.
No timing claim. Scoped strict Clippy passed for engine library and
tests and the isolator grid cost test. Formatting, fixture and WPT
checksums, single-engine guard, shell syntax, documentation and staged
whitespace passed.

Both [fixed paint checks](decisions/071-paint-checkpoint.md) failed
with `Output` in each profile. The other five isolator library checks
passed. On the final guest the v2 diagnostic at 6,056,000 fuel observed
26,560 then 59,840 pixels. The v4 diagnostic at 6,061,000 observed
26,880 then 60,160. These are diagnostic positions only. Leave
calibration unchanged and recheck both on the integrated build.
No workspace-wide suite, Mac, signed checks, public loads, UI,
scripting, release or permission changes.

## Table wrappers and tracks

**2026-12-23 · Revision 0.82-table-roles.1 · M6 · X1, R04–R09, S03, V01–V04**

[ADR 178](decisions/178-table-roles.md) extends sparse grid repair,
column sizing and top captions. An atomic span carries the formatted
table through ordinary wrapping and run-in movement. Using the shared
visit stack keeps nested measurements local. The column ranges and
suspended caption boxes cost extra storage only on table paths.

On Linux from `67d91f5`, the declaration control and five new geometry
checks failed before implementation. The first depth fixture counted
wrappers alone and hit the parser limit at the image. Include the
image in the 256-element boundary. No change to the limit. The first
guest test build needed an explicit module path. The initial fixed
paint observations failed for both protocols. Keep calibration unchanged.

The first 57 focused checks and nine corpus tests passed in both
profiles. A separate counter then measured the outer word twice and
the cell word four times for a single inline table. Restrict the extra
intrinsic pass to flow roots because the table already has both bounds.
The regression now records one outer measurement and three inside.

On x86-64 Linux with Rust 1.88.0 and one Cargo job, both debug and
release passed 59 engine tests filtered by `table:: atomic combined
run_in css::display_tests calculated_colors_fit`, nine WPT tests and
six [guest checks](../crates/isolator/tests/table/roles.rs) with
`--features cost-probe --test table -- --test-threads=1 --nocapture`.
Computed and declaration sizes remained 232 and 176 bytes. The
[592 observations](../tests/wpt/README.md#combined-observations) gained
16 matches for a total of 555, with 32 known Flexbox and Grid failures
and five skips. No unexpected result, crash or timeout.

The rebuilt guest matched native scans and pixels under all four masks,
including ignored images, caption placement and link edges. One and
253 nested inline tables used 7,456,321 and 40,393,250 fuel and
4,128,768 and 5,046,272 linear memory bytes respectively. All 30
guest operations matched across profiles without fuel exhaustion.
Compared with `67d91f5`, all six release `viewport-alloc` outputs and
12 [scene and frame streams](../benchmarks/compact-edges.md#reproduction)
matched exactly (312,483,160 stream bytes). Formatting, strict Clippy
for engine library and tests, protocol library and isolator table test,
fixture and WPT hashes, single-engine guard, documentation and staged
diff checks passed.

Both profiles passed five of seven isolator library tests with
`paint-checkpoint`. The unchanged v2 and v4 pauses returned `Output`.
The [diagnostics](decisions/071-paint-checkpoint.md) saw 16,640 then
49,920 pixels at 6,056,000 fuel on v2 and 16,960 then 50,240 pixels
at 6,061,000 on v4. These remain failures. Recheck both on the
integrated guest. No workspace-wide suite, Mac or live loads. No
change to HTML defaults, permissions or safety gates.

### Grid and table integration

Blockifying an inline table as a grid item retains its table wrapper.
Treating it as an ordinary block would separate captions from their
rows. The [mixed fixture](../crates/engine/src/styled/tests/combined.rs)
checks the top caption, cell and next row at two widths through a
boxless parent. Linux debug passed 384 engine tests and nine corpus
checks, including 255 display matches, 16 known Flexbox failures and
four skips. Scoped strict Clippy passed. Combined guest and paint
verification follow after the remaining display work.

## Styled layout setup

**2026-12-23 · Revision 0.82-flow-cost.1 · M6 · R05–R09, S03, V01–V04**

At `67d91f5`, ordinary styled pages read every computed style twice
before placement. The [baseline profile](../benchmarks/flow-cost.md#profile-before-selection)
put setup below 2% of median elapsed layout on the largest generated
tree. [ADR 179](decisions/179-flow-cost.md) combines the searches
without retaining state across calls. An eager version reduced visits
but narrow 100,000-node setup rose in both paired captures. Dropped
that version. Only roles that need the source plan now update table
and atomic flags. This trades some early exits on dense mixed pages
for a single pass over the caller's current styles.

On x86-64 Linux the [paired comparison](../benchmarks/flow-cost.md)
found 0.82–1.12 µs lower setup at 1,000 nodes and 320 px across four
captures. Narrow 100,000 changed direction. No whole-layout gain
established. Both full captures matched 82,945,473 bytes each and all
20 allocation rows matched. All 13 report tests passed in ordinary and
optimized Python.

The new tests failed to compile before the preflight type existed.
In debug and release, all 149 [styled tests](verification/rendering.md#styled-layout-setup)
and 21 serial embedded tests passed. The nine [v4 text packets](../benchmarks/metrics-speed.md#guest-correctness-controls)
matched in release, including the 4,097-scalar refusal. The rebuilt
3,386,161-byte guest (`9d39e8b759b9743879e428c97c270752499ec57568b8ad0e6abe8bb10b094b93`)
passed the import-free smoke check. The combined command reached its
800-second limit during the debug paint diagnostic after v4 had failed.
Separate complete debug and release runs each failed the two
[fixed paint checks](decisions/071-paint-checkpoint.md) with `Output`.
Both mode 2 and mode 8 reported no adjacent partial frames in range.
Five other checks passed in each profile. The same debug
host sources with the original `67d91f5` guest passed all seven and
reproduced the original counts. Two [full fuel comparisons](../benchmarks/flow-cost.md#guest-paint-diagnostics)
matched both entire replies with 102,547 fewer units per operation.

Rust formatting, strict engine library and test Clippy in both profiles,
the single-engine guard, documentation and staged whitespace checks
passed. No workspace suite or Mac run. Repeat the paired Mac comparison
and review both fixed observations on the integrated guest. Calibration,
permissions, resource ceilings and public gates remain unchanged.

### Single scan on Apple Silicon

The [paired Mac runs](../benchmarks/flow-cost.md#apple-silicon-full-layout)
compared `0946148` with `67d91f5`. Both preserved all frame, scene
and allocation outputs. At 320 px the 1,000-node case saved 1.75
and 1.73 µs. Mixed text slowed in the second run. All 14 report
tests passed in ordinary and optimized Python. The integrated scan
keeps implicit grids on the intrinsic pass and uses the existing
table probes for inline wrappers.
Linux debug passed 387 engine tests, nine corpus checks and scoped
strict Clippy on the combined grid, table and single-scan changes.

## Single-line flex

**2026-12-23 · Revision 0.82-flex-flow.1 · M6 · X1, R04–R09, S03, V01–V04**

[ADR 176](decisions/176-flex-flow.md) adds a horizontal row on authored
styled fixtures. Share box child discovery with table repair and the
existing intrinsic pass with atomic boxes. This keeps anonymous groups
and image results stable across sizing and placement. Sorting shrink
thresholds costs temporary storage but avoids rescanning every sibling
at each minimum. Delay decoration until line height is known so stretched
links include gaps and later overlapping items paint last.

On Linux at base `67d91f5`, the new declaration check failed at valid
line 40 and four native fixtures exposed ordinary flow. A later image
case placed the next item at 50 px instead of 60 px. Keep the image's
natural minimum through intrinsic percentage sizing.

Before splitting out the shared decoration code, both profiles passed
132 targeted engine tests, nine corpus tests and two guest tests. The
fixed paint checks failed in each profile. The v2 diagnostic reported
212 then 23,680 pixels at 6,104,000 fuel and v4 reported 215 then
24,000 at 6,109,000. Separate edge paint from block sizing so a
transparent item can keep its whole hit area without changing the
ordinary inline policy.

On x86-64 Linux with Rust 1.88.0 and one Cargo job, the final source
passed 133 engine tests in each profile (CSS, flex, atomic, table,
combined and run-in), all nine corpus tests, three serial embedded
flex tests and strict Clippy for engine library and tests and the
embedded flex target. Computed and declaration sizes remained 232
and 176 bytes. All [592 observations](../tests/wpt/README.md#combined-observations)
remained selected. The 16 flex matches bring the total to 555 with
32 known failures, five skips, no unexpected changes, crashes or
timeouts. The 1,024-item row required 2,048 word measurements.

The guest matched native scans, frames and hits under all four masks.
The release cost probe passed all three cases. At 254 containers it
used 25,479,400 fuel and 4,521,984 bytes of linear memory. The highest
values were 72,162,287 and 4,980,736 at 4,096 scalars. No fuel
exhaustion. The next depth and scalar count returned document and
layout refusals respectively.

Against `67d91f5`, all 12 [comparison streams](../benchmarks/compact-edges.md#reproduction)
matched, including HTML, scenes and pixels at both widths, 312,483,160
bytes total. The six [allocation streams](../benchmarks/README.md#viewport-allocation-requests)
matched byte for byte across three warm-ups and 100 samples each.
Used the release example and the runner's row checks directly on both
builds. No timing or peak-memory comparison. Fixture and WPT hashes,
formatting, isolated script syntax, single-engine guard, 214 documents
and staged whitespace passed.

**Open.** Both [fixed paint observations](decisions/071-paint-checkpoint.md)
trapped on the final guest in both profiles, with the other five
checks passing. Diagnostics found 195 then 22,080 pixels at 6,100,000
fuel on v2 and 197 then 22,400 at 6,105,000 on v4. Recheck after
integration. No calibration, permission, dependency, UI or gate
changes. No full workspace, complete isolation suite or Mac run.

## Integrated display contexts

**2026-12-23 · Revision 0.81 · M4, M6 · R04–R09, S01–S04**

Linux debug passed 361 engine tests, nine corpus checks and strict
engine Clippy. The mixed guest cases matched the native renderer. The
[592 pinned observations](../tests/wpt/README.md#combined-observations)
gained 34 atomic flow-root, 16 table and 18 ruby matches. The combined
count is 539 matches, 48 known display failures and five skips.
The remaining 48 calls cover 16 each for Flexbox, Grid and unsupported
table roles. The corpus measures declaration and computed values.
Separate tests cover representative layout and interaction behavior.

The [Mac measurements](../benchmarks/metrics-speed.md#apple-silicon-comparison)
isolate `b268255` from the layout changes. Both captures matched
82,945,473 scene and frame bytes. The wide combining case saved 2.67
and 2.71 ms within pairs. Wide Latin and several short controls slowed.
All ten report tests passed on Linux in ordinary and optimized Python.

At `cb13957` Linux and Apple Silicon matched the same CSS counts
and passed 361 release engine tests, nine corpus tests, 26 embedded
style tests and three preflight tests. Both [remapped builds](decisions/139-apple-inputs.md#combined-renderer-replay)
matched. Only the guest digest changed, and the dependency comparison
remained byte-identical. The [ordinary signed session](decisions/140-signed-evidence.md#combined-build-at-cb13957)
matched 2,097,152 RGBA bytes with the original direct link sets.

The old [paint observations](decisions/071-paint-checkpoint.md) failed
on both hosts. After adjusting only the two fixed test positions,
both debug and release observed 21,120 then 54,400 pixels on v2 and
21,440 then 54,720 on v4. All seven isolator checks and scoped strict
Clippy passed on both hosts. Both Mac signing modes in each host
profile reproduced the same single-use 307,266-byte XPC frame and
refused reuse. These fixture results do not prove timely exit or
production launch safety. All 55 maintenance tests ran offline.
No publisher refresh or browser permission change.

## Development XPC renderer

**2026-12-22 · Revision 0.81-signed-xpc.1 · M4 · A03, R08–R09, S01–S04**

At staged tree `2ea092c091a07fe15f4d62d3aaacac13c6e8ba3a`, the
[development pair](decisions/175-signed-xpc.md) verified the service
signature, embedded responsible rule, caller requirements and exact
guest placement. The service contained the interpreter and guest, so
no second executable lookup was needed. The client also checked the
signed bundle against its sealed service role and hash before connection.
This still assumes a trusted bundle through activation.

Both debug and release on Apple Silicon matched all 307,266 bytes and
received the empty spent receipt for the same activation. The ad hoc
reference passed in both profiles too. All five evidence checks passed
on Linux and Mac in ordinary and optimized Python. No live page,
credential change, grant, production adoption or distribution. Fresh
exit, cancellation and terminal accounting remain open.

## Snapshot return time

**2026-12-22 · Revision 0.81-restore-clock.1 · M4 · F03, S04**

The [offline read](decisions/170-ct-window.md) now takes a clock so
verification work cannot silently carry a snapshot past a date cutoff.
New tests cover CT and CRL expiry during a read, malformed clocks,
rollback and the order of both observations around issuer checks.
Apple Silicon and Linux passed all 55 tests in ordinary and optimized
Python using disposable state. Linux strace reported zero network system
calls. The review remains empty. No publisher access,
new trust source or change to the daily refresh limit.

## Protocol-specific paint checks

**2026-12-22 · Revision 0.81-paint-review.1 · M4, M6 · S03, V01–V04**

A page-packet change can move one fill without moving the other.
Reuse the [bounded diagnostic](decisions/071-paint-checkpoint.md)
on each failed unit test with its own packet, mode and pause.
The diagnostic always fails the test. The signed workers still make
one fixed attempt each. No guest, time budget or acceptance change.

On Linux, all seven checks and strict scoped Clippy passed in debug
and release. On Apple Silicon all seven release checks passed. Both
protocols on both hosts observed 15,680 then 48,960 painted pixels.
In a disposable Mac copy, moving both pauses 12,000 units later
failed just the two fixture tests. The v2 diagnostic reported 42,240
and 75,520 pixels at 5,905,000 fuel, and v4 reported 42,560 and
75,840 at 5,910,000. The other five checks passed. The original fixed
values remain unchanged. Recheck after merging new layout code.

## CT snapshot intervals

**2026-12-22 · Revision 0.81-ct-window.1 · M4 · F03, S03–S04**

At `e06f0ca`, replacing synthetic CT and issuer bytes together with
their local digests let both changed bodies through restoration.
The original policy also accepted only a single publication second.
[ADR 170](decisions/170-ct-window.md) keeps the full interval, list
and detached source digests. Reject overlapping revisions even if the
old set has expired. Recheck the earliest possible publication after
sync so a slow write cannot hide expiry behind a later endpoint.

Both retained sets now require independent local reviews and repeated
issuer verification. Keeping old reviews available and repeating the
signature checks costs more than trusting saved metadata. Only the
current set can return bytes, after another check at the use second.
A malformed-history control initially raised an attribute error for a
non-record entry. It now yields a controlled refusal.

On x86-64 Linux with Python 3.12.3 and OpenSSL 3.0.13, all 53
[offline tests](verification/network.md#manual-trial-evidence) passed
with `python3 -IB -m unittest discover -s maintenance/trial` and
`-IBO`, none skipped. The ordinary run under
`strace -f -qq -e trace=%network -e signal=none` recorded zero network
system calls. Tests used temporary records, synthetic reviews and the
pinned synthetic CRLs. They rejected a wrong-key replacement and kept
the charged attempt and prior pair on uncertain expiry. Rust formatting,
the single-engine guard, documentation and staged whitespace checks
passed. No Rust edits, Clippy, workspace suite, Mac run or refresh.

`APPROVED` remains unset. Apple-authenticated publication bounds for
the exact list and reuse decisions from both publishers remain missing.
No change to the daily limit, freshness rules, permissions or public gates.

## Embedded XPC raster

**2026-12-22 · Revision 0.81-xpc-raster.1 · M4 · A03, R08–R09, S01–S04**

[ADR 169](decisions/169-xpc-raster.md) removes the second executable
lookup in an opt-in fixture. The OS-managed service links the existing
static isolator and constructs one fixed v2 packet. A single signed
image avoids a nested tool but leaves native lifetime to macOS.
The service checks the signed app identifier and build UUID. The
client checks the service identifier and sealed CDHash. A reverse
hash would be circular. The UUID establishes no publisher identity.

On Apple Silicon macOS 27.2.1, SDK 27.2, Swift 6.4.2 and Rust 1.88.0,
the [signed runs](verification/renderer.md#embedded-xpc-raster) passed
twice per profile on base `e06f0ca`. The first staged tree was
`7853efdb5c0fc2a06af7eada46c8caa89b3af534`. After changing only the
synthetic Python test data, the repeat used the final test sources in
`bf892f03504bfa3a02ddb3c2514b09b269e43a29`.
Each matched all 307,266 bytes and received the explicit spent status
with the same activation UUID and zero bytes within the shared five
seconds. Both ad hoc roles had App Sandbox alone. The Mac guest
SHA-256 was `ee843589dfcdd467bea691a7dd587d0c430eb3aaf05005cb58d5546fa15b4aaf`,
present once in the service and absent from the client.

| Profile | Build UUID | Client CDHash | Service CDHash |
| --- | --- | --- | --- |
| Debug | `B9EBF2BB-4F9A-402C-A64B-1FE6549A48C1` | `f52bed5aa7b9e482878c35ef19a393a9821c503e` | `dc4b39b3dabfae127160152d75cc3da87aa56f54` |
| Release | `84B0F240-AACF-4D8A-9180-2970EA069DA4` | `28feee93db85598db0cb028fb06dc7b6aee6ec56` | `387dd82dd03bb97b4864e4603f26c6b57f492dc4` |
| Debug repeat | `35D02DF2-9384-42A7-B1E6-E81EE70234C7` | `779eaa5a45cd2883005d9b81a71787049c97b544` | `f5ce3dca938004e7af4dbe4126d5170df1d3beec` |
| Release repeat | `2FBAED5F-BB1F-4AC3-9394-28949BD89D1A` | `c769486288d2f2db3afedc86364a1eef27b698f2` | `01c3f48b4ab69498de5eea2e7e02675135bf355e` |

The initial Python cases lacked the verifier. All four pairing and
guest placement tests passed normally and optimized on x86-64 Linux
and the Mac. Both passed the five `host-probe` library tests and strict
library Clippy in debug and release, plus the single-engine guard.
Rust formatting passed for the Linux workspace and the Mac isolator.
The Linux guest SHA-256 was
`6f506a07db05562544cb272215543e9e0d27db879ac437c349d96e8e440f6c03`.
Each host used its local build. Cross-host reproducibility was outside
scope. Linux validated 206 documents and the staged whitespace check.

No workspace suite, denial experiments, launch selection, cancellation,
resource accounting, fresh exit or relaunch test. The earlier measured
relaunch delay remains unresolved. Keep mandatory fresh workers and
all [gates](gates.md#m4-and-m5--shared-isolation) unchanged.

## Block table flow

**2026-12-22 · Revision 0.81-table-flow.1 · M6 · X1, R05–R09, S03, V01–V04**

At Linux base `e06f0ca`, four of five new geometry cases failed.
Adjacent cells merged into a text run, the footer appeared first
and the two-row fixture was 23 px tall instead of 84. The first
deep image check also passed on ordinary inline flow, so it needed
a second row to distinguish a real nested grid. After the initial
[table implementation](decisions/172-table-flow.md) all five cases
and the role checks passed in debug. A second test put the next
column at 166 instead of 168 px and the following line at y = 26
instead of 66. Account for the trailing inset on auto blocks and
apply the specified table height as a minimum. Expanded the image
test to check the second row before and after arrival.

Repair and measure inside the layout pass to preserve selectors and
inherited values. Reuse the line builder instead of estimating widths
from character counts. This adds two temporary passes over each
cell. Probe nested grids from their saved widths so that nesting
does not recursively duplicate work. Keep the first header and footer
in visual order while registering links and IDs in source order.

Linux x86-64 with Rust 1.88.0 passed formatting, the single-engine
guard, the 24 WPT and 16 fixture hashes and 206-document validation.
At staged tree `64863ee1ef384379612ce7da206486c3bdaccd1f` before
this evidence update, the engine library passed 329 tests and the
[WPT suite](../tests/wpt/README.md#combined-observations) passed nine
in both debug and release. The 592 observations went from 471 to
487 matches, 116 to 100 known failures and five unchanged skips.
No unexpected results, crashes or timeouts. Eight display pairs
changed. All 16 calls for inline and run-in tables, columns, column
groups and captions remain failures.

The [line probe](../benchmarks/line-speed.rs) built with
`--cfg allocations` and the same `line_measure()` on both releases
matched all 20 allocation rows and all 82,945,473 bytes from
`compare` against `e06f0ca`. Used Latin, mixed, marks, limit, index,
guide, color and 1,000 through 100,000 nodes at both widths.
This measures unchanged fixture output and allocation requests.
No speed or peak memory claim.

The release guest passed the import-free smoke test and all ten
embedded cases in table, page_style, flow_root, inline_list and run_in.
The [table tests](../crates/isolator/tests/table.rs) matched every native reply
under all four masks. In mask order the cost probe recorded image
scans at 1,666,808 / 1,243,643 / 1,639,705 / 1,033,247 fuel with
3,932,160 bytes of linear memory. Pages took 7,129,417 / 6,459,078 /
7,163,008 / 6,231,907 fuel with 4,128,768 bytes. One and 200 grids
gave identical pages at 7,768,122 and 24,603,470 fuel with 4,128,768
and 4,390,912 bytes. No exhaustion. Strict Clippy passed for the
engine library and tests and release isolator table cost probe.

**Open** · Both fixed [paint checks](decisions/071-paint-checkpoint.md)
failed with `Output` on the release guest. The invalid surface
control passed. With the same 5,000-unit second slice, the first
nearby v2 pair was 119 then 16,000 pixels at 5,949,000 fuel. A
temporary copy applied the same bounded diagnostic to v4 and found
121 then 16,320 at 5,954,000. Both tests still fail. No calibration
change. Recheck on the combined guest. No Mac or workspace-wide
suite, new dependencies, access or gate changes.

## Horizontal ruby

On the table integration branch, a run-in ruby column inside a table
cell reserved the wider annotation and its extra height exactly once.
The next column, second row and both link hits matched at 40 and 320 px.
Linux passed 342 debug engine tests, nine WPT tests and strict engine
Clippy. At this step 505 of 592 observations matched, 82 remained known
display failures and five were skipped.

**2026-12-22 · Revision 0.81-ruby-flow.1 · M6 · X1, R04–R09, S03, V01–V04**

At `e06f0ca` the six new native layout checks failed and the unchanged
display inputs exposed exactly 18 newly expected matches as failures.
[ADR 174](decisions/174-ruby-flow.md) keeps each pair in the current
word. The image path would introduce unwanted breaks and flattening
would lose annotation geometry. The extra temporary spans allow both
rows to retain their own paint, links and targets. Inline, block and
run-in ruby share this code. Text-only pairs use normal or nowrap.
No tag defaults, font changes or general multi-level ruby support.

Two additional Wasm controls found that edge spaces could wrap and
a preserved newline in a base could disappear. Discard standalone
outer whitespace nodes and leave preserved-break subtrees to normal
traversal. The [boundary checks](../crates/engine/src/styled/tests/ruby/boundaries.rs)
also cover a tall line, an outside marker, deep styling and recovery
after exceeding a font limit.

On x86-64 Linux, Rust 1.88.0, debug and release each passed 211
`engine --lib -- css:: styled::` tests, nine `--test wpt` tests and
strict Clippy for the engine library and tests. All three inline forms
matched independently stacked RGBA at 320 and 1024 px. Of the same
[592 observations](../tests/wpt/README.md#combined-observations), 489
matched, 98 display calls retained both fallback styles and five were
skipped. Display alone had 173 matches and four skips in 275 calls.
No unexpected results. All 24 WPT and 16 fixture checksums passed.

Release builds of the [comparison probe](../benchmarks/compact-edges.md#reproduction)
and [allocation example](../benchmarks/README.md#viewport-allocation-requests)
ran serially against the original engine at `e06f0ca`. All twelve
scene and frame streams matched across 312,483,160 bytes. All 618
allocation rows matched across six workloads. Computed style remained
232 bytes. These retained fixtures do not exercise the new modes.

The rebuilt 3,311,460-byte guest had SHA-256
`98082afc3317fcd7373a187c486e87b2c2473132383e5460e6427396aa528ac0`.
Both whitespace probes matched their references. The module smoke test
passed with zero imports. Release passed 12 serial embedded checks across
`ruby`, `run_in`, `page` and `page_style`, including all four masks,
v2/v4 comparisons, an offset band and typed refusals above 256 levels
and 4,096 scalars. Strict release Clippy passed for the embedded ruby
test and wasm32-unknown-unknown renderer.

Before the boundary fixes, both [fixed paint observations](decisions/071-paint-checkpoint.md)
passed on the initial guest. On the rebuilt guest four host controls
passed but v2 and v4 both failed with `Output` at their unchanged
5,901,000 and 5,906,000 fuel settings. The v2 failure diagnostic saw
28,160 then 60,800 painted pixels at 5,893,000 plus 5,000. This is
diagnostic evidence only. Repeat both checks on the integrated build.
Formatting, the single-engine guard, documentation validation and the
staged diff check passed. No workspace-wide suite or Mac runs. No
calibration, public access, script, privacy or distribution change.

## Positioned line prefixes

**2026-12-22 · Revision 0.81-metrics-speed.1 · M6 · R06–R09, S03, V01–V04**

At `e06f0ca`, [profiling](../benchmarks/metrics-speed.md#profile-before-the-change)
found 86.59% of Marks executable samples in glyph lookup and positioning.
[ADR 173](decisions/173-metrics-speed.md) shares full positioning for
suffixes with composition and fallback. Restart at a leading mark to
preserve the preceding cluster. The callback keeps the same one bounded
prefix, including the last advancing glyph. For 8–31 bytes pay for a
bounded space search to favor short lines over isolated words. No change
to the formatter, painter lifetime, run limits, worker budgets or gates.

Before the change the short join skipped zero of eight bytes and the
scalar stress case reused 16,768,033. The new result reuses 936 more
bytes, leaving 16,436 printable metric visits across the two runs.
The old paired runner forced the pre-165 path on every base. Restrict
that flag to the historical baseline in both timing and allocation
probes. Preserve prior captures and check the new ones separately.

On Linux x86-64 [two captures and two affinity replays](../benchmarks/metrics-speed.md#paired-observations)
each matched 82,945,473 scene and frame bytes for ten workloads. All 20
allocation rows matched. Median paired savings on Marks ranged from
7.878 to 14.723 ms at 2,048 px and 1.313 to 2.123 ms at 320 px.
Narrow Mixed improved in all four runs. Narrow Latin changed direction.
Narrow index and 1,000-node controls rose within paired dispersion.
The shared host was busy. Repeat on Apple Silicon before drawing
conclusions about small differences.

Rust 1.88.0 debug and release each passed 169 engine font, paint and
styled tests, 6 offline, 3 viewport, 6 allocation and 4 protocol
page-window tests. The import-free smoke, three embedded release page
tests and [nine guest comparisons](../benchmarks/metrics-speed.md#guest-correctness-controls)
passed. The 4,097-scalar word returned the expected empty layout refusal.
All six fixed checkpoint tests passed in both host profiles without
recalibration. The same guest painted 13,120 then 46,400 pixels for v2
and 13,440 then 46,720 for v4. Formatting, strict engine all-target,
protocol library and isolator checkpoint Clippy, 16 fixture hashes,
the single-engine guard, nine Python report tests normally and optimized,
documentation and the staged diff check passed. No workspace suite,
Mac, signed build, live load or permission change.

## Mixed formatting contexts

**2026-12-22 · Revision 0.81-atomic-flow.1 · M6 · R04–R09, S03, V01–V04**

With [table and atomic measurement](decisions/171-atomic-flow.md#mixed-layout)
joined, Linux passed 361 debug engine tests, nine WPT tests and strict
engine Clippy. All 539 matches, 48 known display failures and five skips
were accounted for across 592 observations. One image lookup served 40
alternating levels. The first shared-clearance assertion placed a note
two pixels too high. The corrected test includes the half-leading of
a 16 px base in a 20 px line and checks the note, base and neighboring
two-line box independently. All twelve selected guest tests and strict
scoped Clippy passed on Linux in release. The new mixed fixture matched
native frames at one and 40 levels under every mask and checked each
link hit in the viewport.

## Atomic flow roots

**2026-12-22 · Revision 0.81-atomic-flow.1 · M6 · X1, R04–R09, S03, V01–V04**

[ADR 171](decisions/171-atomic-flow.md) adds one independent margin
box to its parent line. A block alias would force a break and an
ordinary inline could split the contents. Use one optional width pass
for all nesting levels and one placement pass, with a shared source
plan for numbering, links and IDs. This adds temporary storage and
translation work at each enclosing depth. The earlier block fallback
for flow run-ins now becomes an inline block inside the moved heading.

At base `e06f0ca` with revised expectations, valid line 26, all 34
paired observations and all five initial layout assertions failed.
The first placement pass left an anchor at its provisional position
and the receiver marker at the top of the taller line. Correct both
at final placement and include the leading text in the nested fixture
expectation. Replace the obsolete invalid input in the guest inline-list
test with competing inner modes, keeping the same literal label control.

On Linux x86-64 with Rust 1.88.0, one job and incremental builds off,
all 26 focused debug checks passed. The [17 spellings](../tests/wpt/README.md#display-selection)
agreed in scenes and RGBA at 320 and 1024 px with explicit destination
boxes. At 253 and 254 nested auto boxes one text measurement per pass
sufficed. Depth 255 was refused. At 4,095 and 4,096 scalars paint passed,
and 4,097 failed with invalid geometry. A temporary debug probe in a
nowrap body laid out 99,993 and 99,994 one-pixel boxes at 99,999 and
100,000 nodes. Final x positions and the 20 px line matched, computed
styles remained 232 bytes and one extra node failed with the node limit.
No painting of those pressure scenes.

The first 333 debug unit tests and the initial guest style suite passed.
A temporary probe then exposed a 20 px line height from the source
parent of a moving prefix. Keep the earlier 17 px declaration when
its actual percentage basis cannot be known during the cascade.
Add coverage of known widths after that boundary, fixed-height
overflow and trim with adjacent boxes at 51 and 52 px.

Final `cargo test --offline --locked -p engine --lib --test wpt --no-fail-fast -- --test-threads=1 --nocapture`
passed 336 unit and nine integration tests each in debug and release.
Strict locked offline engine Clippy with `--lib --tests -- -D warnings`
passed in both. Display matched 189 of 275, with 82 known failures
and four skips. Across 592 pinned observations, 505 matched, 82
remained known failures and five were skipped. No unexpected results,
crashes or timeouts. These are local parser and computed-style
comparisons. No claim of CSSOM or general CSS conformance.

The twelve [scene and frame streams](../benchmarks/compact-edges.md#reproduction)
matched the base in release using the comparison calls alone.
All six `viewport-alloc` cases matched the base and the 618
[retained cycles](../benchmarks/results/viewport-alloc-931f4ff-a.txt)
byte for byte. Exclude the capture header and final completion line
when comparing the example output. No timing or peak memory claim.

`sh tests/module.sh` passed with zero imports on Node 24.22.1.
`sh tests/build-renderer.sh` produced 3,320,839 bytes, SHA-256
`3a94da23a6f79386ebd5f513f79b4ff3382df27341c75c36fcfea3b5a435b896`.
The [serial embedded tests](verification/rendering.md#offline-display-vectors)
passed all ten in both profiles across `page_style`, `flow_root`,
`inline_list` and `run_in`.
These include the two new atomic cases covering native and guest
bytes, a decoded PNG, both wire versions and four policy masks.
Locked offline strict Clippy for isolator with `--features embedded
--test run_in --test inline_list -- -D warnings` passed in both profiles.

**Checkpoint open.** With this guest as `BROWSER_RENDER_MODULE`,
`cargo test --offline --locked -p isolator --lib --features paint-checkpoint -- --nocapture --test-threads=1`
passed four of six in debug and release. Both fixed observations failed
with `Output` at 5,901,000 fuel on v2 and 5,906,000 on v4. The v2
diagnostic in each profile found 34 then 8,640 pixels at 5,953,000.
A temporary copy of the release test host searched around the v4
pause in the same 4,000-unit steps after confirming the failure.
It found 36 then 8,640 at 5,958,000. Both used the unchanged second
slice of 5,000. These diagnostics do not pass the fixed checks. Keep
calibration unchanged and repeat on the integrated guest.

Formatting, 16 fixture and 24 WPT checksums, `sh tests/single-engine.sh`,
`python3 tests/documentation.py` and `git diff --cached --check` passed.
No workspace-wide, signed, Mac, live or distribution checks. No script,
permission or public access change.

## Integrated line layout

**2026-12-22 · Revision 0.80 · M4, M6 · F03, R05–R09, S01–S04**

The [Mac layout replay](../benchmarks/line-speed.md#apple-silicon-replay)
compared `59ba4df` and `616df28`. Both runs matched 82,945,473 output
bytes. All 20 allocation rows matched. At 2,048 px median paired Latin
savings were 0.692 and 0.695 ms. Mixed text saved 5.952 and 5.910 ms.
The narrow color control rose by 1.10 and 0.75 µs. All eight summary
tests passed on Linux in normal and optimized Python.

At `4373216` the Mac passed 322 release engine tests, 17 guest style
tests, nine WPT tests and three broker preflight checks. Of the same
592 observations, 471 matched, 116 display calls remained known
failures and five calls were skipped. No unexpected results. Two
[Apple rebuilds](decisions/139-apple-inputs.md#combined-renderer-replay)
agreed on the new remapped guest and the other 66 rows matched.
The dependency delta replay was unchanged. The [cold signed fixture](decisions/140-signed-evidence.md#combined-build-at-4373216)
matched 2,097,152 RGBA bytes and rejected both mismatched callers.

Both old fixed paint checks failed on Mac. After [recalibration](decisions/071-paint-checkpoint.md)
the v2 and v4 fixtures each observed 15,680 then 48,960 painted pixels
on the same partial surface in both host profiles. All six checks,
strict isolator Clippy and the benchmark summary tests passed.
The 39 manual-tool tests ran offline. No publisher request, new
browser permission, proof of atomic worker launch or public activation.

## Development launch rules

**2026-12-22 · Revision 0.80-team-seal.1 · M4 · A03, S01–S04**

On Apple Silicon at staged tree
`e0970df3f82b5aaf30a5c8b0dd5747fbc5920861` the [new signing check](decisions/168-team-seal.md)
verified all four team and role constraints. The ordinary signed client
matched 2,097,152 RGBA bytes, title, final URL and one omitted image.
Both services rejected the mismatched caller in the ordinary controls.
The separate constrained copy reproduced the successful session.
No wrong-team execution or forced cleanup claim for this build.
All five metadata tests passed normally and optimized on Mac and
Linux. The three signer-pin tests and source guard passed on Linux.

The combined issuer and CT controls at `8e69229` passed all 39 tests
normally and optimized on both hosts. The Linux trace with signal
notifications disabled showed no network system calls. No publisher
refresh, product linkage or permission change.

## CRL time evidence

**2026-12-22 · Revision 0.80-crl-time.1 · M4 · F03, S04**

A synthetic list expiring during verification still reached replacement
in the original test. The [last clock check](decisions/167-crl-time.md)
now rejects it before rename. The test reopens the directory and checks
that only the charged attempt survives. Separate controls cover CT age
and a backwards clock during the write.

After OpenSSL verifies the exact bytes and issuer, record the two
signed seconds on a time or profile refusal. Both date displays must
agree for acceptance. A wrong signature supplies no date evidence.
Linux x86-64 and Mac arm64 passed all 30 offline cases with ordinary and
optimized Python. The Linux trace file was nonempty because strace
included 174 SIGCHLD and one SIGPIPE notification. Checking all 175
lines found only those signals and zero network system calls.
The old rejected bytes were discarded. No change to the publisher set,
daily allowance, product code or public gate. No refresh in this review.

## CT publication bounds

**2026-12-22 · Revision 0.80-ct-age.1 · M4 · F03, S03–S04**

At base `59ba4df`, the [standalone diagnostic](decisions/162-ct-age.md)
compares a synthetic local claim with the exact list and detached source
bytes. A closed interval preserves uncertainty that a single guessed
timestamp would discard. Require every possible publication second to
fit the seven-day window and a strictly later interval for a changed
revision. This can reject corrections with overlapping dates.

The initial test lacked the module. A subsequent control found that
two different lists could cite the same statement and reach only the
generic missing-authentication result. The model now identifies that
conflict separately. All nine [publication tests](https://github.com/ayan-goel/browser-engine/blob/40fff81/docs/verification/network.md#ct-publication-bounds)
and four existing `test_review.py` cases passed with `python3 -IB` and
`-IBO` unittest discovery on x86-64 Linux, Python 3.12.3. No skipped
cases. Rust formatting, the single-engine guard, validation of 197
documents and the staged whitespace check passed. No Rust code
changed. Clippy, the workspace suite and Mac checks were outside scope.

The [first batch](#manual-trial-evidence) still lacks Apple-authenticated
publication bounds tied to the exact list. Reuse terms remain unresolved.
No publisher verification, fetch, store access, policy change or browser
integration. Even matching synthetic inputs yield no approval.

## Service signing study

**2026-12-22 · Revision 0.80-service-seal.1 · M4 · A03, S01–S04**

[ADR 161](decisions/161-service-seal.md) keeps both XPC connections
and adds signing rules to a separate ad hoc build. Each service names
the app responsible for its launch. Each tool names its direct parent.
An enclosing CDHash depends on its nested pins, so use identifiers in
the reverse direction and retain the signed caller UUID. Ad hoc names
and UUIDs provide no publisher assurance.

At base `59ba4df`, the first release fixture passed. The first debug
package stopped before execution at the [linkage check](decisions/158-link-audit.md).
Apple nm showed local `_OPENSSL_memcpy` and `_OPENSSL_memset` definitions
in unoptimized ring 0.17.14 objects. Keep the full check. Only this
runner optimizes ring at level 3 in the debug broker build. The guest
and reference also stay optimized. Fully unoptimized coverage is absent.

The [final runs](verification.md#service-signing-study) at staged tree
`906079beb07e82603d968273604aad5335d091ee` before documentation updates
passed on arm64 macOS 27.2.1, SDK 27.2, Swift 6.4.2 and Rust 1.88.0.
Debug and release each verified five strict signatures, grants and
linkage, four exact embedded rules, caller pairing and
[all nested hashes](decisions/161-service-seal.md#observed-packages).
The fixed color page matched URL, title and 1,048,576 RGBA bytes in
each. Four portable metadata tests passed under normal and optimized
Python on Linux x86-64 and Mac. Both passed formatting and the
single-engine guard. Strict Mac Clippy passed in both profiles for
the broker library and controlled example, embedded interpreter and
session library with the page ABI.

Only positive signed operations ran. No refusal, active cancellation,
terminal accounting, atomic worker binding or runtime grant evidence
was collected. Keep adoption and public access blocked. No default
build, permission, script or distribution change.

## Breaks in preserved whitespace

**2026-12-22 · Revision 0.80-space-finish.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 163](decisions/163-space-finish.md) adds break-spaces and both
orders of preserve-breaks nowrap without changing the trim flags.
The base at `59ba4df` retained all six prior states on seven positive
calls. Requiring those matches failed the declaration and computed
checks and all five initial geometry tests. Deferring the last separator
keeps closing padding with it. Measuring each prefix would give quadratic
work for a long run. The interior uses the pinned fonts’ fixed space
and tab advances, at the cost of extra groups on a wrapped line.

A mixed-mode probe then showed that a pre-wrap suffix could hang its
parent’s final space. Bound the fit by the committed advances and the
new inline edges. The [regression](../crates/engine/src/styled/tests/break_spaces.rs)
checks both overflow and a padded child. A separate local probe matched
20,480 layouts against greedy breaks after each space or tab. It used
all five-character strings of A, space, tab and LF with 10 px advances,
80 px stops, 20 px lines and 20 widths from 0 through 400 px. It checked
each scalar position and line extent. No new WPT observations.

On x86-64 Linux with Rust 1.88.0, debug and release each passed 179
CSS and layout tests (`cargo test --offline --locked -p engine --lib -- css:: styled::`)
and all nine `--test wpt` tests. Two runs shared a release log, so the
optimized WPT binary also ran separately with one test thread. The
[unchanged selection](../tests/wpt/README.md#combined-observations)
has 433 matches, 154 known display failures and five skips in 592
observations. No unexpected results. All 54 white-space positives and
18 rejections matched from eight prior states. The former rejection
controls for newly valid pairs now use duplicate or conflicting
components. Computed, declaration and specified styles stayed at 232,
176 and 592 bytes respectively. All 24 WPT and 16 fixture checksums
passed.

Against `59ba4df`, all twelve [scene and frame comparisons](../benchmarks/compact-edges.md#reproduction)
matched across 312,483,160 bytes. All 618 [allocation cycles](../benchmarks/README.md#viewport-allocation-requests)
on the six release workloads matched exactly. These fixtures do not
use the new modes. The release Wasm module grew from 3,265,105 to
3,266,238 bytes (+1,133). Its SHA-256 is
`4f192c1f3d3280accd78ec4193e9e6558a6af515ce1595359e69cc59d2a03488`.

Node 24.22.1 passed `sh tests/module.sh` with zero imports. After
`sh tests/build-renderer.sh`, both host profiles passed the four
[embedded whitespace controls](../crates/isolator/tests/space_trim.rs),
including all masks and native agreement on acceptance at 4,096 scalars
and rejection at 4,097. Release also passed 13 serial embedded cases
across `page`, `page_style`, `modern_rgb` and `flow_root`, including
three windows of the 64 KiB page.

All six release `isolator --features paint-checkpoint --lib` checks
passed on both modules. At the unchanged 5,824,000 and 5,829,000 fuel
pauses plus 5,000, v2 moved from 12,160 and 45,440 to 5,120 and 38,400
painted pixels. V4 moved from 12,480 and 45,760 to 5,440 and 38,720.
Each observation fell by 7,040 pixels. Recheck both at integration.

Scoped formatting and strict Clippy passed for engine library and tests
and the embedded whitespace test in both profiles, plus release Clippy
for `render-module` on wasm32-unknown-unknown. The single-engine guard,
documentation and staged diff checks passed. No workspace suite, Mac
run, live load, UI, dependency, permission or gate change.

## Run-in flow

The inline list integration keeps the marker as a separate measured
span on each moved heading. The previous comparison drew a literal
prefix in the same run as the text. That comparison failed after the
marker became independent. Use a paragraph starting with an explicit
inline list-item as the reference and check the literal label, 30 px
marker advance and following text position separately. Both passes
share [child traversal](../crates/engine/src/styled/visit.rs) so a
reordered prefix cannot change the source counter boundary.
Linux passed 318 debug unit tests, nine WPT checks and strict all-target
engine Clippy. The combined corpus reached 471 matches, 116 known display
failures and five skips. Guest calibration remains a separate check.

Integration with [the new whitespace modes](decisions/163-space-finish.md)
exposed a forced newline carrying a heading into a padded block in
`preserve-breaks nowrap`. Keep the heading outside the block for every
mode preserving LF. The new Linux regression reproduced the five-pixel
offset before the fix and passed afterward, including pre-line and
break-spaces controls. The combined display and whitespace counts at
this step are 455 matches, 132 known failures and five skips.

**2026-12-22 · Revision 0.80-run-in.1 · M6 · X1, R04–R09, S03, V01–V04**

Against `59ba4df`, [ADR 166](decisions/166-run-in.md) adds three plain
run-in spellings and eight with a list marker to styled fixtures.
A separate source pass binds links, IDs and numbering before layout
inserts the sequence into the deepest eligible block. Moving DOM nodes
would change inheritance. Always using a separate block would miss the
receiving width, line and marker. Ordinary pages pay a style scan.
Run-in pages also use node-bounded traversal and prefix storage.

On Linux x86-64 with Rust 1.88.0, all six initial layout tests failed
before implementation. The first layout attempt put the inside marker
before the linked padding. Opening the edge first restored the reference
scene. The preserved-space fixture now checks the two italic spaces as
a separate run. An inline fallback leaked its last line past the link
until the parent exit acquired a boundary. A moved image kept the source
nowrap constraint and left the following text at 0 px. The final box
parent now controls that boundary while text keeps its source style.

The [pinned selection](../tests/wpt/README.md#display-selection) moves
22 calls from known failures to matches. Display goes from 117 to 139
matches, 154 to 132 known failures and retains four skips across 275
calls. Combined totals move from 426 to 448 matches, 161 to 139 known
failures and retain five skips across 592 observations.

Debug and release each passed 180 CSS and styled tests, nine WPT tests
with no unexpected results and strict scoped engine Clippy. The two
opposite image wrap cases put the following text at 20 and 0 px.
The [six release comparisons](../benchmarks/paint-index.md#reproduction)
against the base matched all 76,245,883 bytes of scenes and frames and
all 618 allocation cycles. No timing claim. The WPT and fixture hashes,
formatting, single-engine guard, isolation script syntax, 197-document
check and staged whitespace passed.

The rebuilt guest SHA-256 was
`b71ebd3dca3eb509235c6d38924310f94c5ffefb1d2a7235ab0f3667ab72a3eb`.
Import-free smoke passed. The initial native reply test passed a vector
reference where the reader needed a byte slice. With that corrected,
all six release tests in `page_style`, `flow_root` and `run_in` passed,
as did strict Clippy for the new guest test. The [four masks](verification/rendering.md#offline-display-vectors)
matched every native reply byte. In mask order the separate cost probe
used 7,094,934, 6,746,691, 7,306,001 and 6,410,511 fuel with 4,128,768
linear memory bytes each and no exhaustion.

**Open** · Four release isolation controls passed. Both fixed
[partial paint observations](decisions/071-paint-checkpoint.md) failed
with `Output`. The v2 diagnostic saw 30 then 8,320 pixels starting at
5,888,000 fuel. No calibration change. Repeat both on the combined guest
before integration. Atomic inline boxes, full inlinification of block
descendants, nested marked computed adjustment and target checks remain
open. No workspace suite, Mac, live loads, new dependencies, UI, privileges
or gate changes.

## Inline flow list items

**2026-12-22 · Revision 0.80-inline-list.1 · M6 · X1, R04–R09, S03, V01–V04**

[ADR 164](decisions/164-inline-list.md) adds inline list items with
a measured first-child marker. Its preserved space participates in
line fitting and hits. A separate span keeps the item font and link
when the first child changes style. An ordinary text prefix could lose
the suffix or merge with the child. The extra run consumes existing
paint and reply budgets. A replaced image keeps the marker with its
atomic box. Block placement, fixture defaults and all gates stay intact.

With the revised expectations on `59ba4df`, valid line 97 failed first,
all 16 new calls retained both prior values and the two initial layout
cases failed. On Linux x86-64 with Rust 1.88.0, one job and incremental
builds off, `cargo test --offline --locked -p engine --lib --test wpt --no-fail-fast -- --test-threads=1 --nocapture`
passed 296 debug unit tests and nine WPT tests before the additional
alias replay. The release run with that replay passed 297 unit and
nine integration tests. [Display](../tests/wpt/README.md#display-selection)
matched 133 of 275 with 138 known failures and four skips. Valid lines
97–104 and computed lines 99–106 improved. Across 592 observations,
442 matched, 145 remained known failures and five were skipped. No
unexpected results, crashes or timeouts in either WPT run. The focused
debug rerun with `--lib -- inline_list --test-threads=1` passed all eight
cases including the 320 and 1024 px scene and RGBA comparisons. Strict
locked offline Clippy passed on engine `--lib --tests` in both profiles.

A temporary probe against the debug engine measured 232 bytes per
computed style. Empty decimal spans produced 253 and 254 nested labels
and 99,993 and 99,994 sibling labels at 99,999 and 100,000 total nodes.
The final ordinals and single 20 px line matched. One more in either
case failed with the expected nesting or node limit. These long lines
were laid out without paint. At 320 × 40, authored runs of 4,095 and
4,096 characters beside an independent marker yielded 51,200 RGBA bytes
each. A 4,097-character run failed replay with `InvalidGeometry`.

All six release `viewport-alloc` cases matched both the base and the
[retained rows](../benchmarks/results/viewport-alloc-931f4ff-a.txt)
byte for byte over 618 cycles. All twelve [release probe streams](../benchmarks/compact-edges.md#reproduction)
matched the base using the driver's compare calls alone. These cover the
existing workload scenes and frames, without a speed or peak memory claim.

`sh tests/module.sh` passed with zero imports on Node 24.22.1. The
`sh tests/build-renderer.sh` guest was 3,267,123 bytes, SHA-256
`e4bd17cf4578fe8e9ea0973ac072365c7c38f7c8843df5c170862549d61f5810`.
With that guest as `BROWSER_RENDER_MODULE`, the [serial embedded checks](verification/rendering.md#offline-display-vectors)
for `inline_list`, `flow_root` and `page_style` passed all seven tests in both profiles.
All four style masks gave the expected image discovery, marker ink and
hits, including a counted item with no label and a hidden sibling.
The wrapped link agreed on v2 and v4 and replies matched native bytes.

Strict Clippy passed for the embedded isolator `--test inline_list` in
both profiles with `-D warnings`. Formatting, fixture and WPT checksums,
`sh tests/single-engine.sh`, `python3 tests/documentation.py` and
`git diff --cached --check` passed. No workspace-wide, signed, Mac,
live browsing or distribution checks ran.

**Checkpoint open.** In debug and release,
`cargo test --offline --locked -p isolator --lib --features paint-checkpoint -- --nocapture --test-threads=1`
passed four of six. The fixed 5,824,000 fuel v2 and 5,829,000 fuel v4
pauses both returned `Output`. A temporary copy of the release host
tests ran the same observation function in 4,000-fuel steps around
each fixed point. It saw 65 then 11,520 pixels on v2 at 5,840,000 fuel
and 68 then 11,520 on v4 at 5,845,000, both with the existing second
slice of 5,000. No calibration or pass criteria changed. Repeat both
checks on the combined guest before relying on the checkpoint.

## Joined text measurement

**2026-12-22 · Revision 0.80-line-speed.1 · M6 · R06–R09, S03, V01–V04**

On Linux x86-64 the [baseline profile and paired runs](../benchmarks/line-speed.md)
compare `59ba4df` to the staged engine. Font measurement took 72% of
Latin and 93% of scalar-limit executable samples. [ADR 165](decisions/165-line-speed.md)
keeps one exact design-unit prefix in a callback owned by each M6 example
layout and v2/v4 raster layout. Pixel sums can round differently or drop
kerning. A painter-wide cache would retain new text between operations.
Pay up to 4 KiB of inline key storage plus metadata per callback and
continue comparing actual bytes. Keep custom callbacks, parser, wrapping,
display, paint limits and gates unchanged.

The initial test build rejected the missing method and a misspelled test
helper. After correcting the helper and implementing the callback, four
focused tests passed. The stress case reduced printable metric visits
from 16,785,405 to 17,372. Both 20-pair captures matched 82,945,473
scene and frame bytes each. Allocation calls and requested bytes matched
on all 20 layouts. Median paired 2,048 px changes on mixed Latin text
were −72.06 and −62.69 ms. Plain ASCII also improved there but took
longer at 320 px, within the paired dispersion. Full positioning for
combining marks and fallback remains expensive. High shared load limits
interpretation. A [clean replay](../benchmarks/line-speed.md#clean-runner-replay)
repeated both comparisons. All four captures improved wide Latin, mixed
and scalar-limit cases. Narrow Latin changed direction. No target
hardware, end-to-end or gate claim.

The first guest build matched native page windows and passed the scan
and limit checks. Both fixed partial-paint tests failed with Output. The
v2 diagnostic found 158 then 19,200 pixels at 5,848,000 plus 5,000 fuel.
The fixture has no text. Eagerly initializing a full prefix on every
layout added setup even for pages with no measurements. Keep the same
storage bound but defer initialization until a nonzero font is measured.
This did not resolve the checkpoint failures. With deferred initialization,
the v2 diagnostic reported 179 then 20,800 pixels at the same candidate
pause. A separate guest control restoring only the original raster
callback also missed both observations (199 then 22,400 pixels in
the diagnostic). This rules out prefix initialization as the sole
cause. No change to either pause or to fuel. Keep signed Stop evidence
open pending review of the combined build on both hosts.

With the [final callback](../benchmarks/line-speed.md#on-demand-initialization),
two fresh captures each matched the same 82,945,473 bytes and all
20 allocation rows. Median paired 2,048 px changes were −2.006 and
−2.037 ms for Latin, −15.761 and −28.292 ms for mixed text and
−50.284 and −87.340 ms at the scalar limit. Marks and short lines
showed some increases. Recheck on Apple Silicon.

On Linux with Rust 1.88.0, debug and release each passed 141 selected
engine library tests (font, paint and styled), 6 offline, 3 viewport,
6 viewport allocation and 4 protocol page-window tests. All three
release embedded page tests passed. The release paint-checkpoint suite
passed four of six as detailed above. Formatting, strict Clippy for
all engine targets and the protocol library, both standalone probe
variants, the single-engine guard, all 16 fixture hashes, seven Python
report tests, documentation and the staged diff check passed. No
workspace suite, target, signing, calibration or public access checks.

## Combined controls and paint

**2026-12-22 · Revision 0.79 · M4, M6 · F03, R05–R09, S01–S04**

The integrated renderer at `0fd6c6e` passed 289 release engine tests,
nine WPT tests and twelve guest style cases on Linux x86-64 and Apple
Silicon. The [592 observations](../tests/wpt/README.md#combined-observations)
now include all 142 colors, 117 of 275 display and 65 of 72 white-space
matches. In total 426 matched, 161 remain known failures and five are
skipped. No unexpected results. The serial release suite now includes
the new flow-root and trimming guest cases.

Two [compiler replays](decisions/139-apple-inputs.md#combined-renderer-replay)
agreed on all rows. The [signed build](decisions/140-signed-evidence.md#combined-build-at-0fd6c6e)
matched both expected windows, caller denials, direct dependencies and
the new embedded guest placement. The prior fixed paint observations
failed on both hosts. The v2 diagnostic found 228 then 25,600 painted
pixels at 5,821,000 fuel plus 5,000. Both direct checks still require
strict growth on one unfinished surface.

At [the revised pauses](decisions/071-paint-checkpoint.md) on Apple
Silicon, debug and release hosts observed 12,160 then 45,440 pixels for
v2 and 12,480 then 45,760 for v4. All six isolation checks and strict
scoped Clippy passed in each profile. The [eight signed combinations](verification/renderer.md#raster-wait-ownership)
passed. During resistant paint, ordinary Stop and lease loss recovered
the exact frame on a new job. The Foundation build quarantined both
operations. No single owner has proved both forced cleanup and kernel
binding. All 23 manual-tool and 27 dependency-audit tests ran offline.
No browser activation or new grant.

## Apple viewport comparisons

**2026-12-22 · Revision 0.79-apple-viewport.1 · M6 · R08, V03–V04**

The [Apple repetitions](../benchmarks/paint-index.md#apple-silicon-replay)
confirmed unchanged scene and pixel streams across all six workloads.
On the 100,000 case, median paired scroll fell by 20.15 and 19.44 µs
and repaint fell by 20.04 and 18.29 µs. Small pages showed mixed results.
The first test invocation missed its reference directory. Running it in
the candidate checkout restored all four baseline controls. Both captured
files matched their Mac SHA-256 on Linux. The fifth portable test checks
the new Apple measurements. No production or gate change.

## Verifier linkage audit

**2026-12-22 · Revision 0.79-link-audit.1 · M4 · F03, S04**

The [linkage checks](decisions/158-link-audit.md) inspect defined
symbols alongside direct loads. A static libcrypto archive escapes a
direct library inventory alone. The two disposable tests must expose
their own APIs while the signed browser roles must exclude them.
On Linux all three portable checks passed in normal and optimized
Python, along with three artifact controls and the single-engine
guard.

On Apple Silicon, staged tree `9439a739a5ed2a07a37e2c26f6204a371d2e65e6`
identified the expected API family in each positive control in debug
and release. All five ordinary composition roles passed and both signed
windows matched 2,097,152 RGBA bytes. At staged tree
`3e46e5c14f1ebc5612744fc58c71d72c1599d1e4` the rebuilt reader and all
three executables in each separate renderer and broker package passed.
The packaged renderer preserved the original document on a mismatched
reply and both broker bridge tests passed. Dynamic loading, transitive
libraries, live trust and production launch integrity remain open.

## Frame viewport reuse

**2026-12-22 · Revision 0.79-paint-index.1 · M6 · R08–R09, S03, V01–V04**

After [box exclusion](decisions/138-paint-work.md), a fresh
[Linux profile and two paired runs](../benchmarks/paint-index.md)
compared `6b17fe6` with this staged engine. Per-item drawing still
accounted for 3.41 of 4.05 sampled seconds on the largest list.
[ADR 157](decisions/157-paint-index.md) moves viewport setup into each
frame and dispatch into the ordered loop. Indexing mutable scene vectors
by address risks stale pixels and skipping cancellation or errors. The
frame now holds four extra doubles, even for an empty list. No heap
index or change to scene, layout, cache, budget, gate or calibration.

In a temporary debug build, a one-viewport assertion first failed at
99,994 constructions and then passed on the same distant fills. The
[new clip cases](../crates/engine/src/paint/viewport_tests.rs) passed on
the base before implementation. Both release comparisons matched all
76,245,883 bytes of six workload scenes and frames. The [stress probe](../benchmarks/paint-bands.rs)
matched 61,440 RGBA bytes and all cancellation counts across builds
after reordering, changing clips and clearing the list. The raw allocation
outputs matched through all 618 cycles per build. Scroll and repaint
still visit every item. Paired timing changes varied on this shared VM,
so no speed claim. Repeat the paired comparison on Apple Silicon.

On x86-64 Linux with Rust 1.88.0, all 19 tests passed in both profiles
with `cargo test --offline --locked -p engine --lib paint::` and its
`--release` counterpart. Strict offline locked Clippy passed for engine
`--lib --tests` in both profiles and release `render-module` on
`wasm32-unknown-unknown`. The standalone stress probe passed strict
Clippy and rustfmt with `--config skip_children=true` for the shared
allocator module. Engine formatting, 16 fixture checksums, four
`python3 -B benchmarks/test_paint_work.py` tests and
`sh tests/single-engine.sh` passed.

On Node 24.22.1, `sh tests/module.sh` passed with zero imports.
`sh tests/build-renderer.sh` produced SHA-256
`487748df0491d271374d30fec3595ae430595330d0d822763c7430808a3e43c1`.
With `BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"`, both
`cargo test --offline --locked --release -p isolator` runs passed.

- `--features embedded --test page_style --test page --test modern_rgb -- --test-threads=1`
  passed ten cases, including three native comparisons on the 64 KiB page.
- `--lib --features paint-checkpoint -- --nocapture --test-threads=1`
  passed five tests. At 5,753,000 fuel then 5,000 more, the
  [unfinished fill](decisions/071-paint-checkpoint.md) advanced from
  27,200 to 59,840 pixels. Both counts shifted by 9,600 relative to
  [revision 0.77](#combined-css-and-trust-checks). Recheck the combined
  module on both hosts before integration.

`python3 tests/documentation.py` validated 188 documents and
`git diff --cached --check` passed. No workspace-wide suite, Mac,
signed launch or live browsing.

## Block flow roots

**2026-12-22 · Revision 0.79-flow-root.1 · M6 · X1, R04–R09, S03, V01–V04**

[ADR 155](decisions/155-flow-root.md) adds block flow roots with and
without outside markers. The engine already kept child margins within
each block. Preserve that geometry and distinguish an empty independent
box from an ordinary empty leaf. A single pending sum loses information
when a third signed margin joins. Keep both extremes and resolve the
bottom margin at close to avoid extra stack storage. General collapse
between an ordinary parent and its children remains open.

With the revised expectations on `6b17fe6`, the first new declaration
failed at valid line 48. All 22 new display observations retained both
prior values. The four initial layout cases failed. In particular, the
next block after a mixed-sign chain started at 24 px instead of 14 px.
The [regressions](../crates/engine/src/styled/tests/flow_root.rs) now
distinguish two gaps around an empty flow root from one through an
ordinary block, and check nested list numbering, fixed overflow,
transparent hits, image arrival, cancellation and complete frames.

A temporary debug check enumerated all four adjoining margin values
from −9, −3, 0, 4 and 11 px between fixed 40 and 50 px blocks. All
1,875 last anchors and heights agreed with independent extrema over
one four-margin group for a block and two pairs for a flow root or
a flow-root list item with marker type none.

A temporary native release probe with a zero body margin and two
stylesheet nodes nested 253 and 254 empty flow roots with 2 px top
and 1 px bottom margins. Their heights were 759 and 762 px. A 255th
failed with the nesting limit. Adjacent 2 px decimal flow-root items
produced 99,993 and 99,994 labels at 99,999 and 100,000 total nodes.
The final numbers and heights matched. One more item failed at the
node limit. Neither check rasterized the large scene.

**Linux x86-64 · Rust 1.88.0 · one job · incremental off.**
`cargo test --locked --offline -p engine --lib --test wpt -- --nocapture --test-threads=1`
passed 268 unit and seven integration tests in debug and with
`--release`. The [display selection](../tests/wpt/README.md#display-selection)
matched 117 of 275 with 154 known failures and four skips. Valid lines
48, 55–56, 60–61 and 78–83 and their computed partners improved.
Across 592 observations, 402 matched, 185 remained known failures and
five were skipped. No unexpected results, crashes or timeouts.

All twelve [comparison streams](../benchmarks/compact-edges.md#reproduction)
matched the base byte for byte using the release probes and only the
driver's compare calls. This covers HTML, scenes and frames at 320 and
1024 px. The release `viewport-alloc` example's raw stdout for index,
guide, color, 1000, 10000 and 100000 matched the base and the six
[retained sets of rows](../benchmarks/results/viewport-alloc-931f4ff-a.txt)
across 618 cycles. The same calls and requested bytes on existing inputs
give no timing, peak heap or new flow-root workload estimate.

`sh tests/module.sh` passed with zero imports on Node 24.22.1.
`sh tests/build-renderer.sh` produced SHA-256
`50b62c92c65de7301ad51064ccd586034925e3243ee61d7e541b327fc9ad2c02`.
With this guest as `BROWSER_RENDER_MODULE`,
`cargo test --offline --locked --release -p isolator --features embedded --test page_style --test page --test flow_root --no-fail-fast -- --test-threads=1`
passed all eight tests. [Flow-root discovery and page replies](../crates/isolator/tests/flow_root.rs)
matched native bytes under all four style masks, including the marker,
image suppression, hits and background colors.

**Checkpoint open.** On the same guest,
`cargo test --offline --locked --release -p isolator --lib --features paint-checkpoint -- --nocapture --test-threads=1`
passed four of five. The fixed 5,753,000 fuel pause failed with
`Output`. The [diagnostic](decisions/071-paint-checkpoint.md) saw 246
then 26,560 pixels at 5,765,000 plus 5,000 fuel. No calibration change.
Repeat the fixed check on the combined guest before relying on it.

Formatting passed for engine and isolator. Strict locked offline Clippy
passed on all engine targets in debug and release and on the three
release embedded isolator test targets above. All 16 fixture and 24 WPT
checksums, `sh tests/single-engine.sh`, `python3 tests/documentation.py`
(187 documents) and `git diff --cached --check` passed. No workspace-wide
suite, Mac run, live loads, permission changes or gate changes.

## Whitespace at box edges

**2026-12-22 · Revision 0.79-space-trim.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 156](decisions/156-space-trim.md) adds shorthand and longhand
trimming before whitespace collapse. The initial declaration check
and five geometry cases failed on the old engine. Applying cuts to
borrowed text before formatting kept the existing tab, wrap, decoration
and hit logic. The tradeoff is two extra tree walks on trimmed pages
and a scan of computed styles on every layout. The first separate flag
field grew a style to 240 bytes. Packing the mode and three flags together
kept the 232-byte style, 176-byte declaration and 592-byte specified
style on x86-64 Linux with Rust 1.88.0. Read the mode through
`white_space()` now. The old field no longer exists.

All 24 WPT checksums passed. Debug and release each passed 152 CSS
and styled layout tests, eight WPT tests and strict Clippy for engine
library and tests and the embedded trim test. Scoped formatting,
the single-engine guard, documentation and staged diff checks passed.
Both profiles of the [replay](verification/rendering.md#offline-white-space-vectors)
matched the 22 newly supported spellings against literal cuts at both
widths. The existing invalid-value test now rejects a duplicate in
`wrap discard-before discard-before`, since `wrap discard-before`
is valid. The [unchanged selection](../tests/wpt/README.md#combined-observations)
has 402 matches, 185 known failures and five skips in 592 observations,
with no unexpected results. Whitespace accounts for 65 matches in 72 calls.
Five break-spaces cases and two preserve-breaks with nowrap remain open.
A separate release probe verified 240 explicit component orders. For
each of five modes and eight trim subsets it tried all six orders of
collapse, wrap and the grouped trim value, reversing active trim flags
and checking the canonical computed order. This adds no WPT rows.

Against `6b17fe6`, all 618 [allocation rows](../benchmarks/README.md#viewport-allocation-requests)
from the two release example binaries matched, as did all twelve
[scene and frame streams](../benchmarks/compact-edges.md#reproduction).
These workloads contain no trimming. A temporary probe using the same
counter measured layout alone at 320 px with 10 px advances. Each row
was `<div>A <a href=x> B </a> C</div>` with all three flags on the link.
The normal control omitted the four spaces. The scenes matched. One
row took 22 requests for 4,552 bytes against 15 for 3,780. With 1,000
rows the totals were 4,067 for 2,605,172 against 4,048 for 2,190,192.
The first probe linked the stale baseline library and failed its scene
comparison. Rebuilding and checking the flags confirmed the tested code.
These are requested bytes, with no timing or peak memory claim.

The import-free module smoke passed. Guest size increased from
3,224,716 to 3,235,784 bytes. With that same release guest, both
[Wasmi cases](../crates/isolator/tests/space_trim.rs) passed under debug
and release hosts, comparing complete native replies and independently
cut controls, including linked pixels, masks and hit regions.

The [fixed paint check](decisions/071-paint-checkpoint.md) failed with
`Output` at 5,753,000 fuel. Four of five release tests passed.
The failure diagnostic found 200 then 22,720 painted pixels starting
at 5,797,000 fuel. This does not pass the fixed check. Keep both fuel
settings unchanged and repeat on the combined build and Apple Silicon.
No Mac, signed, full workspace or live loading checks ran here.
No permission, distribution or gate change.

## Manual trial evidence

**2026-12-22 · Revision 0.79-trial-maintenance.1 · M4 · F03, S04**

The first [manual batch](decisions/160-trial-maintenance.md) on Apple
Silicon at 21:57:07 ET used staged tree
`3b0755ce70abeb0e11e3b2c71e9e57edc68a19e5`. Both Amazon responses
(723 and 314 bytes) failed validation. The initial diagnostic reported
only ValueError, so their exact failure reasons are unknown. Subsequent
offline checks cover disclosing fixed refusal categories. The repository
terms endpoint returned HTTP 403. Apple's list version 525, asset 33
exposed no publication timestamp in its top-level fields. The schema
and policy did not establish authenticated age or reuse permission.

The batch refused the set. Verified owner-only 0700 directory and 0600
file with just the attempt and no snapshots. No second request batch.
No update service, browser change, public page load or relaxation of
issuer, CT or webpki checks. The first 21 controls passed before the
attempt. All 23 final offline tests passed with and without Python
optimization on Linux and macOS, including restart and refusal cases.
No positive live snapshot, persistence under power loss or supported
distribution setup has been demonstrated.

## Offline CRL staging

**2026-12-22 · Revision 0.79-issuer-check.1 · M4 · F03, S04**

At base `6b17fe6`, the [manual check](decisions/159-issuer-check.md)
uses OpenSSL's command and a pipe for one pinned issuer. This keeps
the browser and its dependencies unchanged. Parsing a narrow command
report costs extra processes and can reject unfamiliar valid lists.
The initial test lacked a verifier. A subsequent oversized serial
control exposed a missing sign-bit allowance. Both integer checks now
reserve that bit within 20 octets.

The [nine tests](verification/network.md#offline-crl-staging) passed in
normal and optimized Python on x86-64 Linux (3.12.3, OpenSSL 3.0.13)
and arm64 macOS 27.2.1 (3.9.6, Homebrew OpenSSL 3.6.2). The two Python
file hashes, both issuer pins and nine fixture hashes matched across
hosts. Both synthetic signatures yielded number 2 and Unix seconds
1798761600 and 1798934400. Future, age 86,400 and exact expiry failed.
The wrong key printed `verify failure` on both hosts but exited zero on
Linux and one on the Mac. Require the exact success report as well as
the exit status. Both actual Amazon roles refused the synthetic input.

The single-engine guard, TLS formatting, 187-document validation and
staged whitespace checks passed on Linux. No Rust changes, build,
Clippy, workspace suite,
syscall trace or live CRL check. Scope mutations used report text.
The function supplies staging metadata only. Keep webpki and all M4
gates in force. Fresh public path evidence and rollback checks remain open.

## Document and response self-audit

**2026-12-22 · Revision 0.79-audit-pipeline.1 · M4 · A03, B06–B09, F01–F04, N01–N02, P01, S02–S04**

The [local review](decisions/153-audit-pipeline.md) traced HTTP bytes
through the scheduler, staged discovery, resource admission, native
raster and tab history. At `6b17fe6` six new C interface tests and one
extended Rust failure case failed. Inconsistent broker receipts could
advance discovery, and stale renderer callbacks could bypass Busy or
retain a copy. Deriving media from the pending operation avoids a second
ticket cache. Checking the receipt again costs comparisons but covers
callers outside Swift. Routing renderer replies through the broker's
existing queue check keeps one copy lifetime without changing the ABI.

The focused debug rerun passed all 16 receipt and failure tests after
the fixes. The [joined cases](../crates/session/tests/broker_freshness/pipeline.rs)
also passed. A final CSP mask of 3 survived both scans and the raster.
Only the expected sheet and GIF reached paint. The committed pixel was
green. Unsupported late metadata produced no fetch and a fresh read
committed. At 65 combined names and 1 MiB plus one byte the manifest
refused the excess. A cancelled prefix and rejected hops stayed charged.

The [scoped replay](verification/network.md#document-and-response-self-audit)
on Ubuntu 24.04.5 x86-64 with Rust 1.88.0 passed 156 tests in 24 suites
in each of debug and release, with zero failures or ignored cases. Both
profiles passed strict scoped Clippy. Formatting, the single-engine guard,
documentation checks across 187 documents and the staged diff check passed.
No workspace-wide suite, Mac, signed services, live traffic, privilege
changes or release publication. Repeat with the
intended guest and signed service callers, including active cancellation,
aggregate limits and profile behavior. M4 remains blocked.

## Raster wait ownership

**2026-12-22 · Revision 0.79-raster-owner.1 · M4 · A03, B13, N01–N02, S01–S04**

[ADR 151](decisions/151-raster-owner.md) bounds the ordinary v4 owner's
synchronous cleanup. The first simulated ECHILD test failed because
the old path signalled before checking wait ownership. With one pending
wait before SIGKILL, the C tests passed under -O0 and -O2. They covered
automatic reap refusal, ECHILD after actual waits, interrupted waits,
foreign results, signal refusal, the 250 ms cutoff, deferred wait states
and invalid, exact and excessive usage. The stuck and lost waits were
simulated. No real service was held indefinitely. Deferred polling costs
a retained service if termination never arrives.

On Linux x86-64 and arm64 macOS 27.2.1, Rust 1.88.0 passed all six
isolator library tests and strict library and binary Clippy in both
profiles with the paint checkpoint. The original v2 pause gave only
143 then 17,920 painted pixels on the first Linux v4 run. Moving v4
alone to 5,756,000 fuel then 5,000 put both observations inside the
fill at 4,800 and 37,440 pixels on both hosts. The v2 tests still saw
17,600 and 50,240. The guest, limits and pixel criteria stayed fixed.

The [signed matrix](verification/renderer.md#raster-wait-ownership)
used Swift 6.4.2, SDK 27.2, separate ad hoc roles and the release guest
in both host profiles. Linux and Mac matched the base archive for
`6b17fe6` and each of the 18 changed code and test files from staged
tree `50f8d65df8961464ee879f905de671d26b70c346` before documentation.
Both uninstrumented owners passed scan, frame, admission, delivery
Stop, recovery and all three altered identity controls. The bound
standalone substitution returned Unconfirmed with no bytes.

An initial paint test also passed on ordinary delivery alone. Requiring
no ordinary progress notice reproduced that false positive as a failure.
The dedicated pair then required the paint tag and both partial counts
before notifying the witness. The ordinary launcher confirmed forced
Stop and reaped the SIGTERM-resistant renderer after both explicit Stop
and abrupt exit of the sole lease writer. Operation 33 used a fresh
child and matched 31 except for its operation number. Foundation returned
Unconfirmed without bytes and refused 33 in both cases.

The witness remained connected. Full peer and launcher death, uninterrupted
paint, image decode and other OS versions remain unverified. The public
SDK review found no supported launch constraint for the ordinary wait
owner or equivalent forced termination and per-child peak for Foundation.
Keep the two paths separate, trusted and offline. Scoped Rust formatting,
the single-engine guard, 187-document validation and the staged whitespace
check passed on Linux. No broker, entitlement, public access or release
change. No workspace or composition run.

## RGB custom properties

**2026-12-22 · Revision 0.79-variable-color.1 · Offline M6 · X1, R05–R06, R08, S03, V01–V04**

[ADR 154](decisions/154-variable-color.md) adds `:root` and case-sensitive
variables for solid colors. The original [pinned rows](../tests/wpt/README.md#color-selection)
113–114 at `6b17fe6` retained both prior colors. Requiring the references
before implementation produced exactly those two color mismatches.
A separate copy with different root numbers also failed. This control
distinguishes correct substitution from inheriting the expected red
on computed failure. No fixture or upstream script changed.

The ordinary cascade supplies both passes. Local dependency closure
counts unused fallbacks and excludes only cycle members. Reusing
component lists prevents token fusion and keeps the RGB and math
grammars in one place. A bounded linear table avoids per-style maps
on pages without definitions at the cost of scanning up to 32 entries.
The first boundary run exposed an unbounded borrowed name token.
The template parser now checks text fields before retaining them.

On Linux x86-64 with Rust 1.88.0, all 24 WPT checksums and the fixture
manifest matched. The [focused checks](verification/rendering.md#offline-css-color-vectors)
passed in debug and release with 79 CSS unit tests, three native frame
tests and eight WPT tests. All 102 positive and 40 negative color
declarations matched. Both original values and both varied roots gave
exact RGBA8. Of 592 observations, 382 matched (+2), 205 were known
failures (−2) and five skipped (unchanged). No unexpected results.
The earlier `var(--r)` rejection in math now has computed failure
coverage. The malformed `var(r)` still fails during parsing.

The before and after x86-64 sizes in bytes were identical for `Color`
(16), `Declaration` (176), temporary `Specified` (592) and `Computed` (232).
These exclude heap storage and the added optional ancestry pointer.
The release offline example grew from 3,713,848 to 3,767,544 bytes.
The release guest grew from 3,224,756 to 3,247,233 bytes, SHA-256
`35bd25addbd21c88c99b4f80cd974de10198b4d11303040485a00e7d0d427d4b`.
`sh tests/module.sh` passed, including the zero-import check.

Both [paired runs](decisions/154-variable-color.md#no-variable-control)
of six no-variable workloads passed the frame and resize controls.
At 100,000 nodes the paired median CSS change was +1.53 ms then
−3.05 ms, with median absolute deviations 4.03 and 46.88 ms.
The shared host was noisy. No speed or regression conclusion.

The release embedded guest passed five RGB and four page-style tests.
All four style masks matched native replies, including exact 32 × 32
variable frames and fallback after repeated doubling. The fixed
[partial paint](decisions/071-paint-checkpoint.md) suite passed four
of five. At 5,753,000 fuel the pending fixture failed with `Output`.
The test-only diagnostic at 5,773,000 saw 152 then 18,560 pixels.
Leave calibration and production unchanged. Repeat on the combined
guest on both hosts before accepting a new point.

Formatting, strict engine all-target and embedded RGB and page-style
Clippy, the single-engine guard, documentation and staged whitespace
checks passed. No workspace suite, Mac build or live page. Public access,
script, privacy and distribution gates are unchanged.

## Offline Mac signature checks

**2026-12-22 · Revision 0.78-mac-crypto.1 · M4 · F03, S04**

Following the [platform refusal](#offline-apple-trust-study), the owner
approved a separate [libcrypto test](decisions/150-mac-crypto.md). The
[replay](verification/network.md#offline-mac-signature-checks) at staged
tree `11835f8cdff2084d26de186aedffaf1e66127096` used the existing
Homebrew OpenSSL 3.6.2 archive and headers on arm64 macOS 27.2.1.
Both debug and release passed the two private Rust tests, strict scoped
Clippy, ad hoc signature and entitlement checks, and the direct dependency
check. The initial sandbox run could not find relative paths. Resolving
the sealed resource directory from the executable fixed this without
granting external file access.

Both runs verified the Amazon path at Unix second 1740304936 and the
embedded Argon2025h1, Wyvern2025h1 and Yeti2025 signatures. All six
path and twelve SCT refusals passed. Both issuer signatures on the
synthetic chain matched, including the signed issue and expiry times.
Webpki accepted the future and 24-hour-old controls. The additional
test refused both, as well as expiry at equality, wrong key, swapped
issuer and revoked leaf. No authenticated current public path follows.

Linux x86-64 passed the same two private Rust tests and strict scoped
Clippy in both profiles. A changed list in a temporary copy failed its
hash check before compilation. The Mac experiment does not prove zero
network syscalls. No public URL was loaded, no keychain access requested,
and no browser code, dependencies or entitlements changed. The update
feed, production use and M4 remain unapproved or blocked.

## Combined CSS and trust checks

**2026-12-22 · Revision 0.77 · M4, M6 · F03, R05–R09, S01–S04**

At `15882cb`, Linux and Apple Silicon release tests agreed on 380
matches in 592 [CSS observations](../tests/wpt/README.md#combined-observations).
List items added 22, color calculations 34 and preserved wrapping five.
The remaining 207 known failures comprise 176 display, 29 whitespace
and two color cases. Five skips, no unexpected results. Both hosts
passed all seven embedded style tests, including calculated marker
hits, as well as three broker preflight controls. Linux passed 259
release engine tests and strict all-target engine Clippy.

The original [paint checkpoint](decisions/071-paint-checkpoint.md)
failed on both hosts before the combined guest had painted its first
complete row. Moving only the study's first pause to 5,753,000 fuel
left both observations inside the fill. With the same 5,000-unit second
slice both hosts saw 17,600 then 50,240 pixels and passed all five
checkpoint tests, strict release isolator Clippy and the single-engine
guard. Linux also passed 259 debug engine and seven debug WPT tests.
Production limits and the required pixel pattern are unchanged.

The [cold development-signed build](decisions/140-signed-evidence.md#combined-build-at-15882cb)
matched both expected windows on Apple Silicon. The lock, tools and all
five direct link sets matched the earlier observation. A local check
verified the recorded tree and full JSON digest. Only the disposable
renderer contained the complete ordinary guest.

Two clean [Apple compiler replays](decisions/139-apple-inputs.md#combined-renderer-replay)
matched. Only the remapped renderer changed. After updating the complete
record pin, the [dependency comparison](decisions/144-audit-review.md)
stayed byte-identical and all 27 offline audit tests passed. The
[personal audit](self-audit.md) remains partial. The
[Apple trust trial](decisions/148-offline-trust.md) supplied no
authenticated status or CT evidence and the [one-use grant](decisions/142-release-handshake.md)
assumes a cooperating child. Neither authorizes public loading.

## Marker color integration

**2026-12-22 · Revision 0.77-marker-color.1 · M6 · R05–R06, R08–R09, S03**

On Linux the [combined mask test](verification/rendering.md#offline-display-vectors)
compared the guest's marker color and link hit against native and literal
controls. At the 15 px sign boundary, changing the winning font from
14 px to 16 px switched blue ink to red. Blocking the stylesheet removed
the marker. A syntax check alone would miss stale inherited colors.
The integration also fixed the size test's module paths after the
list defaults moved. Computed styles remained 232 bytes and declarations
176 bytes on this host.

The release guest passed four page-style and three RGB cases. All seven
WPT tests and strict page-style Clippy passed. Before pre-wrap, 375 of
592 observations matched, 212 were known failures and five skipped.
Repeat the fixed paint and target checks on the combined guest.

## Dependency comparison replay

**2026-12-22 · Revision 0.77-personal-audit.2 · M4 · F03, S04**

Replayed the [three pinned comparisons](verification/network.md#review-deltas)
on Linux after integrating the status review. All three archive hashes
matched and the path report reproduced SHA-256
`1f0b2c9885c3b664c792ab5941640e1c0b9fbda082fc7effb1a2e1b4ed38b7c7`.
All 27 Python audit tests passed normally and optimized. The
[self-audit](self-audit.md) now links the dependency findings to the
browser boundaries. The Apple experiment remains test-only. Public
admission and updated target evidence remain open.

## Personal self-audit

**2026-12-22 · Revision 0.77-personal-audit.1 · M4 · F02–F03, S01–S04**

Ayan chose a [local self-audit](decisions/149-personal-audit.md) for
his personal browser. The [first pass](self-audit.md) traced public
trust to request serialization and checked the limits of the signed
fixture evidence. The Linux guard, 24 inventory tests and 29 scoped
release tests passed at `f03f752`. Source and artifact identity,
authenticated status, CT, isolation and target evidence remain open.
The offline Security.framework experiment has separate, test-only
approval. No feed, live connections or production policy change.

## Target paint replay

**2026-12-22 · Revision 0.77-target-paint.1 · M6 · R08, V03–V04**

Two [Apple Silicon runs](../benchmarks/paint-work.md#apple-silicon-replay)
each matched 76,245,883 scene and frame bytes across the six workloads
at `debf688` and `9e088a9`. Both measured 20 alternating pairs per case
after three warm-ups. The 100,000-node median paired scroll differences
were −38.33 and −38.56 µs. Color repaint moved the other way by 0.50
and 0.25 µs. These are retained CPU paints only. The runs do not measure
script, layout, IPC or presentation. No acceptance threshold follows.

Three Linux controls recomputed all 24 summary rows, checked workload
identity and verified Darwin RSS parsing. The two original controls
passed on the Mac before capture. Both source trees and both transferred
report digests matched. The ordinary benchmark and engine are unchanged.

## Single-use owner study

**2026-12-22 · Revision 0.77-atomic-owner.1 · M4 · A03, S01–S04**

The [single-use owner](decisions/141-atomic-owner.md) combines a
kernel-constrained launch with forced termination and individual
wait4 accounting for fixed work in a fork of that image. This avoids
a second pathname launch and the need for exclusive resume rights.
It costs another process and limits the worker to async-signal-safe
calls. The outer owner still has Foundation's termination limits.
No service, dependency, permission or gate changed.

Used `f03f752` plus this study. Copied only the study, the unchanged
Identity and BoundHelper sources, the two existing sandbox entitlement
files and tests/isolation_roles.py into private Mac scratch space.
SHA-256 of the path-sorted SHA-256 manifest matched Linux and Mac at
`6ee344b969164af6194eefca92eb5a7dbabdf1245d9cf1e9a33fae1bc6bfafee`.
The portable checks initially failed on the missing evidence module
and the Mac build on missing worker source. After the first debug pass,
added a live lease check before reporting progress to exclude an
already-closed pipe.

Both final [builds](verification.md#single-use-owner-study) passed on
arm64 macOS 27.2.1 (26B131), SDK 27.2, Apple Clang 21.0.0 and Swift
6.4.2 with warnings as errors. Both rejected wrong static hashes and
roles, checked the six worker imports and signed grants, and confirmed
both EOFs and owner exit zero in each trial. Observations show worker
CPU microseconds and peak resident bytes from the terminal wait.

| Work | Debug status | Debug CPU / peak | Release status | Release CPU / peak |
| --- | --- | --- | --- | --- |
| Eight rows | Exit 0 | 188 / 1146880 | Exit 0 | 243 / 1146880 |
| Four rows, cooperative | SIGTERM at 1 ms | 176 / 1146880 | SIGTERM at 1 ms | 236 / 1146880 |
| Four rows, resistant | Pending at 250 ms then SIGKILL | 184 / 1146880 | Pending at 251 ms then SIGKILL | 173 / 1146880 |

All four portable tests and shell syntax passed on Mac (Python 3.14.4)
and Ubuntu 24.04.5 x86-64 (Python 3.12.3, also optimized). Linux
Rust 1.88.0 formatting, single-engine guard, documentation and staged
whitespace checks passed. No Rust target changed for Clippy. Removed
the private Mac directory. No workspace suite, kernel substitution
replay, other OS versions, XPC work, signing account or live loads.
Keep both services blocked on a safe runtime boundary, live limits
and cleanup after owner failure.

## Cooperative release study

**2026-12-22 · Revision 0.77-release-handshake.1 · M4 · A03, S01–S04**

Verified on synthetic fixtures only. [ADR 142](decisions/142-release-handshake.md)
allows the helper to enter with empty pipes. The parent checks the
running image before assignment and again before normal approval.
Separate control and page pipes cost an extra descriptor but allow
independent counts before and after approval. Requiring control EOF
prevents trailing grants. Unlike suspension this relies on cooperation
from the first instruction. Neither approach supplies atomic binding.

Used `f03f752` plus this change. Copied only the new study, unchanged
`tests/owned-launch/{identity.c,launch.h}` and the existing Browser and
Raster entitlement inputs to a private Mac directory. SHA-256 of the
path-sorted `shasum -a 256` manifest on both hosts was
`194935679123eea4d8bbe416551d537f97a96cb2aa34ddda95907378aecadd78`.
Removed the temporary build and inputs after verification.

The gate test first failed on the absent header. After the initial
12 cases passed, review found that partial assignment EOF could look
like an empty stream. The extended transcript initially failed at the
new row. Distinguishing partial input from clean EOF now requires a
distinct refusal. Both [Mac commands](verification.md#cooperative-release-study)
passed all 13 cases with Apple Clang 21.0.0, SDK 27.2, Python 3.14.4,
arm64 macOS 27.2.1 (26B131), warnings as errors and ad hoc hardened
signatures. No skips. All 26 matching waits reported exit zero and
every output pipe reached EOF.

| Cases per build | Events | Dynamic result | Early calls | Total calls / writes / bytes |
| --- | --- | --- | --- | --- |
| Early start | HE | No check | 0 | 0 / 0 / 0 |
| Wrong role, wrong hash | HE | −67050 each | 0 | 0 / 0 / 0 |
| Partial assignment, stale operation, foreign challenge, malformed tag, truncated grant | HD | 0 | 0 | 0 / 0 / 0 |
| Late grant | HL | 0 | 0 | 0 / 0 / 0 |
| Repeat, revocation, timeout | HGD, HGR, HGT | 0 | 0 | 0 / 0 / 0 |
| Normal release | HGY | 0 twice | 0 | 1 / 1 / 1 |

Per-child CPU ranged from 1,354 to 15,586 µs in debug and 1,485 to
8,724 µs in release. Peak resident bytes were 1,867,776 or 1,884,160
in debug and 1,884,160 in release. These are terminal measurements only.
The portable gate and four transcript tests also passed on Ubuntu
24.04.5 x86-64 with GCC 13.3.0 at both optimization levels and Python
3.12.3 with and without optimization. Shell syntax, Rust 1.88.0 format,
single-engine, documentation and staged whitespace checks passed.

No Rust sources changed. Clippy, the full suite, other macOS releases,
forced failure cleanup and actual services were not exercised.
Keep kernel launch binding, live limits and service verification open.
No dependency, permission, public access, scripting or distribution change.

## Revocation evidence for fixed paths

**2026-12-22 · Revision 0.77-status-bundle.1 · M4 · F03, S03–S04 · Test only**

Neither retained public chain includes a matching issuer CRL. With
the unchanged root set, both server paths and names verified at their
historical instants. Strict checking rejected an ephemeral test list
with the Amazon root name for a bad signature on Amazon and unknown
status on TÜBİTAK. Both instants failed the public clock check. At
the first permitted second both leaves had expired. No positive public
evidence, trust change or activation.

At `f03f752` the new regression first returned success for a replacement
leaf with the original signed lists. [ADR 143](decisions/143-status-bundle.md)
now binds the generated review to three copies of the approved DER.
This costs memory and requires a new review even for same-key reissuance.
Strict checks alone accepted separate leaf, intermediate and root
replacements. The review rejected all three and refused an earlier
clock after restoring the original leaf.

The [focused checks](verification/network.md#revocation-evidence-for-fixed-paths)
ran on Ubuntu 24.04.5 x86-64 with Rust 1.88.0, one job and incremental
builds disabled. All 13 fixture hashes matched. The normal TLS tree
excluded rcgen and rustls. All 71 locked offline TLS tests passed in
debug and release with none ignored. All five binaries per mode and
the 12 CRL cases separately passed under `strace -f -qq -e trace=%network`
with zero network calls. TLS formatting, strict all-target TLS Clippy,
`sh tests/single-engine.sh`, `python3 tests/documentation.py` (176 documents)
and `git diff --cached --check` passed.

No broker, workspace suite, Mac or public network run.
Current issuer coverage, independent issue times, rollback
protection across review changes and restarts, and authenticated CT
remain open. No generated list enters the handshake. Separate approval
for test-only Security.framework evaluation leaves the update feed and
production use unapproved.

## Dependency self-audit

**2026-12-22 · Revision 0.77-audit-review.1 · M4 · A03, F03, S04**

At `f03f752` [two downstream assessment files](decisions/144-audit-review.md)
identify a ring delta ending at 0.17.14 and a rustls-webpki sequence
ending at 0.103.16. The latter leaves seven source paths added or changed
in 0.103.17. All 24 Apple ring translation units match 0.17.11, but
headers, build logic and bindings changed. Only two of 179 current Wasmi
source and build paths match the Runtime Verification baseline in place.
Exact paths avoid assigning credit across moves at the cost of counting
renames twice. Published reviews supply historical context only.

The self-audit traced entropy error propagation, record retirement,
selected-path exclusions, missing issuer and CT evidence, portable
dispatch and store limits. The reference server shares ring. Guest
fuel does not cover module parsing, and linear memory omits host
copies. Repeat target build, linkage, resource and isolation checks
on the intended candidate.

On Linux the [offline comparison](verification/network.md#review-deltas)
repeated the five target trees, 20 archives, 1,642 unpacked files and two
entitlement inputs. Normal and optimized Python runs produced identical
output and passed all 27 audit-scope tests. A substituted Wasmi archive
failed before parsing. The local TLS diff had 16 paths, four affecting
the ordinary library. The lock and crates matched `fb22b50`.

In debug and release, 41 TLS and three isolator library tests passed,
along with seven TLS application and eleven handshake tests. Strict
all-target Clippy passed for both packages. After normalizing relative
includes, the six libraries' Linux inputs matched the checked packages
and four generated IR files with Apple hashes. Both profiles included
all seven changed or added webpki sources and the Wasmi loop backend.
Formatting, the single-engine guard, 176 documents and the staged diff
passed.

No Apple build, signing, external engagement or workspace suite. This
partial self-audit closes no activation gate.

## Calculated RGB channels

**2026-12-22 · Revision 0.77-rgb-calc.1 · Offline M6 · X1, R05–R06, R08, S03, V01–V02**

[ADR 146](decisions/146-rgb-calc.md) adds bounded math to RGB and alpha
in both syntaxes. Constant math folds during parsing. Font-dependent signs
share a tree only during cascade so each match sees its own winning sizes.
The line-height evaluator would give percentages a font basis and clamp
intermediate arithmetic. A separate parser costs code but keeps those
rules out of color calculations. No new dependencies or gate changes.

On Linux x86-64 with Rust 1.88.0, the original `f03f752` matched 106 of
142 [pinned colors](../tests/wpt/README.md#color-selection). Before the
implementation, requiring the new results exposed exactly 34 mismatches.
The native paint control lost its border and the guest returned white
instead of blue. The old rejection of `calc(.5)` alpha is now an exact
acceptance check. Mixing a number with a percentage still fails.

All 24 checksums matched. The [targeted tests](verification/rendering.md#offline-css-color-vectors)
passed in debug and release with 67 CSS unit tests, two native scene
and pixel tests and seven WPT tests. The 100 accepted declarations and
40 invalid rejections matched in both prior-color documents. Only the
two variable rows failed as expected. Across 592 observations, 353
matched, 234 were known failures and five were skipped. No unexpected
results, crashes or timeouts in those runs. The bundled reader reflow
check (`cargo test --offline --locked -p browser --lib color_page`)
also passed in both profiles.

Measured native sizes in bytes with `size_of` before and after. `Color`
grew from 8 to 16 and temporary `Specified` from 568 to 592. `Declaration`
stayed at 176 and `Computed` at 232. These sizes exclude expression
allocations. The locked release guest grew from 3,191,209 to 3,204,832
bytes under `sh tests/build-renderer.sh`. No peak memory or timing claim.

The rebuilt Wasm guest passed three `modern_rgb` and two `page_style`
tests in release. All four policy masks gave the expected pixels for
ordinary and calculated colors, including acceptance at 32 nested
signs and fallback at 33. Formatting, strict Clippy for engine all
targets and both embedded isolator test targets, the single-engine
guard, documentation and staged whitespace checks passed.

The release `isolator` library with `paint-checkpoint` passed four of
five tests. The fixed 5,698,000 fuel pause failed with `Output` on
this guest. The diagnostic at 5,694,000 observed 33,600 then 66,240
pixels. It cannot satisfy the fixed check. Recheck the combined guest
on both hosts before integration. Calibration is unchanged. No workspace
suite, Mac, signed, live load or scripting checks. Public access and
distribution remain disabled.

## Block flow list items

**2026-12-22 · Revision 0.77-list-flow.1 · M6 · X1, R04–R09, S03, V01–V04**

[ADR 145](decisions/145-list-flow.md) adds explicit CSS list items with
outside disc and decimal markers and inherited marker suppression.
A text prefix would affect wrapping. A block alias would omit the marker.
The iterative traversal saves numbering across nested lists and adds
one measured text item per visible marker. Move fixture defaults beside
specified declarations and isolate link compaction to keep the two
traversals focused. Keep the styled `li` default at block to preserve the
pinned reader workloads. No changes to M1, UI, dependencies or gates.

**Regression evidence.** On `f03f752` the revised parser count and four
layout cases failed. All 22 newly expected display matches retained both
prior values. An initial counter lifetime check at the next item leaked
3 into an unrelated, deeper sibling branch. Ending the scope explicitly
below the remaining siblings restored 1. The regression stays in the
[layout suite](../crates/engine/src/styled/tests/list_flow.rs).

**Linux x86-64 · Rust 1.88.0 · one job · incremental off.**
`cargo test --offline --locked -p engine --lib --test wpt -- --nocapture --test-threads=1`
passed 237 unit and seven WPT tests in debug and again with `--release`.
Of [275 display calls](../tests/wpt/README.md#display-selection), 95
matched, 176 remained known failures and four were skipped. Valid lines
25, 53–54, 70–77 and computed lines 28, 55–56, 72–79 improved.
[Combined](../tests/wpt/README.md#combined-observations), 341 of 592
matched, 246 remained known failures and five were skipped. No unexpected
results, crashes or timeouts. The eleven spellings matched complete
scenes and RGBA at 320 and 1024 px. The signed integer edges, marker
hits, image arrival, empty items and paint cancellation passed.

All twelve release [comparison streams](../benchmarks/compact-edges.md#reproduction)
matched the base byte for byte at 1024 and 320 px. This checks HTML,
complete scenes and 1800 px high frames using only the driver's compare
calls. The six generated edge trees supplement the six retained workloads.
Raw [viewport-alloc](../benchmarks/README.md#viewport-allocation-requests)
outputs from separate release builds before and after matched byte for
byte on all six cases. Compare the example's complete stdout per case,
including all three warm-ups and 100 measured rows. This tests allocation
requests in those existing scenes. No timing or new marker cost claim.

A temporary native release probe used zero body margins, 10 px line
height, decimal markers, a one-pixel advance per byte and empty adjacent
divs after six fixed nodes. At 99,999 and 100,000 total nodes, it emitted
99,993 and 99,994 labels in order with the expected final label and
height. One more node failed parsing. The first probe omitted the margin
reset and measured the expected extra 16 px. No full-size raster claim.

`sh tests/module.sh` passed on Node 24.22.1 with zero imports.
`sh tests/build-renderer.sh` produced SHA-256
`610e21d66442a2f4409da7785205ee1ecfa62a01a4c9238622da3796bb2ce117`.

Using the identical wasm32 release artifact as `BROWSER_RENDER_MODULE`,
`cargo test --offline --locked --release -p isolator --features embedded --test page_style --test page -- --test-threads=1`
passed six tests. All four [marker policy replies](../crates/isolator/tests/page_style.rs)
matched native bytes. Only mask 2 showed linked red marker ink. The
content link survived every mask. First, middle and last windows of the
64 KiB page matched as well.

**Checkpoint open.** With the release guest above,
`cargo test --offline --locked --release -p isolator --lib --features paint-checkpoint -- --nocapture --test-threads=1`
passed four of five. The fixed 5,698,000 fuel observation failed with
`Output`. The [test-only diagnostic](decisions/071-paint-checkpoint.md)
reported 83 then 12,800 pixels at 5,714,000 plus 5,000. Leave calibration
unchanged. Review the combined module on both hosts before integration.

Formatting passed for engine and isolator. Strict offline locked Clippy
passed on all engine targets in both profiles and the release embedded
isolator page_style target. All 16 fixture and 24 WPT checksums,
`sh tests/single-engine.sh`, `python3 tests/documentation.py` (176
documents) and `git diff --cached --check` passed. No workspace-wide
suite, Mac, live browsing or signed checks. Inline items, flow-root,
other marker styles and reversed numbering stay outside this slice.

## Offline Apple trust study

**2026-12-22 · Revision 0.77-offline-trust.1 · M4 · F03, S04**

[ADR 148](decisions/148-offline-trust.md) tests the additional veto
approved at 20:38 ET. The Amazon server path, name, time and exclusions
passed webpki at Unix second 1740304936. The anchor from the reviewed
DER equalled the selected anchor. Missing and wrong issuers, removal of
the selected root, wrong name and expiry failed the Rust checks.

The ad hoc sandboxed client confirmed fetching disabled and the exact
leaf, M03 and root DER in order on all three evaluations. The installed
Security.framework supplied no positive result. All three returned
recoverable trust failure (5) with **absent** CT, revocation checked
and revocation valid-until fields.

| Input | OSStatus | Additional diagnostics observed in a separate debug run |
| --- | --- | --- |
| Original name and time | −67825 | Revocation check failed and CT validation required |
| `wrong.invalid`, same time | −67825 | Same issues plus a hostname mismatch |
| Original name at 1746057600, one second after expiry | −67635 | Revocation check failed and certificate outside validity |

The initial expectation of separate name and expiry codes failed.
`SecTrustEvaluateWithError` reports the most serious issue. Its documented
underlying error descriptions helped explain the controls. Never parse
localized text for trust or infer a CT verdict from an error. Pin the
actual codes and absence of evidence on this setup. A different result
needs review. Keep mandatory positive revocation even though it can mask
other errors. No soft-fail comparison or incomplete path sent to macOS.

Used `f03f752` plus the [study](verification/network.md#offline-apple-trust-study).
The SHA-256 of the five-file `shasum -a 256 tests/offline-trust/*`
manifest matched across hosts at
`59196c334f2efceeace17ed3087bba71bb05d3367d79c04f97297e2852e1e426`.
Linux x86-64 debug and release passed all seven path tests and strict
scoped Clippy with Rust 1.88.0. The Mac transfer initially lacked the
example entry required by the protocol manifest. Adding the unchanged
entry fixed Cargo discovery. The Swift controls first failed to build
without the evaluator. Debug and release then passed the same seven
Rust checks, strict Clippy, Swift controls and refusal replay on arm64
macOS 27.2.1 (26B131), SDK 27.2, Swift 6.4.2 with warnings as errors,
Rust 1.88.0 and Python 3.14.4. Strict signature verification and the
single App Sandbox entitlement check passed. Removed private build
directories. Rustfmt, strict Swift formatting checks with four-space
indentation, shell syntax, single-engine guard, 176-document validation
and staged whitespace checks passed.

No authenticated fresh issuer coverage or CT qualification. No evidence
of log state, rollback resistance, daemon isolation or absence of ambient
lookup, persistence or traffic. No live requests by the test, keychain
APIs, OS changes, workspace suite, broker integration, positive platform
control, cancellation trial or gate change. Keep public loading blocked.

## Wrapping preserved spaces

**2026-12-22 · Revision 0.77-preserve-wrap.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 147](decisions/147-preserve-wrap.md) adds inherited pre-wrap and
three aliases in styled flow. A preserved separator stays with the
preceding group through closing edges. Its width still counts for paint
and hit testing. Giving every space a break would split the sequence.
Tabs in pre and pre-wrap use the block's eight-space grid, with one
scene blank per tab so the pinned font paints no fallback glyph.

At `f03f752`, debug reproduced 38 matches and 34 known failures. Changing
expectations first exposed exactly five mismatches, the declaration
failure on valid line 17 and ten failing layout checks. Two follow-up
tests caught a 70 px reservation for 90 px of missing-image text and an
offscreen 4,097-tab run escaping measurement. Reserve the furthest run
edge and check the blank run before applying its tab advance.

An initial [release comparison](../benchmarks/compact-edges.md#reproduction)
matched all twelve scenes and frames against `f03f752`. Each index reflow
requested four extra allocations and 52 more bytes. The other five
workloads matched. Splitting existing plain pre text into words grew
its strings in steps. Keep that text whole when no tab needs positioning
and no pending pre-wrap space can start a break. A mixed-mode test
checks the latter exception.

Linux x86-64, Rust 1.88.0, one build job with incremental builds off.
`cargo test --offline --locked -p engine --lib --test wpt --example viewport --example viewport-alloc -- --nocapture --test-threads=1`
passed in debug and with `--release`, each with 244 engine, seven WPT,
three viewport and six allocation tests. The [white-space selection](../tests/wpt/README.md#white-space-selection)
now matches 43 of 72 calls with 29 known failures and no skips.
All five prior modes survive rejected input. The [combined selection](../tests/wpt/README.md#combined-observations)
has 324 matches, 263 known failures and five skips across 592 observations.
No unexpected results, crashes or timeouts. Engine formatting, strict
all-target engine Clippy, 24 WPT and 16 fixture checksums and the
single-engine guard passed. Documentation validation covered 176 documents.
The staged whitespace check passed.

After the fix, all twelve release comparison streams again matched at
both 320 and 1024 px. Running the release `viewport-alloc` example
directly for index, guide, color, 1000, 10000 and 100000 produced
identical scroll, reflow and paint counts and requested bytes across
618 cycles. The six case headers and rows matched both `f03f752` and
the [retained Linux rows](../benchmarks/results/viewport-alloc-931f4ff-a.txt).
One run per build checks parity on existing workloads. No timing,
live memory or pre-wrap cost claim.

[Authored checks](verification/rendering.md#offline-white-space-vectors)
matched exact scenes and pinned RGBA against explicit breaks at 40
and 320 px. A separate temporary check enumerated all 1,024 five-character
strings of A, space, tab and LF. With unit advances, all line counts and
widths matched an independent word and tab-stop calculation, both plain
and in per-character bold spans, at widths 1–4, 8, 9, 16 and 17
(16,384 comparisons). A temporary extension of [the Wasm smoke check](../tests/module.mjs)
on Node 24.22.1 compared complete v2 replies for the four spellings.
All matched 38,520 and 307,292 bytes respectively, including linked
regions. Pre-line differed at both widths. With 4,095 and 4,096 scalars
in a word and its trailing spaces, the guest returned a frame. At 4,097
it returned only the 32-byte layout error.

`sh tests/module.sh` and `sh tests/build-renderer.sh` passed. The
import-free release module SHA-256 was
`ac0f7e520421b4942d3521e5445bf5c5e7fdf7899ca340188c7ffdab4ef14158`.
With `BROWSER_RENDER_MODULE=$PWD/target/renderer.wasm`,
`cargo test --offline --locked --release -p isolator --lib --features paint-checkpoint -- --nocapture --test-threads=1`
passed four of five checks. Before the plain pre allocation fix the
[fixed fuel pauses](decisions/071-paint-checkpoint.md) showed 33,280
then 66,560 painted pixels. After rebuilding, the first 5,698,000
fuel pause failed with `Output`. The test diagnostic found 218 then
24,000 pixels at 5,714,000 plus 5,000 fuel. This leaves the fixed
checkpoint failing. No calibration edit. Recheck the combined guest
on both hosts before relying on partial paint evidence.

The remaining whitespace cases cover five break-spaces calls, two
orders of preserve-breaks with nowrap and 22 trimming combinations.
No CSSOM, general Unicode, custom tab-size, workspace-wide, Mac, signed
launcher or public-load checks. No UI, dependency, permission or gate change.

## Combined ownership and evidence checks

**2026-12-22 · Revision 0.76 · M4 and M6 · F03, S01–S04, R05–R09**

At `fb22b50` the combined release guest passed all five isolated
checkpoint tests on arm64 macOS 27.2.1 and Linux x86-64. The existing
fixed pauses observed 22 then 7,360 pixels on both platforms. The first
count is only six above the minimum. Recheck after any guest change.
Both hosts also passed the RGB and display policy tests, all three
broker preflight checks and all seven WPT checks. Of 592 observations,
319 matched, 268 remained known failures and five were skipped. No
unexpected results. The source suite now includes signed artifact
metadata tests and synthetic child wait receipts.

Two [Apple release input builds](decisions/139-apple-inputs.md#combined-renderer-replay)
agreed. Only the renderer row changed from the earlier 67-row record.
The [development-signed composition](decisions/140-signed-evidence.md#combined-build-at-fb22b50)
matched two page bands and refused both wrong callers. Its five file
hashes were stable across the run. The compiler recipe remaps paths and
the signing recipe does not. Their different guest hashes cannot establish
binary identity across those recipes. No independent audit or public trust
approval follows from this work.

The [four further archive checks](decisions/127-issuer-seven.md#further-offline-comparison)
yielded no exact matches for the six remaining records. Keep all 15
denials. The public handshake cannot accept the current empty status
source. The owned-child study still lacks atomic launch binding. All
public loading and distribution gates remain closed.

## Redirect admission

**2026-12-22 · Revision 0.76-fresh-hop.1 · M4 · F02–F03, N02**

Two independent reference server connections used the same certificates.
Only the first hop received the private test root. The server returned
an encrypted same-origin redirect after the exact expected GET. The
successor used the public driver and a changed IPv4 answer. The client
sent one ClientHello only. Both the private-chain refusal and cancellation
during the server flight retired the ticket and left no automatic retry.

All three Linux [preflight cases](verification/network.md#redirect-admission)
and 69 TLS tests passed in debug and release. Both preflight traces made
zero network calls. Strict all-target Clippy passed for TLS and broker.
The first test peer attempted a second response on the client's close
notification. Requiring one complete request fixed the fixture.
The [status check](decisions/135-status-veto.md) separately tests missing
evidence under a substituted anchor. No authenticated public issuer
corpus or CT verifier is available. No positive public session, network
entitlement or public loading.

## Arm64 artifact record

**2026-12-22 · Revision 0.76-signed-evidence.2 · M4 · A03, S04**

The opt-in [cold build](decisions/140-signed-evidence.md#cold-build-at-2b9f6ae)
passed on arm64 macOS 27.2.1 with SDK 27.2, Swift 6.4.2, Apple clang
21.0.0 and Rust 1.88.0. The clean source tree and lock digest matched
Linux. All five signed files and the renderer bytes matched before and
after the run. Both page bands matched 2,097,152 bytes. The normal
receipt, held Stop, policy and Back checks passed. Each service refused
the mismatched caller separately. All three artifact controls also
passed on the Mac. The temporary signed app was removed. No new
privileges, public access, distribution or independent audit claim.

## Signed artifact observations

**2026-12-22 · Revision 0.76-signed-evidence.1 · M4 · A03, S01–S04**

Add an explicit [five-file observation](decisions/140-signed-evidence.md)
to the local development composition. The three portable controls verify
architecture, module placement and direct import handling, including
missing, duplicated and foreign module cases. The three signing input
tests and shell syntax passed on Linux. An actual record requires a
clean source revision and the separate signed run. No product change.

## Suspended child study

**2026-12-22 · Revision 0.76-owned-launch.1 · M4 · A03, S01–S04**

[ADR 133](decisions/133-owned-launch.md) keeps the experiment separate
from the app and services. A C owner can dynamically validate and reap
its own suspended fixture under the existing sandbox grants. It can force
termination where Foundation offers SIGTERM. Waiting exclusively does
not reserve SIGCONT. Keep atomic launch binding, public input, scripting
and distribution blocked. No change to owners, grants or dependencies.

Used `debf688` plus this change. Copied only the study and unchanged
entitlement inputs to a private Mac directory. SHA-256 of the sorted
SHA-256 manifest on both hosts was
`cd319afc08af1867f643e03ee02c955e4914945c19d34b9a299caf81f43823bb`.
The controls first failed on missing receipt code and child source.
The first entitlement read needed explicit XML for plistlib. Both
[debug and release commands](verification.md#suspended-child-study)
then passed with Apple Clang 21.0.0, SDK 27.2, arm64 macOS 27.2.1
(26B131), Python 3.14.4, ad hoc hardened signatures and warnings as
errors. Final observations below show CPU microseconds and peak bytes
from each terminal wait. Every case reached EOF.

| Case | Dynamic result and output | Terminal result in both builds | Debug CPU / peak | Release CPU / peak |
| --- | --- | --- | --- | --- |
| A | 0, AR | exit 0 | 1865 / 1884160 | 1698 / 1867776 |
| B | 0, BR | exit 0 | 1835 / 1884160 | 1522 / 1884160 |
| B with A hash | −67050, empty | SIGKILL without resume | 58 / 32768 | 45 / 32768 |
| A with wrong ID | −67050, empty | SIGKILL without resume | 47 / 32768 | 38 / 32768 |
| Cooperative | 0, AR | SIGTERM observed at 1 ms | 1724 / 1884160 | 1600 / 1867776 |
| Resistant | 0, AR | pending at 251 ms then SIGKILL | 1566 / 1884160 | 1510 / 1867776 |

The four receipt tests passed on Mac and on Ubuntu 24.04.5 x86-64
with Python 3.12.3, including optimized Python on Linux. Linux shell
syntax, single-engine guard, Rust 1.88.0 formatting, documentation
and staged whitespace checks passed. No Rust target changed for
Clippy. No workspace suite, XPC integration, live loads, other OS
versions, signer accounts or third-party process tests. The remaining
design needs an OS-enforced launch binding compatible with exclusive
cleanup and resource evidence in each real service.

## Public certificate admission

**2026-12-22 · Revision 0.76-status-veto.1 · M4 · F03, S04 · Public use blocked**

At `debf688` the new in-memory regression returned a public TLS session
for a valid name and path with a test-only anchor. [ADR 135](decisions/135-status-veto.md)
now requires additional evidence at Certificate. This preserves path
and name failures at the cost of running verification before refusal.
A broker-only check would leave a usable public TLS session. A refusal
before ClientHello would hide which server checks failed.

The [controls](verification/network.md#public-certificate-admission)
use two same-name leaves under one ephemeral CA. With that anchor,
explicit and controlled Mozilla modes succeeded. Each public flight
returned a certificate error and further input found the handshake
closed. The wrong name still failed separately. The RSA exclusion
changed the internal reason from missing status to distrust. With both
synthetic CRLs valid, the private admission check still refused missing
CT. No synthetic evidence entered the handshake.

Ubuntu 24.04.5 x86-64, Rust 1.88.0, one job and no incremental builds.
All 13 status, chain and RSA fixture hashes matched. The locked offline
normal TLS dependency tree excluded rustls and rcgen.
The [locked TLS suite](verification/network.md#certificate-exclusions)
passed all 69 tests in debug and release with none ignored. All five
binaries in each mode passed again under `strace -f -qq -e trace=%network`
with zero network calls. TLS formatting, all-target Clippy with warnings
denied, `sh tests/single-engine.sh`, `python3 tests/documentation.py`
(168 documents) and `git diff --cached --check` passed.

The [transport](../crates/transport/src/lib.rs) requires a session to
serialize a GET. These tests stop at TLS. No broker, HTTP redirect,
public traffic, platform service, Mac or full workspace run. Require
authenticated offline issuer coverage, an approved CT verifier and
end-to-end refusal and cancellation checks before a trial. All gates
remain closed to public use.

## Broker terminal usage

**2026-12-22 · Revision 0.76-broker-reap.1 · M4 · A03, N01–N02, S02–S03**

[ADR 134](decisions/134-broker-reap.md) adds a matching wait4 reading
to the Rust broker's existing bounded cleanup. The owning tab or client
can inspect one document's status, CPU and peak resident bytes until the
next launch. A cumulative peak could belong to a sibling. Keeping only
one result avoids a history of process activity. Invalid usage fails
cleanup after the wait is consumed. Lost ownership still blocks reuse.

The initial tests failed on missing terminal accessors. A separate zero
CPU control then exposed acceptance of an empty reading. Require positive
totals, at the cost of rejecting a run below clock resolution. In the
test build the synthetic child ignores and raises SIGTERM before writing
a partial reply. Keep SIGKILL immediate and exclusive to the Rust owner.
Both [lease cases](verification/network.md#broker-terminal-usage) returned
the expected error within 250 ms, with SIGKILL status, stale followups
and exact recovery. Each cell below gives one Stop or expiry observation
in milliseconds from the blocked prefix, CPU microseconds and peak bytes.
These are fixture checks without a performance comparison.

| Runner | Stop | Expiry |
| --- | --- | --- |
| Linux debug | 1.127082 / 5555 / 6160384 | 1.177527 / 5798 / 6160384 |
| Linux release | 1.103009 / 2132 / 4063232 | 1.236275 / 4375 / 4063232 |
| Mac debug | 1.516917 / 2781 / 5046272 | 1.515042 / 2637 / 5062656 |
| Mac release | 1.557625 / 2670 / 3457024 | 1.537583 / 2638 / 3457024 |

Tested `debf688` plus this change on Ubuntu 24.04.5 x86-64 (glibc 2.39)
and arm64 macOS 27.2.1 with Rust 1.88.0, one job and incremental off.
The Mac used a private scoped archive, including the protocol example
required for Cargo manifest parsing. All 13 changed Rust files matched
their SHA-256 manifest. The six Mac test binaries passed strict ad hoc
signature checks. Both example binaries imported wait4 in each profile.
The [scoped broker commands](verification/network.md#broker-terminal-usage)
passed 47 tests and both examples per profile on each OS. Linux filtered
23 unrelated tests and macOS filtered 25. Broker formatting and
`cargo clippy --offline --locked -p broker --lib --tests --example controlled-broker --example public-broker -- -D warnings`
passed on both.

Linux strace 6.8 with separate files per process avoided split syscall
lines. In each profile 20 controlled children had 20 matching terminal
waits with usage. All signals from the parent followed zero waits.
Two release children exited zero despite a successful signal call.
Both resistant children per profile had confirmed SIGKILL. Their printed
CPU and byte peaks exactly matched the traced user plus system times
and KiB conversions. No network or getrusage calls appeared.

The single-engine guard, documentation and staged whitespace checks
passed. No workspace suite, signed service, XPC, sandbox or browser runs.
Keep launch binding with exclusive forced termination, live enforcement
and signed integration as remaining work. Public access stays disabled.

## Boxless normal flow

**2026-12-22 · Revision 0.76-display-contents.1 · M6 · X1, R04–R09, S03, V01–V02**

[ADR 137](decisions/137-display-contents.md) adds a computed
`Display::Contents` for styled fixtures. Preserve DOM hierarchy and
inherited text, but skip wrapper geometry, paint, fragment coordinates
and hits. An inline alias would still generate decorations. Reparenting
children would change selector matches. Retaining the wrapper costs a
normal visit and possible wrap restoration. Resolve exceptional display
before image discovery. No typography arithmetic or paint storage change.

**Regression evidence.** At `debf688` the two reclassified display calls
retained both controls. The declaration count and seven initial authored
checks failed. The old guest reported three image names instead of one
with both sources enabled and failed the nested v2 comparison. Initially
scheduling wrap restoration after the box branches lost it on unsized
image fallback. The next image stayed at y = 0. Schedule restoration
before handling the image. The added inline and contents regression
now places it at y = 20.

**Linux x86-64, Rust 1.88.0, one job, incremental builds off.**
`cargo test --offline --locked -p engine --lib --test wpt -- --nocapture --test-threads=1`
passed in debug and with `--release`, 226 unit and seven WPT tests each.
The [display sample](../tests/wpt/README.md#display-selection) matched
73 of 275 with 198 known failures and four scripted skips. Only valid
line 43 and computed line 46 improved. The ten flow alias matches are
unchanged. Across [all five selections](../tests/wpt/README.md#combined-observations),
319 of 592 matched, 268 remained known failures and five were skipped.
No unexpected results, crashes or timeouts.

[Authored comparisons](verification/rendering.md#offline-display-vectors)
matched complete scenes and pinned RGBA at 320 and 1024 px, including
the linked 50% child, exact hit edges and no area for hidden children.
All twelve [release comparison streams](../benchmarks/compact-edges.md#reproduction)
matched `debf688` at both widths using only the driver's compare calls.
No timing, allocation or live memory claim.

**Guest.** `sh tests/module.sh` on Node 24.22.1 matched the v2 control with
253 and 254 wrappers and at 4,095 and 4,096 joined scalars. The next
wrapper and scalar gave only 32-byte document and layout errors
respectively. A temporary v2 comparison of mixed linked text, a block,
an image fallback and a hidden child with a direct control matched
30,874, 307,354 and 983,194 bytes at widths 32, 320 and 1024. Inline
decoration differed at each width. After `sh tests/build-renderer.sh`,
the module SHA-256 was
`f170c9893137c54120e7e41998600a115fca2d8e3d3588843ee96d07a4fb1149`.
With `BROWSER_RENDER_MODULE=$PWD/target/renderer.wasm`, the following checks ran.

- `cargo test --offline --locked --release -p isolator --features embedded --test page_style --test modern_rgb --test page --test image_admission -- --test-threads=1`
  passed 12 checks including discovery and hit edges at all four masks.
- `cargo test --offline --locked --release -p isolator --lib --features paint-checkpoint -- --nocapture --test-threads=1`
  passed five. With unchanged fuel the two painted prefixes moved from
  9,600 and 42,240 to 234 and 25,600 pixels. The first pause is close
  to the start of painting. Recheck [both stops](decisions/071-paint-checkpoint.md)
  on the combined guest and target before integration.

Scoped formatting, strict offline locked Clippy for all engine targets
and the release embedded isolator page_style test, 24 WPT and 16 fixture
checksums, `sh tests/single-engine.sh`, `python3 tests/documentation.py`
and staged whitespace checks passed. No workspace suite, Mac, signed
launcher, live loading or UI work. No gate change.

## Retained paint work

**2026-12-22 · Revision 0.76-paint-work.1 · M6 · R08–R09, S03, V01–V04**

[ADR 138](decisions/138-paint-work.md) defers full box intersection to
fills and images with overlapping rows. A Linux perf event was unavailable
under the VM policy. A separate gprof build placed 475 of 534 samples in
item drawing on the 100,000-node page. Keep the ordered scan to preserve
cancellation, projection errors and text overhang. A spatial index would
add invalidation and storage. Visible boxes pay extra row comparisons.

Two [paired runs](../benchmarks/paint-work.md) compared clean archives
against `debf688` on shared Ubuntu 24.04.5 x86-64 with Rust 1.88.0,
one build job and incremental compilation off. Each run matched 76,245,883
bytes across six cases, including both scenes and all three frames.
All 99,994 items still receive a visit on the largest page. The full
item-box intersections derived from each scrolled and narrow list fell
from 99,994 to 25. Verified all raw pair indices, medians, paired changes
and MADs independently. Driver controls rejected a missing or different
workload header, mismatched output and a failed process. Contention
and mixed timing results preclude a speed claim. No new baseline or
performance threshold.

All 17 paint tests passed before and after in debug and after in release
with `cargo test --offline --locked -p engine --lib paint:: -- --test-threads=1`
and the corresponding `--release` command. New cases cover distant
invalid edges, missing runs, cancellation order and overlapping ink
across bands. Fixture checksums, engine and probe formatting and strict
Clippy for the engine library, tests and standalone probe passed.
The single-engine guard, 169 documents and staged whitespace passed.

After `sh tests/build-renderer.sh`, the Node 24.22.1 import-free
smoke test passed. Release isolator passed five library checks with
`paint-checkpoint` and five embedded tests across `page`, `page_style`
and `modern_rgb`. The 64 KiB first, middle and last windows matched
native replies. All four protocol `page_window` checks passed.
[Partial paint](decisions/071-paint-checkpoint.md) advanced from
245 to 26,560 pixels with unchanged fuel. No recalibration needed
here, but the first pause is close to the start of the fill. Repeat
on the combined build and Apple Silicon. The C progress pipe check
requires Darwin's `clock_gettime_nsec_np`. It failed to compile directly
on Linux and passed with a temporary `clock_gettime` adapter only.
No Mac, signed launcher, workspace suite, live loads or gate changes.

## Apple compiler inputs

**2026-12-22 · Revision 0.76-apple-inputs.1 · M4 · A03, F03, S04**

[ADR 139](decisions/139-apple-inputs.md) records the release broker and
embedded isolator libraries and their guest at `debf688` on macOS
27.2.1 arm64 with Rust 1.88.0 and Apple Clang 21.0.0. Use the
[standalone replay](verification/network.md#apple-release-replay)
to distinguish target selections from the Linux prediction. Both
checkout and Cargo cache paths changed between the capture and the
successful clean replay. Five trees, 20 archives, 1,642 unpacked files
and both entitlement inputs matched. So did all 36 rustc units, 651
registry paths, four generated files, the guest and 24 ring objects
from 47 package inputs. The [record](../tests/audit-scope/apple.txt)
has SHA-256 `c0f7b753422a8cb44424f8b38472c35bd973c03ada900f051c38eb1aa8da1872`.

The original guest retained checkout paths in panic locations. Remap
them and Clang debug paths before hashing instead of retaining local
paths or stripping sections. These identities apply only to the replay.
Early checks rejected the guest's fixed output name and missed cc
reports on stdout. Validate its distinct linker arguments and read both
Cargo streams privately. A one-byte edit to the private unpacked ring
source failed verification and restoring the original bytes passed.

All 24 audit tests passed under normal and optimized Python on macOS
and Linux, including changes to release options, SDK dependencies,
object bytes, Wasmi IR and guest bytes. Linux also passed the offline
inventory, formatting, single-engine guard, documentation and staged
diff checks. No Rust source changes, Clippy or workspace tests. No
signed build or browser launch. Independent review, supported tools,
final linkage and execution evidence remain open. No gate changes.

## Shared launch controls

**2026-12-22 · M4 · A03, S01–S04**

Both opt-in owners now compile the same
[launch requirement](../crates/platform-macos/Renderer/Launcher/BoundHelper.swift).
The composition builds the ordinary broker listener with its Rust document
owner. Only the [standalone broker study](decisions/131-bound-broker.md)
uses the Foundation owner and the bounded termination control. A
successful cooperative stop cannot replace the missing forced termination
guarantee. Keep public loads blocked. Run the separate launch studies
and both access variants in addition to the ordinary Mac suite.

## Pre-line guest calibration

**2026-12-22 · Revision 0.75 · M4 and M6 · R06, R08–R09, S03, X1**

After the [initial failure](#preserved-line-breaks), allow 3,000 more
fuel than the diagnostic's candidate for the first pause. This leaves a
clear painted prefix and a substantial white suffix after the second,
without changing the 5,000 increment or any ordinary limit.
[Both partial stops](decisions/071-paint-checkpoint.md) showed 9,600
then 42,240 filled pixels on Linux x86-64 and macOS 27.2.1 arm64.
Both release builds passed all five checkpoint tests, four RGB policy masks
and seven WPT tests. The [592 observations](../tests/wpt/README.md#combined-observations)
had 317 matches, 270 known failures, five skips and no unexpected results.
The opt-in bound Raster service passed the Apple Silicon launcher suite
including Stop and recovery. No public use or default owner change.

## Development-signed access checks

**2026-12-22 · Revision 0.75-signed-access.1 · M4 · A03, S01–S03**

The ordinary composition, ad hoc access test and
[development-signed variant](decisions/132-signed-access.md) passed in
that order on arm64 macOS 27.2.1 with Rust 1.88.0. The latter linked the
Foundation Raster owner. The [launcher check](../tests/composition/access/controls.py)
required the launch constraint and usage imports and rejected the direct
spawn and wait paths. The broker kept the original process owner.

Each instrumented bundle recorded six denials per role with successful
Swift and Rust positive controls before and after. Both rejected a
mismatched scan and a broker sequence gap before restoring normal page
delivery. The two frames matched 2,097,152 bytes. Stop, Back and policy
checks passed. Each service refused the mismatched caller separately
in the development-signed variant. The ordinary build passed without
the access instrumentation. The five portable access tests, three pin
tests and both Rust wrapper tests in debug and optimized mode passed on
Linux. No claim about uninstrumented binaries, storage isolation or
forced termination. Leave all public gates closed.

## DHL issuer archive

**2026-12-22 · Revision 0.75-issuer-seven.1 · M4 · F03, S04 · Partial**

[ADR 127](decisions/127-issuer-seven.md) matches line 1 of the original
15 gaps against a superseded DHL certificate. The 2014–2016 archived
CCADB exports had no match in 1,942 rows. The 1998 and 2012 files
confirmed both issuers. Neither those exports nor Mozilla's revocation
reports resolved lines 5, 6, 7, 10, 11 or 13. Keep all denials.

Use [a separate replay](verification/network.md#dhl-issuer-archive) so
loss of the earlier archive bodies cannot block verification of this
path. The two runs now require separate invocations. Before the change
the reviewer interpreted `--dhl` as a directory. On Ubuntu 24.04.5
x86-64 at `1f9d279`, Python 3.12.3 and OpenSSL 3.0.13 matched three pins,
one historical success, missing issuer, target expiry and two separate
SHA-1 refusals. The five checks made zero network calls under
`strace -f -e trace=execve,network`. Temporary controls rejected all
15 missing or modified inputs. Default mode still required its original
files. The full ADR 126 replay and complete name screen were not rerun.
Cryptography 41.0.7 found no subject or exported key match for the
three inputs among the 112 pinned root PEMs.

Rust 1.88.0, one build job, incremental builds off.
`cargo test --offline --locked -p tls --lib certificate::status`
passed 14 tests with 25 filtered in each of debug and release. TLS
formatting, strict all-target TLS Clippy, the three status fixture
checksums, the single-engine guard, 162 documents and staged whitespace
checks passed. No workspace suite, Mac, live peer or browser runs.
Trust, clock, licenses, dependencies and public gates are unchanged.
Exact bytes for six records, fresh status, CT, audit coverage and
signed integration remain open.

## Bound Raster service

**2026-12-22 · Revision 0.75-bound-raster.1 · M4 · A03, B13, N01–N02, S01–S04**

[ADR 128](decisions/128-bound-raster.md) adds a separate macOS 14.4+
v4 service using the [original launch requirement](decisions/104-launch-binding.md)
on the ordinary Raster executable. Share the C packet checks and bind
one child owner at build time. The bound service omits the pathname
owner entirely. Keep the default on wait4. Foundation owns its wait,
offers SIGTERM and exposes no per-child final usage. Serial child CPU
deltas and a conservative cumulative peak retain budget checks at the
cost of per-child attribution. Missing evidence retires admission.

On arm64 macOS 27.2.1, Swift 6.4.2 and Rust 1.88.0, used a private
archive of `1f9d279` plus this change, offline with one build job.
Matched SHA-256 manifests across the launcher and both test directories
and the staging script. The new control first failed on missing
`PageIO.h`. The split initially exposed an unused static writer under
`-Werror`. Kept the shared header function inline. Both
`sh tests/launch-pages/run.sh --bound-raster` and
`sh tests/launch-pages/run.sh` passed offscreen with ad hoc signatures.
Both XPC builds passed [admission and delivery](verification/renderer.md#offline-page-launcher),
including two active Stops, the same launcher afterwards, the 2,048²
frame, errors 4097 and 4102 and refusal of the wrong tool pin.

The [bound controls](verification/renderer.md#bound-raster-service)
passed in Swift debug and optimized builds. Both same-ID tools passed
under their own pins. Swapping the private copy after preflight returned
receipt 6 with no reply. This records refusal of publication only.
An ignored SIGTERM also yielded 6, then the delayed notification and
ECHILD. The standalone checks covered a deliberately inheritable writer,
arguments, working directory, empty environment, EOF, expiry, nonzero
exit, malformed reply and CPU and RSS counters at and above the ceilings.
The ordinary study and packaged `Child.c` objects compiled with strict
warnings. Compiled the diagnostic prototype without running it. No
personal diagnostic reports, development identities or live loads.

On Linux x86-64, Rust 1.88.0,
`cargo test --offline --locked -p protocol --features page-abi --test page_wire --test page_policy --test page_window`
passed all 14 tests in debug and again with `--release`. Strict Clippy
passed with the same targets plus `--lib -- -D warnings`. Formatting,
`sh tests/single-engine.sh`, `python3 tests/documentation.py` and the
staged whitespace check passed. No full suite or signed composition run.
Per-child limits, forced termination, real descriptor and sandbox denial
evidence across supported systems and [public gates](gates.md#m4--static-browsing)
remain open.

## Composed access checks

**2026-12-22 · Revision 0.75-composition-access.1 · M4 · A03, S01–S02**

[ADR 129](decisions/129-composition-access.md) adds a separate, offscreen
ad hoc signed build of the two-service composition. Reusing results from
the independent studies would leave the composition's grants and launch
path untested. Compiled Swift guards and Rust test wrappers let the
original XPC interfaces and guest run without adding probes to the
default build. The cost is a separate recipe and v4 entry point to keep
aligned. No entitlement, identity requirement or gate changes.

**Mac.** Tested the [access harness](verification.md#composed-access-checks)
on arm64 macOS 27.2.1 with Rust 1.88.0, Swift 6.4.2 and one Cargo job.
The private archive matched the base tree at `1f9d279`. Called
`run.check` with the fresh private checkout's parent as the fixture
directory to keep all test files in that one temporary tree. This
exercises the harness without the CLI's second temporary directory.
Both unsandboxed controls succeeded before and after the signed session.
Browser, Broker, Controlled, Launcher and Raster each required permission
denials on both opens of each file, IPv4 loopback connect and bind.
No extra connection or file change was observed.

The mismatched scan returned a remote refusal, no child or bytes,
Cancel and renderer failure with no history movement. An early broker
operation 3 yielded an empty failure and no session effect. Operation 2
and normal delivery followed on the same driver. Both 1024 × 256 bands
matched 2,097,152 RGBA bytes in total. The omitted image, three typed
failures, held success after Stop, style masks and Back also passed.

**Corrections.** Swift warnings-as-errors required sendable test helpers.
The first link lacked the host executable directory. After fixing both,
the access build passed but a new import check rejected the ordinary
Browser. `nm` showed all three socket references in the Rust standard
library object of `libsession.a`. Check for the guard's own key in the
Swift binaries and signed metadata. Keep the no-socket-import check
on the ordinary launcher and both tools.

**Final checks.** The Mac and Linux `tests/composition` trees matched
at `8ca16e1b9b5442630bb12d9af811090edf91d973`. Both the ordinary
`sh tests/composition/run.sh` and instrumented ad hoc session passed
all five signature, hardened runtime, entitlement, pairing, import and
nested pin checks. The original composition also passed at the base.
On both platforms the two stand-alone Raster tests passed at optimization
levels 0 and 3. Strict Clippy passed for the Mac wrapper and Linux test
target. Linux passed four access controls (initially missing the control
module), three pin tests, shell syntax, rustfmt, `cargo fmt --check`,
`sh tests/single-engine.sh`, `python3 tests/documentation.py` (162 documents)
and the staged whitespace check. The temporary Mac tree was removed.

**Scope.** The five roles are instrumented in one bundle. Child lifetimes
follow the normal jobs. No simultaneous residency, unchanged-product
denial, developer signing, active Stop, complete IPC matrix, workspace
suite or live traffic claim. S1–S3 remain open. Repeat on the intended
launch path and review descriptor provenance and shared storage.

## Preserved line breaks

**2026-12-22 · Revision 0.75-text-breaks.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

[ADR 130](decisions/130-text-breaks.md) adds `pre-line` and the three
wrapping `preserve-breaks` spellings to styled fixtures. Reuse the
normal scan and forced line finish to avoid copying normalized text.
One flag keeps collapsible spaces out of pending inline edges until
text or an image arrives. A closing link with 2 px padding put the
following word at 12 px. A separate probe found that padded links
containing only whitespace could retain a space before a newline.
Keep their edges and drop the pending separator at the break.

At `1f9d279` the Linux debug checks reproduced 33 matches and 39
known failures. Reclassifying only valid line 19, computed line 20
and shorthand lines 35–37 produced exactly five unexpected failures
before implementation. The original long-word check could pass under
normal wrapping. Adding an empty line between the words exposed the
missing forced break. All eight initial pre-line checks then failed.

Linux x86-64, Rust 1.88.0, one build job and incremental builds off.
`cargo test --offline --locked -p engine --lib --test wpt --example viewport --example viewport-alloc -- --nocapture --test-threads=1`
passed in debug and with `--release`. Each passed 218 engine, seven WPT,
three viewport and six allocation tests, including both padded-link cases. The [white-space sample](../tests/wpt/README.md#white-space-selection)
matched 38 of 72 with 34 known failures, no skips and four prior modes.
[Combined](../tests/wpt/README.md#combined-observations) results were 317
matches, 270 known failures and five skips across 592 observations.
No unexpected corpus results, timeouts or crashes.

All twelve release [scene and frame comparisons](../benchmarks/compact-edges.md#reproduction)
matched `1f9d279` at 1024 and 320 px wide. The [authored checks](verification/rendering.md#offline-white-space-vectors)
matched the pinned font RGBA and link geometry of normal text with
explicit breaks at 32 and 320 px. Engine formatting, strict all-target engine Clippy, 24 WPT
and 16 fixture checksums, the source guard, 162 documents and staged
whitespace checks passed.

On Linux 6.8.0-147-generic with glibc 2.39, clean release captures from
`python3 -B benchmarks/viewport_alloc.py --capture` at `1f9d279` and
`33e5c82` matched byte for byte after the revision and timestamp line.
The [retained rows](../benchmarks/results/viewport-alloc-931f4ff-a.txt)
from the column header through completion are identical to both captures.
All 618 cycles across six cases matched for scroll, layout and paint
allocation calls and requested bytes. The replay summaries matched too,
including 50,035 calls and 62,544,845 requested bytes for 100,000-node
layout. One capture per revision checks parity on existing workloads.
No timing, live heap or pre-line workload cost claim.

`sh tests/module.sh` passed on Node 24.22.1. A temporary extension of
[the smoke check](../tests/module.mjs) sent the same four spellings
and explicit break control at both authored widths. Full v2 raster
replies including link hits matched the control. Normal, pre and nowrap
each differed on the original whitespace.

**Initial integration failure.** With the resulting module embedded,
`cargo test --locked --offline --release -p isolator --lib --features paint-checkpoint -- --nocapture --test-threads=1`
passed four of five. The fixed [partial paint](decisions/071-paint-checkpoint.md)
check failed with `Output` at 5,679,000 fuel. Its diagnostic found 201
then 22,720 pixels at 5,695,000 then 5,000. Before the last padded-link
fix that diagnostic found 109 then 15,040. Neither pair passes the
fixed test. See the later [combined calibration](#pre-line-guest-calibration)
for the successful run on both hosts.

No workspace suite, Mac, signed launcher, public loads or gate changes.
Other whitespace modes, CSSOM and general Unicode processing remain open.

## Bound broker study

**2026-12-22 · Revision 0.75-bound-broker.1 · M4 · A03, S01–S04 · Production blocked**

[ADR 131](decisions/131-bound-broker.md) keeps the packaged Rust owner.
Foundation has a supported launch constraint but no public SIGKILL
operation. Signalling a numeric PID after an independent reap can hit an
unrelated process. The [study](verification/network.md#bound-broker-study)
compiles the existing listener and lease with a separate one-slot owner.
Moving the Rust callback to the document file keeps the bridge out of
this build. The first build compiled the client and then failed at the missing
listener and study sources. The listener, ordinary entry body, document logic
and Rust callback matched the original source after extraction.

On base `1f9d279` with Rust 1.88.0, Swift 6.4.2 and arm64 macOS 27.2.1
(26B131), `sh tests/broker-binding/run.sh` passed both optimized ad hoc
builds. Both refused wrong roles and hashes at preflight. Five launches
excluded the marker writer and delivered exact wire 3 HTML. The second
build also checked cwd, empty environment, FIFO streams and write-only
null stderr. On both builds Stop followed the partial image prefix. The
ordinary child terminated by SIGTERM with EOF inside 250 ms. Release
succeeded and document 3 recovered on the same service. The resistant
child was still running at the deadline and later exited 1 with EOF
at the fixture fallback. Release failed and document 3 was refused.
Both services rejected the retired document. No response bytes escaped
the stopped operation.

The ordinary probe-free portion of `tests/packaged-broker/run.sh`
through the first client execution and both tests in
`sh tests/packaged-broker/bridge.sh "$PWD/target/release"` passed.
An early shared target reused 14.4 Rust objects at link time for 14.0.
The study now keeps its own temporary Cargo and Swift caches. A clean
rebuild of both targets passed without that warning. The service
(`ff7fd0f`) and study (`1020a13`) Git trees matched across machines.

On x86_64 Linux with Rust 1.88.0, both profiles passed
`cargo test --locked --offline -p broker --lib -- ipc:: pool::`
(41 passed, 23 filtered, none ignored), `cargo test --locked --offline
-p broker --example public-broker` and strict Clippy for the library and
that example. Broker formatting, standalone bridge rustfmt, shell syntax,
the single-engine guard, 162 documents and staged whitespace passed.

Keep production launch integrity, descriptor provenance and forced
termination open. No full workspace or Mac suite, post-preflight swap,
abrupt loss, concurrent pool test in the study, access probes, memory
accounting, signing account, public load or distribution check. Repeat
with a supported owner before activation.

## Cross-platform controls

**2026-12-22 · Revision 0.74.1 · M4, M6 · S03, V03–V04**

At `a3dbcb9`, the standard Linux suite and controlled session replay
passed with 674 Rust tests. All five additional embedded checkpoint
tests passed. Earlier attempts missed 100 ms or exceeded the 10 ms
median interrupt threshold on different cases. During separate heap
probes the VM reported 71–86% CPU steal. An idle window before the
worker did not guarantee an uninterrupted run. The final run used
the ordinary test scheduler and both original deadlines. Keep those
failures visible when interpreting shared-host results.

The same revision passed 720 Rust tests and native checks on the M3 Pro
with macOS 27.2.1. The launch substitution produced a matching code
signature termination and no marker. Both positive controls succeeded.
The separately signed client rejected the wrong certificate requirement
at each service without a commit. Production process ownership and
public trust checks remain open. No live load was made.

The [recorded target comparison](../benchmarks/apple.md) and the
[allocation controls](../benchmarks/test_viewport_alloc.py) now run in
`make check`. They verify the recorded data without collecting fresh
timings or requiring an Apple signing identity. They cannot certify the
performance of a new build.

## Combined guest controls

**2026-12-22 · Revision 0.74 · M4, M6 · R05–R09, S02–S03, X1**

The preceding `a3dbcb9` passed the full Mac suite with 720 Rust tests,
including partial paint cancellation. The launch binding and signed
composition targets independently passed both caller refusal controls
and the signature termination check. A Linux scheduling delay affected
different script tasks across several runs. No timing threshold changed.

At `0ac80f4` the expanded RGB and whitespace grammar shifted the
[partial fill](decisions/071-paint-checkpoint.md). The old pause failed
on Linux. The new failure diagnostic reported 40,640 and 73,280 filled
pixels at 5,682,000 fuel. Moving 3,000 earlier leaves more room for
the second observation. All five focused Linux checks passed at
5,679,000 then 5,000, with 21,120 and 53,760 pixels. Neither the guest
nor the signed launcher selects its own pause point.

Add the embedded four-mask check to the interpreted suite. The
[combined expectation](../tests/wpt/README.md#combined-observations)
now includes all 592 observations, with 312 matches, 275 known failures
and five skips. Verify the combined guest and all active gates before
merging. No change to privileges, live loading or distribution.

## Collapsed text without wrapping

**2026-12-22 · Revision 0.74-nowrap.1 · M6 · X1, R05–R06, R08–R09, S03, V01–V02**

[ADR 124](decisions/124-nowrap.md) adds `nowrap`, `collapse nowrap` and
`nowrap collapse` to styled fixtures. A three-mode value replaces
`Computed.pre` so line layout can distinguish collapse from wrapping
without accepting an unsupported fourth mode. Keep complete groups
pending until a legal break, at the cost of holding more inline spans.
Measure the assembled text once before fitting to avoid repeated prefix
scans. An extra traversal event on wrapping changes keeps the correct
ancestor for images without adding decoration to plain spans.

The original [WPT tests](../tests/wpt/README.md#white-space-selection)
at `ae8c64b` reproduced 28 matches and 44 known failures. Changing the
expected lines first exposed exactly five failures on valid line 16,
computed line 17 and shorthand lines 23–25. All seven initial declaration
and layout checks failed before implementation. A later regression test
found a stray leading space in `<span id=t>one<br></span> two`. Clear
the previous content at a forced break so a closing marker alone cannot
keep the space alive.

Linux x86-64, Rust 1.88.0, one build job and incremental builds off.
`cargo test --offline --locked -p engine --lib --test wpt --example viewport --example viewport-alloc -- --nocapture`
passed in debug and with `--release`. Each ran 203 engine tests, seven
WPT tests, three viewport checks and six allocation checks. Comparing
both reports against the original left all other selections unchanged.
[White-space](verification/rendering.md#offline-white-space-vectors)
matched 33 of 72 with 39 known failures and no skips, checking three
prior modes. Combined results were 296 matches, 239 known failures and
five skips across 540 observations. No unexpected passes, failures,
crashes or timeouts.

The [release comparison](../benchmarks/compact-edges.md#reproduction)
matched all twelve cases against `ae8c64b` byte for byte, including both
scenes and 1024 and 320 px wide frames at 1800 rows. The alias tests
matched both scenes and frames at 70 and 320 px. With fixed advances,
1,300 collapsed words formed one run within the input byte count for
measurement. The pinned painter replayed 4,095 and 4,096 scalar words,
refused 4,097 and returned no cancelled frame. No timing or memory claim.

Engine formatting, strict all-target engine Clippy, all 23 WPT and
16 fixture checksums, the single-engine guard, 158 documents and the
staged whitespace check passed. `sh tests/module.sh` passed on Node
24.22.1 with no imports, single-use layout, raster and both discovery modes.
A temporary extension to [the smoke test](../tests/module.mjs) used
a 40 px body with 20 px line height and a link containing `AB   CD`
followed by a newline and `EF GH`. Full v2 replies including link regions
matched both aliases and the collapsed string under pre. Normal and pre
with the original input both differed.

No workspace suite, Mac, signed worker, live loads or gate changes.
Other whitespace modes, CSSOM and general Unicode line breaking remain open.

## Recovered issuer certificates

**2026-12-22 · Revision 0.74-issuer-review.1 · M4 · F03, S04 · Partial**

[ADR 126](decisions/126-issuer-review.md) records eight exact DER matches
from crt.sh, including the only unexpired gap. CCADB's separate revoked
report had no PEM for any of the 15, but its serials and the disclosed
parent names located all 15 IDs in Mozilla's supplement. Seven archive
downloads failed (three 404, three 502, one 429). Keep those seven open.
Only hashes and results remain here, so replay requires external files.
No trust, clock, snapshot, dependency or gate changes.

On Ubuntu 24.04.5 x86_64 at `ae8c64b`, Python 3.12.3 and OpenSSL 3.0.13
matched all 13 [replay inputs](verification/network.md#recovered-issuer-certificates).
Ten CA checks passed and nine failed as expected. Both possible
intermediates verified the Bayerische signature at 1798000000. The
replacement failed at 1546300800. These checks omit revocation.
Temporary controls rejected a sibling, swapped same-key parent, empty
input, appended byte and missing root. A separate replay under
`strace -f -e trace=network` recorded zero network calls.

The installed cryptography 41.0.7 parser refused a legacy explicit default
version. Repeated the complete name screen using pyOpenSSL 23.2.0
with OpenSSL 3.0.13 instead of omitting that certificate. No exact-name
route from the 11 dated-key certificates to a retained root in 10,480 DERs.
Both CCADB denial sets matched the unchanged table byte for byte.

Rust 1.88.0 `cargo test --locked --offline -p tls --lib certificate::status`
passed 14/14 with 25 filtered in each of debug and release. All three
status fixture hashes, TLS formatting, strict all-target TLS Clippy, the
single-engine guard, 158 documents and staged whitespace checks passed.
No workspace suite, Mac, live TLS peer
or browser run. Require the remaining DER and current status, CT and
integration evidence before any trial.

## Modern RGB literals

**2026-12-22 · Revision 0.74-modern-rgb.1 · M6 · X1, R05–R06, R08, V01–V02**

[ADR 125](decisions/125-modern-rgb.md) adds space-separated RGB and
RGBA literals with mixed units and slash alpha. One parser distinguishes
comma lists by their tokens so legacy separators and units stay strict.
A 1,024-byte cap bounds the second token buffer at the cost of rejecting
longer comma lists too. Keep RGBA8 precision and reject expressions and
missing channels. No changes to UI, dependencies, scripting or public gates.

The [selection](../tests/wpt/README.md#color-selection) retains all 90
earlier cases and adds 36 computed rows and 16 literal validity rows.
At WPT `b8217f317aaa5186cfff734334c4620f574481ce`, the validity file
and existing BSD license matched the upstream Git blob IDs. On the
`ae8c64b` parser the initial debug comparison matched 92 of 142 rows.
All 14 modern literals and 36 expressions failed. A second color exposed
false matches on computed lines 96 and 113 from inherited red. The new
local tests also reproduced failed mixed declarations, inheritance,
a rejected 1,023-byte modern input and a missing painted border.

Independently checked the line ranges against the raw arrays. Of 212
array rows and three standalone calls across five color files, 70 rows
and three calls are excluded. On Linux x86-64 with Rust 1.88.0 and one
build job, [debug and release](verification/rendering.md#offline-css-color-vectors)
each passed 56 CSS unit tests, seven WPT integration tests and one exact
scene and pixel comparison. The 66 accepted positives and 40 invalid
rejections matched. All 36 expression rows remained known failures with
zero declarations and both controls intact. The following width survived
every case. No unexpected results, skips, crashes or timeouts for color.
Across the [combined sample](../tests/wpt/README.md#combined-observations)
there were 307 matches, 280 known failures and five skips in 592 observations.

All 24 WPT checksums, scoped formatting, strict all-target engine Clippy,
the source guard and the release Wasm build passed. The embedded Wasmi
release tests for modern RGB and page style passed. At (10, 10), the
four style masks yielded blue over white twice, red over white and white
as expected. Strict release Clippy for the new guest test, documentation
validation and staged diff checks passed. No workspace suite, Mac, signed
app, live browsing, JS or CSSOM checks. A future expression review must
keep the rejection controls until each expected result is observable.

## Target verification controls

**2026-12-22 · Revision 0.73 · M4 · A03, B13, S01–S03**

On Apple Silicon macOS 27.2.1 at `ae8c64b`, the signed composition
passed both full windows and independently refused the mismatched
broker and launcher callers before commit. Two separate tests failed.

- The [launch check](decisions/104-launch-binding.md#observed-launch-refusal-on-apple-silicon)
  saw the child created, then terminated by macOS for an invalid signature.
  With the matching system diagnostic required, the negative case
  wrote no marker and both positive helpers returned the expected byte.
  This is an offscreen prototype. Neither production child owner changed.
- The [paint test](decisions/071-paint-checkpoint.md) failed on both
  hosts at the original pause. A Linux sweep with the fixed input
  observed 196 filled pixels at 5,690,000 fuel, 22,400 at 5,695,000 and
  no valid partial surface at 5,705,000. The selected first pause and
  unchanged increment gave exactly 15,680 then 48,320 pixels on both
  hosts. All five focused isolator tests passed on both systems.
  The ordinary fuel, time and memory ceilings stay unchanged.

Full verification must still pass on the combined revision. No change
to public loading, entitlements, desktop controls or distribution.

## Apple Silicon workloads

**2026-12-22 · Revision 0.74-apple.1 · M6 · V03–V04**

Ran the [target measurements](../benchmarks/apple.md) with Rust 1.88.0
on the M3 Pro, macOS 27.2.1, low-power mode off. The staged Git trees
matched the three commits before measuring. All 36 release example
checks passed across the three builds. Ten raw reports transferred with
matching SHA-256 digests. Linux independently replayed the six timing
reports, four allocation reports and malformed counter controls.

The six-case native runs cover 276 fresh document iterations at
`258b29d`. The retained runs cover 2,472 timing cycles and a separate
2,472 allocation cycles across `d9835dd` and `ae8c64b`. Timings ran after
verification stopped. Each of the 1,236 allocation pairs used fewer
requests and fewer requested bytes in layout. The largest case went
from 150,027 to 50,035 calls. Counts do not imply a speed or peak
memory improvement. The 100,000-node process peak exceeded 760 MiB
in each retained timing run. This is an oversized native fixture.
Signed-worker pressure and desktop event latency remain separate.

## White-space aliases

**2026-12-22 · Revision 0.73-space-flow.1 · M6 · X1, R05–R06, V01–V02**

The new expectations at `2c6cbc5` first reproduced all six failures on
shorthand lines 15–18 and 20–21. [ADR 123](decisions/123-space-flow.md)
maps them to the supported modes. The [72 calls](../tests/wpt/README.md#white-space-selection)
now have 28 matches, 44 known failures and no skips. The whole selection
has 291 matches, 244 known failures and five skips across 540 observations.
All earlier counts outside white-space stayed fixed.

Linux debug and release each passed 192 engine tests, seven WPT tests
and three viewport checks. The style tests cover rejection, priority,
inheritance and escapes. At 70 and 320 px each alias matched its reference
scene and all pixels. Formatting, strict engine Clippy, all 23 WPT file
hashes and the release Wasm build passed. No new longhands, scripting
or gate changes. Signed and workspace checks remain separate.

## Offline white-space vectors

**2026-12-22 · Revision 0.73-wpt-spacing.1 · M6 · X1, V01–V02, R05–R06 · Partial**

[ADR 122](decisions/122-white-space-vectors.md) adds all 72 direct
[white-space calls](../tests/wpt/README.md#white-space-selection)
from four parsing files at WPT `b8217f317aaa5186cfff734334c4620f574481ce`.
Each file and the existing BSD 3-Clause license matched the upstream
Git blob ID. All 23 checksums passed. Including the shorthand file
exposes six aliases for the two states the engine already represents.
Checking twice costs an extra document but prevents credit for an
unchanged prior value. The helper's body adds no independent inputs.

The initial debug run on `d9835dd` with the new tests required all 54
positive declarations. The parser accepted four and rejected the other
50, starting with `nowrap` at valid line 16. The computed check saw the
same 50 gaps. Both prior states survived every rejection, including
all 18 invalid calls. The next width survived in both documents.

On x86-64 Linux, Rust 1.88.0 with one build job, the [offline checks](verification/rendering.md#offline-white-space-vectors)
matched 22 of 72 calls in debug and release, with 50 known failures
and zero skips. Verified each reported failure and the guide's line
ranges against the files. Disposable copies caught a missing call,
a changed reference, a declaration separator, a simulated new match
and a wrong state. The earlier 468 observations kept their results.
The [combined sample](../tests/wpt/README.md#combined-observations)
now has 285 matches, 250 known failures and five skips in 540 observations.
No unexpected results, crashes or timeouts in either final corpus run.
All seven WPT integration tests and 49 CSS unit tests passed in each
build. Engine formatting, strict all-target engine Clippy, the source
guard, documentation checks and staged whitespace checks passed.

The next candidate is a separate review of the six aliases before adding
new whitespace modes. The new checks stop before text layout. No runtime,
dependency or gate changes. No workspace suite, Mac, CSSOM, upstream
script or live browser checks.

## Block layout storage

**2026-12-22 · Revision 0.73-layout-storage.1 · M6 · R06, R08–R09, S03, V01–V04**

[ADR 120](decisions/120-layout-storage.md) reuses small word and line
buffers within one traversal. Suspending only pending and active edges
avoids a pair of vector allocations for each short block after the first.
Discard larger buffers at block boundaries to bound spare capacity.
Longer lines may allocate again. No cross-document pool, API change,
new dependency or change to formatting, gates or resource limits.

A temporary release check on 256 single-word sections expected fewer
than two calls per section, leaving room for output strings and scene
growth. On Linux x86_64 with Rust 1.88.0, `d9835dd` failed with 787
requests for 395,728 bytes. The change passed with 277 for 215,440.
The [nested block test](../crates/engine/src/styled/tests/fragments.rs)
passed before and after the change. All 28 styled tests passed in debug,
including the new seven, eight and nine slot checks.

The [comparison probe](../benchmarks/compact-edges.md#reproduction)
matched HTML, both full scenes and all RGBA bytes for twelve cases
at 1024 and 320 px, 1800 rows. A separate temporary probe matched
both scenes and all three 480-row frames for each of the six retained
workloads against the same baseline. Both used the release engine and
compared serialized scenes and raw buffers byte for byte.

The [four clean captures](../benchmarks/README.md#block-layout-storage)
at `d9835dd` and `931f4ff` reproduced the working tree comparison.
All 1,236 paired cycles reduced both layout measures. At 100,000 nodes
the count fell from 150,027 to 50,035 and requested bytes from
97,742,797 to 62,544,845. Scroll and repaint requests were identical.
All reports replayed and both Python allocation controls passed.
These counts give no timing or peak memory result.

With one job and locked offline inputs, debug and release each passed
191 engine library tests, six allocation example tests and six WPT
tests. Both revisions matched the [468 observations](../tests/wpt/README.md#combined-observations)
in both profiles, including 263 matches, 200 known display failures,
five skips and no unexpected results, crashes or timeouts. Engine
formatting, strict all-target Clippy, fixture and WPT hashes, source
guard, 154 documents and staged whitespace checks passed. The release
Wasm smoke test under Node 24.22.1 passed with no imports, single-use
layout, raster and both discovery modes. Target hardware, signed workers
and full workspace verification remain separate.

## Historical CT reference

**2026-12-22 · Revision 0.73-ct-reference.1 · M4 · F03, S04 · Linux test only**

[ADR 121](decisions/121-ct-reference.md) uses OpenSSL's CT API in a
separate executable. This requires local development headers but keeps
certificate processing and signature verification in an established
library. webpki exposes only metadata. The current Chrome all-logs
snapshot lacked all three keys. Reproduced the three SPKIs from a pinned
Firefox release and matched their hashes to the CA-signed Amazon leaf.

The [reference run](verification/network.md#historical-ct-reference)
on Ubuntu 24.04.5 x86_64 at base `d9835dd` used GCC 13.3, installed
OpenSSL 3.5.9 headers and Ubuntu libcrypto 3.0.13-0ubuntu3.16
(SHA-256 `6866ed711dab8927e1bf82bf1cd30e828bdfc34f3cc1e83b1c9eb01ce6c37d9a`).
An empty log store initially failed the positive check. With the three
pinned keys the exact historical server path and 3/3 signatures passed.
Six path mismatches and all 12 SCT controls failed as expected.
Each timestamp also passed at equality. The unrelated leaf lacked SCTs.
An edited configuration in a temporary copy failed the checksum check.

The executable made zero network calls. A separate `-DNDEBUG` trace
of `openat` and network calls showed no ambient trust files. Its direct
dependencies were libc and libcrypto. Address and undefined behavior
sanitizers reported no errors in the test harness. Rust 1.88.0 locked
offline debug passed 6/6 path tests (33 filtered) and 8/8 CT model
tests. TLS formatting, strict all-target Clippy, the source guard,
154 documents and staged whitespace checks passed.

No Mac, workspace suite, signed build, live peer or product changes.
No approved audited embedded verifier identified in the locked TLS
libraries. Require authenticated current policy and status, rollback
protection and per-hop integration before any trial. M4 stays blocked.

## Classify terminal failures

**2026-12-22 · Revision 0.72 · M5 · J02, S03**

The Linux suite at `a2565ed` stopped when the rooted-object probe
returned deadline status 10 instead of heap status 12. Five isolated
runs passed. An instrumented copy reproduced status 10 after a 234 µs
callback and a 125,309 µs native heap scan. This is a single diagnostic
observation under contention, not a performance baseline.

The [boundary regression](verification/script.md#script-limits-in-bytes-and-time)
caught the old ordering by rejecting an attempted scan after expiry.
[ADR 098](decisions/098-script-session.md#timing-a-terminal-error)
separates the return check from classification of an already failed task.
With the change, ten consecutive isolated Linux runs of the debug probe
produced status 12 with no output. The null exception, oversized buffer,
both infinite loops and supplied clock cases returned the expected statuses.
Formatting passed. Full workspace and signed Mac verification remain
separate. No increase in either deadline, memory limit or job budget.

## Flow and container integration

**2026-12-22 · Revision 0.71 · M6 · R05–R06, V01–V04, X1**

A [combined case](../crates/engine/src/css/line_tests.rs) starts each
container with the opposite display value. Three block aliases let the
child use its ancestor's 100 px width and resolve to 5 px. Both inline
aliases leave the prior 17 px height because the container has no
supported independent width. This checks the interaction between
[container calculations](decisions/115-line-sign.md) and [flow aliases](decisions/118-display-flow.md)
without claiming viewport fallback.

The debug regression and six Linux WPT tests passed. The
[combined selection](../tests/wpt/README.md#combined-observations)
matched 263 of 468 observations, with 200 known display failures, five
skips and no unexpected results. The separate 193-observation sample
retains 192 matches, no remaining failures and one keyword skip.
The source suite now exercises viewport replay and the example tests
without timing thresholds. Apple Silicon and full suite checks remain
separate. No change to permissions or public loading.

## Synthetic issuer status

**2026-12-22 · Revision 0.71-issuer-status.1 · M4 · F03, S03–S04 · Test only**

With strict webpki options alone, the first freshness test accepted a
list one second before issue. Reversing two conflicting lists also
changed success to revocation. [ADR 112](decisions/112-issuer-status.md)
pins the generator's exact bytes and issue times for two full lists.
A 24-hour cutoff can reject a still-valid list. That cost keeps stale
evidence independent of signed expiry. Refuse duplicate issuers and
remember failed clock readings to prevent revival after expiry.
No custom parser, refresh, handshake change or new trust authority.

[Focused checks](verification/network.md#synthetic-issuer-status) on
x86_64 Linux, Rust 1.88.0, based on `36e6072`, passed 31/31 certificate
tests in debug with eight unrelated cases filtered out. This includes
a replacement intermediate with the same name and a different key.
All nine CRL tests passed again under strace with zero network calls.
TLS formatting, strict all-target TLS Clippy, three fixture hashes,
source guard, documentation and staged whitespace checks passed.

No release, workspace, Apple Silicon or live checks. The generator
supplies issue times and a new review can reset rollback history.
Before a trial, require authenticated issuer data, durable rollback
protection and per-hop enforcement. CT remains a separate requirement.
Public loading stays blocked.

## Embedded CT policy model

**2026-12-22 · Revision 0.71-ct.1 · M4 · F03, S04 · Public use blocked**

[ADR 113](decisions/113-ct-model.md) keeps Apple's embedded SCT
counting rules in a [test binary](verification/network.md#embedded-ct-counts).
Count distinct eligible logs and operators together. A greedy cap can
discard the only current log if a retired log from the same operator
appears first. Fixed list slots avoid conflicting attribution but cannot
model changes of operator. The separate 70-day cutoff refuses stale
inputs without changing the root window.

Six of eight tests failed against a stub that always reported too few
logs. On x86_64 Linux with Rust 1.88.0, locked offline debug and
optimized runs each passed 8/8 with none ignored. The optimized binary
repeated 8/8 under `strace -f -qq -e trace=%network` with zero network
calls. All four chain fixture hashes matched. The three Amazon
observations and the empty TÜBİTAK set contributed no evidence.
TLS formatting, strict all-target Clippy, the single-engine source guard,
146 documents and staged whitespace checks passed.

Keep the trial blocked pending [authenticated verification](decisions/113-ct-model.md#authenticated-integration)
and independent status and integration checks. No Mac, signed build,
workspace suite, product traffic, trust change or privilege change.

## Viewport allocation requests

**2026-12-22 · Revision 0.71-viewport-alloc.1 · M6 · V03–V04**

The [separate probe](../benchmarks/README.md#viewport-allocation-requests)
counts Rust requests for the six retained workloads on the engine from
`08164df`. [ADR 119](decisions/119-viewport-alloc.md) keeps the allocator
out of the existing timer at the cost of maintaining a second short loop.
The runner checks workload metadata against the timing study. No runtime,
fixture, dependency, UI or gate changes.

Without counting, the known-size and interval controls failed. With
counting, all six example tests passed in debug and release on Linux
x86_64 with Rust 1.88.0 and one job. Two Python replay tests, formatting
and strict all-target engine Clippy passed. The single-engine source
guard, fixture hashes, documentation and diff checks passed. The original
timing example also passed its three release tests and both Python controls.

Both [clean captures](../benchmarks/README.md#allocation-results-at-55a7df0)
at `55a7df0` matched the six ADR 117 workload headers. All 1,236 cycles
including warm-ups reproduced the narrow scene and three RGBA frames.
Both reports replayed successfully. An independent row comparison found
identical counts and bytes between runs. Steady scroll and repaint each requested
one frame. At 100,000 nodes, layout requested 97,742,797 bytes across
150,027 calls on every cycle. The total includes full reallocation sizes.
No timing, live heap or signed worker inference. Paired target measurements
remain open.

## Linux viewport observations

**2026-12-22 · Revision 0.71-viewport.2 · M6 · V03–V04**

Both [retained runs](../benchmarks/README.md#linux-at-1d2d61b) at
`1d2d61b` preserved all reference pixels and narrow scenes over 1,236
cycles including warm-ups. The replay checked 1,200 measured rows and
all resize partitions. Layout dominated the largest fixture in both
runs. Other work on this four-CPU host made the tails too noisy for a
regression threshold. No platform or network latency claim.

## Retained viewport costs

**2026-12-22 · Revision 0.71-viewport.1 · M6 · V03–V04**

The [viewport driver](../benchmarks/README.md#retained-viewport) uses
the six existing offline fixtures. [ADR 117](decisions/117-viewport-cost.md)
defines the operations, comparisons and sampling limits. All three driver
tests passed in debug and release on Linux. Strict example Clippy, formatting
and two Python replay tests passed. Full captures require a clean revision.
No change to the engine, permissions or acceptance criteria.

## Normal flow display aliases

**2026-12-22 · Revision 0.71-display-flow.1 · M6 · X1, V01–V02, R05–R06**

At `2fdf7cb` the [display selection](../tests/wpt/README.md#display-selection)
reproduced 61 matches, 210 known failures and four skips. Requiring the
five flow aliases in both positive files exposed exactly ten failures.
Each retained both prior values. The parser rejected `flow` on valid line
47 and the local link stayed hidden at 320 px. An early quoted-value test
closed its HTML attribute too soon. Correcting the fixture restored the
following width on the original parser.

[ADR 118](decisions/118-display-flow.md) resolves complete identifier
sequences to existing block or inline display before the cascade.
Using tokens preserves escape and comment boundaries that splitting raw
text would lose. Keeping a distinct escaped name token limits decoding
to the supported keywords. No new layout mode or change to the
[ADR 116](decisions/116-display-vectors.md) observation method.

On x86-64 Linux with Rust 1.88.0 and one build job, all 66 CSS and
styled unit tests and six WPT integration tests passed in debug and release.
The parser accepted 16 positive calls and rejected all 55 invalid calls.
Of 275 display calls, 71 matched, 200 remained known failures and four
scripted groups were skipped. No unexpected results, crashes or timeouts.
The [link fixture](verification/rendering.md#offline-display-vectors)
matched the reference scenes and all RGBA bytes at 320 and 1024 px.

The [Wasm smoke test](../tests/module.sh) passed under Node 24.22.1.
An additional local v2 raster comparison used a padded link between
two letters, initially hidden. Each alias and an escaped, comment-separated
pair matched its canonical reply. `flow-root`, `flow flow` and
`inline flow extra` retained the hidden result. The three control replies
were distinct.

Workspace formatting, strict all-target engine Clippy, the source guard,
fixture and WPT checksums, documentation and staged whitespace checks
passed. Verified the display guide's line ranges and 16 positive references
against the pinned files. The other WPT selections kept their results.

Keep other display modes unsupported pending separate layout work.
No CSSOM, upstream script, workspace suite, Mac or public loading checks.
No gate change.

## Offline display vectors

**2026-12-22 · Revision 0.71-wpt-expand.1 · M6 · X1, V01–V02, R05–R06**

The [display selection](../tests/wpt/README.md#display-selection) adds
275 calls at the existing WPT pin. [ADR 116](decisions/116-display-vectors.md)
keeps every positive call, including inputs with no native display type.
Checking only the supported keywords would conceal those gaps. Two
documents per literal cost an extra style pass but distinguish a dropped
declaration from a matching prior value. No runtime, dependency or gate
changes. The previous selections retain their own results.

The initial parser comparison required 216 positive declarations and
found six. The engine accepts only `inline`, `block` and `none` in each
positive file. The other 210 calls remain known failures. All 55 invalid
calls were rejected.
The [runner](../crates/engine/tests/wpt/display.rs) checks both prior
values and a following width, and counts each call once. Four scripted
position and float groups are skipped.

On x86-64 Linux with Rust 1.88.0, the three upstream files and the
existing license matched their Git blob IDs. All 19 checksums passed.
A standalone selection check accepted the original files and refused
temporary copies with a missing call, a changed reference, an altered
skip or an embedded declaration separator.

All six WPT integration tests and 38 CSS unit tests passed in debug
and release. Both runs reported 61 display matches, 210 known failures,
four skips and zero unexpected results, crashes or timeouts. Checked the
guide's line ranges against all three files and the failure and skip logs
against the calls.
Workspace formatting, strict all-target engine Clippy, the source guard,
documentation checks and staged whitespace checks passed.

Next review the five flow spellings with existing block or inline
references separately from support for new layout types. This remains
partial compatibility evidence. No workspace, Mac, script, CSSOM or
public loading checks ran.

## Unpacked dependency evidence

**2026-12-22 · Revision 0.71-audit-evidence.1 · M4 · A03, F03, S04 · Public use blocked**

At `36e6072`, [ADR 114](decisions/114-audit-evidence.md) extends the
[offline inventory](verification/network.md#audit-coverage) to the source
trees Cargo actually selected. All five graphs, 20 archives, 1,642
unpacked files, six revision claims and both entitlement inputs matched.
An empty extra directory matters because ring uses the presence of
`.git` to select its build path. The full comparison costs a read of
every packaged file and depends on Cargo 1.88's exact marker format.

A fresh Linux dev build of the broker and embedded isolator libraries
reported 677 packaged rustc inputs and 54 packaged GCC inputs. The first
comparison exposed four generated Wasmi IR files outside the archives.
Record their hashes separately and check the cc flag probe explicitly.
Ignoring the entire output directory would miss changes in compiled code.
The isolator dependency record included the 3,177,689-byte release Wasm
guest, SHA-256 `1e04c765c161638c80da5cdaf17c4b9267ef32304866230fc8476eed41a54294`.
This is an observation on this revision, outside the registry baseline.
A second clean [Linux build](../tests/audit-scope/linux.py) matched both
compiler path sets, the probe and all four generated IR hashes.

Python 3.12.3 passed 18 synthetic tests including altered native bytes,
missing files, unexpected directories, symbolic and hard links, unsafe
archive names, missing native dependency records and generated IR drift.
Workspace formatting and locked offline strict Clippy for broker, tls
and isolator libraries and tests passed on Rust 1.88.0. The single-engine
and network source guards, 146 documents and staged diff checks passed.

No runtime, build recipe for the product, dependency or gate change.
No full suite, Apple compilation, signing, public requests or new
external report review. Published evidence still leaves exact versions,
features, native target and signed images unverified. Obtain independent
coverage and repeat on a supported target as [ADR 105](decisions/105-audit-scope.md#signed-build-and-closure)
requires before considering a trial.

## Container units in line height

**2026-12-22 · Revision 0.71-line-sign.1 · M6 · X1, V01–V02, R05–R06 · Partial**

At `36e6072` the debug runner reproduced three 17 px fallbacks among
31 calls. Replaying the computed file with its actual inline-size rule
still failed lines 39–41. Seven focused checks failed before implementation.
[ADR 115](decisions/115-line-sign.md) resolves typed expressions during
cascade, with separate inheritance for numbers and lengths. Keep only
definite ancestor widths on the stack. This preserves reuse on resize
and the 232-byte computed style ceiling, at the cost of omitting auto
width and viewport fallback. The arithmetic extension is limited to line
height. Margin and padding retain their flat grammar.

A threshold regression found that `sign(7cqw - 7px)` returned one at
100 px. Multiplying before division keeps this cancellation exact without
rounding away a small positive difference. A nesting control also rejected
31 functions under an initial eight-level prototype. Use the CSS Values
minimum of 32 inside calc, retaining the overall term and byte limits.

On x86-64 Linux with Rust 1.88.0 and one build job, both debug and release
[focused checks](verification/rendering.md#offline-line-height-vectors)
passed 68 CSS and styled tests, five WPT tests and six offline example
tests. All 16 WPT checksums passed. The parser accepted 23 declarations
and rejected eight invalid ones. Computed lines 39–41 match 200, 2 and
5 px. The [31 calls](../tests/wpt/README.md#line-height-selection)
give 30 matches and the separate computed `normal` keyword skip.
Colors matched 90/90 and boxes 72/72. Across those three selections,
192 of 193 matched with one skip. No failures, crashes or timeouts.

The release Wasm build and zero-import smoke checks passed under
`sh tests/module.sh`. A separate Node 24.22.1 check used the same
single-use v2 harness to compare 13 complete 320 × 240 raster replies
against literal line heights, each distinct from a 31 px control.
With a 40 px parent and a linked 12 px child, the three calculations
matched a factor of 5 and lengths of 2 and 5 px. Other cases covered
zero and positive signs, exact cancellation, unavailable width,
invalid products and expression limits through 2,000 nested functions.
All six workloads in `sh benchmarks/run.sh 0 1` completed through
100,000 nodes. This dirty-tree run checks correctness only.

Formatting, strict all-target engine Clippy, the single-engine source
guard, documentation and staged whitespace checks passed. No Mac,
live traffic, full workspace, signed worker or distribution checks.
M6 remains open. Public loading and scripting remain disabled.

## Combined offline checks

**2026-12-22 · Revision 0.70 · M4 and M6 · F03, S01–S04, V03, X1**

The [source suite](verification.md#reproduction) now checks the three
certificate fixtures, signature control inputs and native report parser
on both platforms. Keep target execution separate from metadata checks.
The focused Linux checks passed, including the [dependency inventory](decisions/105-audit-scope.md)
and [role graphs](decisions/109-isolation-matrix.md). The updated
[standards selection](../tests/wpt/README.md#line-height-selection) has
189 matches, three known failures and one skip across 193 observations.

Keep public loading off. [Certificate exclusions](decisions/103-certificate-status.md)
cannot establish fresh revocation evidence or log signatures. The new
[launch prototype](decisions/104-launch-binding.md) and [caller checks](decisions/107-composed-pins.md)
still require Apple Silicon execution. The separate display result remains
limited to two 2× screens.

The [Rust receipt checks](#broker-receipt-freshness) and [Swift checks](#broker-reply-ownership)
cover different copies. The five Linux allocation cases exercise the C
interface only. The signed tests must still verify the Swift pipe and
both service boundaries on the same build.

## Navigation without query replay

**2026-12-22 · Revision 0.70-query-history.1 · M4 · B06–B09, F02, P01**

Both new navigation cases failed at `d3e1324`. Back could replay a
query, including an empty one. The [session decision](decisions/095-page-session.md#query-history)
preserves the address of the active document and excludes it from both
stacks when its request target has a query. On close the tab releases
the active address and both stacks even if the host retains its handle.
No change to the profile, its defaults or the bundled reader.

All 31 Linux session tests passed, including redirected reload in each
direction, branch truncation and the existing seeded walks. Formatting,
strict all-target session Clippy and documentation checks passed.
Signed session verification remains separate.

## Broker reply ownership

**2026-12-22 · Revision 0.70-reply-owner.1 · M4 · A03, S02–S03**

The [Swift caller](decisions/097-broker-service.md) checks ownership
before taking a reply and on each bounded pipe wait. The prior final
callback check alone could discard up to a full packet after copying
it. Keep it as the last barrier when Stop races a read. The separate
[controls](verification/network.md#packaged-broker) inspect unread bytes
and descriptor flags. No new authority, grant, timeout or protocol field.

Linux source and documentation guards passed. The Mac was offline.
Swift compilation, descriptor controls, Stop and recovery in the signed
service still require a target run. This does not prove descriptor
provenance, preempt an in-flight system call or resolve the launch gap.

## Launch binding check

**2026-12-22 · Revision 0.69-launch-binding.1 · M4 · A03, S01–S04 · Mac run pending**

At `258b29d`, both helper owners still launch a pathname after verification.
[ADR 104](decisions/104-launch-binding.md) records Apple's parent-imposed
launch requirement and the limits of a Foundation child owner. The new
[separate target](verification.md#launch-binding-check) seals two hashes
in a temporary driver. One rename between preflight and launch gives a
deterministic mismatch without timing a race. Both fixtures have the same
identifier, so checking the role alone cannot distinguish them. The first
write and a clean exit distinguish each positive case. A denied launch
must give a specific error and no byte. No fallback or changes to the
app, privileges, signing checks, service limits or gates.

Inspected the public macOS 27.2 SDK declarations on Apple Silicon macOS
27.2.1 with Swift 6.4.2. The Mac went offline before the baseline could
build. Neither the Swift prototype nor its ad hoc launch cases has run.
On x86_64 Linux, GCC 13.3 built both marker variants with strict warnings.
Each exited zero and wrote its one expected byte. Rust 1.88 formatting
and offline strict all-target Clippy for broker and protocol passed.
The shell syntax check, Make dry run, single-engine and network source
guards, 137 documents and staged whitespace checks passed.
No workspace suite, signed composition, account signing or public loads.

Next run `make launch-binding-test` offscreen on Apple Silicon. Check the
error domain and code on each supported OS before relying on the refusal
criterion. Ownership, sandbox behavior and resource accounting still
require a design and integration tests in both services.

## Audit coverage

**2026-12-22 · Revision 0.69-audit-scope.1 · M4 · A03, F03, S04 · Blocked**

[ADR 105](decisions/105-audit-scope.md) compares three original reports,
upstream sources, releases, maintainer policies, RustSec and GitHub records
with `258b29d`. No applicable unpatched entry surfaced for the six focus
packages. The Wasmi repository lists a fixed 2.0 advisory absent from
the global reviewed results and RustSec. No report establishes coverage
of the exact Apple Silicon build. The local signing evidence covers
synthetic peers. Keep the public, scripting and distribution gates closed.

Use a [separate offline inventory](verification/network.md#audit-coverage)
to expose changed target features, roles and archives. A workspace-wide
tree would include test peers and combine unrelated features. Separate
queries cost more and require a populated Cargo cache. They cannot prove
the linked binary. All five trees, 20 archive checksums, six packaged
revision claims and both entitlement inputs matched. Nine in-memory
negative controls refused a changed version, feature, build role, lock
digest, missing row, dirty flag, archive digest, numeric grant and extra
grant. All six index records and original manifests matched. The crates.io
package API refused access, so release checks used the public sparse index
and upstream records.

On x86_64 Linux, Python 3.12.3 and Rust 1.88.0, locked offline debug
`cargo test -p tls --lib certificate::` passed 16/16 selected (eight
filtered) and `cargo test -p isolator --lib` passed 3/3. None ignored.
Workspace formatting and scoped strict Clippy for tls, broker and isolator
libraries and tests passed. The source guard, 137 documents and staged
whitespace checks passed. No full suite, release build, Mac run,
assembly regeneration, product traffic, signing or entitlement change.
Recheck webpki support before February 24, 2027. Obtain independent
coverage and verify the actual signed target on a supported toolchain.

## Offline certificate exclusions

**2026-12-22 · Revision 0.69-cert-status.1 · M4 · F03, S04 · Public use blocked**

[ADR 103](decisions/103-certificate-status.md) adds 3,138 exact certificate
denials and five public key denials to webpki's verified paths. Checking
candidates lets an independent valid path survive an unrelated entry.
The snapshot can reject a listed certificate without its missing DER.
It cannot establish current status. No trust window, dependency or gate change.

On x86_64 Linux with Rust 1.88.0 the new valid-leaf denial failed before
the callback was connected. All five initial status tests passed after it
was wired in. The independent V5 comparison and three fixture hashes matched.
The [15 missing certificates](decisions/103-certificate-status.md#bayerische-ssl-ca-2017-01)
remain unavailable. OpenSSL 3.0.13 verified both disclosed Bayerische CA
paths under a retained root. The initial server-leaf purpose check refused
the issuing CA, as expected for a CA. Checked CA purpose and verified the
paths separately. No conclusion about the missing certificate's signature.

[Focused TLS checks](verification/network.md#certificate-exclusions) passed
51/51 in debug and 51/51 optimized, none ignored. The four optimized test
binaries repeated 51/51 with zero network calls under strace. All 13 DER,
signature and chain fixture hashes matched. Normal dependencies exclude
rustls and rcgen. Scoped formatting, strict Clippy, the single-engine
guard, 137 documents and staged whitespace checks passed.
Synthetic signed CRLs demonstrated
refusal of revoked, wrong-signer, unknown and expired status. Webpki returned
three SCT log IDs on the Amazon vector and none on TÜBİTAK. It cannot
authenticate them through this API. No production CRL source or CT verifier.

Before a trial, decide whether to authorize the [offline platform study](decisions/103-certificate-status.md#proposed-owner-decision).
Require fresh status, CT and the rest of the trial-date review. No Mac,
workspace suite, browser traffic, entitlement change or live trial.

## Native baseline replay

**2026-12-22 · Revision 0.70-native.1 · M6 · V03**

The six release checks and both six-case [Linux runs](../benchmarks/README.md#replay-a-default-run)
at `258b29d` passed. [ADR 106](decisions/106-native.md) records why the
shared VM is unsuitable for a speed comparison. All 276 iterations
partitioned correctly and 96 median/MAD pairs matched. The checker also
accepted the two earlier reports and rejected malformed controls.
The Mac was offline for this slice. Its new collector still needs a real
run. No engine change or gate decision.

## Composed caller checks

**2026-12-22 · Revision 0.70-composed-pins.1 · M4 · A03, S01–S03**

Added [two signer controls](decisions/107-composed-pins.md) to the existing
opt-in [composition test](verification.md#signed-service-composition).
Three Python tests passed on Linux, including wrong team, ambiguous
pins, malformed values and wrong receipts. A local C driver against the
release session at `258b29d` injected BrokerLost at open and RenderUnavailable
at the first scan. Both produced Cancel then Unavailable with no page
or history. Shell syntax and source checks passed. The Mac was offline.
Swift compilation, real XPC refusal, cleanup and the signed build still
need target execution. No authority or gate change.

## Broker receipt freshness

**2026-12-22 · Revision 0.70-broker-freshness.1 · M4 · A03, N01–N02, S02–S03 · Verified offline**

[ADR 111](decisions/111-broker-freshness.md) addresses the Rust part of
[ADR 109](decisions/109-isolation-matrix.md). Delay receipt decoding
until the effect queue drains and the pending load matches the document,
operation and broker phase. Reuse that check when applying the event.
This costs a second comparison and avoids synchronizing a separate
ticket cache across cancellations. Keep the existing copy lifetime,
failure retirement, history rules and final frame check.

With the original code at `4812a91`, each of the first four
[regressions](verification/shell.md#broker-receipt-freshness) counted seven
allocations on its first ignored success. Isolate the counter in one test
binary and measure the calling thread so parallel tests cannot add noise.
Valid synthetic buffers keep the pointer contract intact. The counter
measures Rust allocations. Source inspection places both buffer borrows
inside the decoder after admission.

On x86-64 Linux with Rust 1.88.0 and GCC 13.3, the focused debug and release
checks each passed 31/31 with no skips, including C layout. The five
receipt cases saw zero allocations for ignored and busy successes
and positive counts for matching calls.
A current fetch with a misplaced policy bit cancelled and failed once.
The valid path committed the exact pixel with both history flags clear.
A temporary C11 caller linked the debug static library and passed busy,
open, duplicate scan-number delivery, Close and retired delivery checks.
Formatting, source guard, 138 documents and staged whitespace passed.
Locked offline all-target Clippy passed for session with protocol/page-abi
and warnings denied.

No Swift, Mac, full workspace, live traffic or distribution checks.
Verify Swift freshness before reading and exercise both signed connections
separately. S2 remains open. Public loading stays disabled.

## Five-role isolation review

**2026-12-22 · Revision 0.70-isolation-matrix.1 · M4 · A03, F02, S01–S03 · Open**

[ADR 109](decisions/109-isolation-matrix.md) traces the reader and both
signed compositions at `258b29d`. Keep exact grant checks distinct from
access denials in other builds. A held success after Stop checks stale
delivery. Active cancellation through both services, rejection before
copying stale broker data, launch integrity and shared-shell pressure
remain open. Review the scope of F02 for in-memory Back and Forward URLs
before integrating the session. No change to runtime, grants or gates.

The [source guard](verification.md#signed-service-composition) resolves
six locked, offline dependency graphs separately. This catches transitive
crate and feature drift missed by scanning direct manifest names, at the
cost of requiring cached Cargo dependencies and review on graph changes.
It also checks the two source entitlement sets. Keep signed checks separate.

On x86-64 Linux with Rust 1.88.0 and Python 3.12.3,
`cargo test --offline --locked -p session
--features protocol/page-abi --lib --test policy --test bands --test navigation
--test failures` passed 26/26. The debug `public-broker` self-check and
both [service bridge tests](../tests/packaged-broker/bridge.sh) passed.
The source guard and artifact scans on the synthetic child and broker
library passed. Seven in-memory guard controls rejected an
extra broker, probe feature, reference peer dependency, interpreter, integer
grant, extra grant and missing grant. Formatting and locked offline strict
all-target Clippy passed for browser, session, broker, isolator and
render-module with protocol/page-abi. Shell syntax, 137 documents and
staged whitespace passed. No Mac run, full workspace suite,
public request or distribution check.

## Calculated line height

**2026-12-22 · Revision 0.70-line-calc.1 · M6 · X1, V01–V02, R05–R06 · Partial**

At `288232d` the offline debug comparison reproduced 23 of 31 matches.
Five focused checks failed before implementation, including the missing
declaration at computed line 34. [ADR 110](decisions/110-line-calc.md)
reuses bounded edge sums. Resolving the percentage with the final font
size keeps inherited pixels independent of width and child font changes.
Deferring to box layout would use a different basis. Saturating conversions
preserve finite values but can lose precision at extreme magnitudes.

On x86-64 Linux, Rust 1.88.0, the [focused checks](verification/rendering.md#offline-line-height-vectors)
passed in debug and release with one job. Each ran 61 CSS and styled
tests, five WPT tests and six offline example tests. Coverage includes
invalid and excessive sums, both parser limits, signed terms, inheritance,
link bounds on resize and a change in line advance from 24 to 14 px
after restyling. The parser accepted 20 declarations and rejected eight
invalid inputs and three unsupported calculations.

The [same 31 calls](../tests/wpt/README.md#line-height-selection) now give
27 matches. Computed lines 34, 36 and 37 match 90, 0 and 30 px, and valid
line 22 matches the local 90 px control. Three known failures involving
`sign()` and container units retain 17 px. The computed `normal` keyword
remains skipped. Colors matched 90/90 and boxes 72/72. No unexpected
results, crashes or timeouts. M6 remains open.

The release Wasm build and import-free smoke test passed under
`sh tests/module.sh`. A separate Node 24.22.1 check compared full v2
raster replies for a two-line link at 320 × 240. With a 20 px parent
and 12 px child, calculated heights matched 50, 15 and 0 px literals.
A unitless addend, coefficient overflow and 2,000 nested groups each
kept 17 px. Every reply differed from a 27 px control.

All six cases completed in `sh benchmarks/run.sh 0 1` on the modified
tree for correctness only. Strict all-target engine Clippy, formatting,
the source guard, all five fixture manifests, documentation and staged
whitespace checks passed. No Mac, full workspace, live loading, browser
harness or release qualification. No changes to dependencies, gates or
budgets. Further compatibility work needs separate review of container
units, math functions and computed keywords.

## Offline line height vectors

**2026-12-22 · Revision 0.70-wpt-fonts.1 · M6 · X1, V01–V02, R05–R06 · Partial**

All three line-height files and the root license matched upstream Git
blob IDs at the existing WPT pin. The initial Linux debug comparison
matched 23 of 31 calls. Seven calculations left the 17 px prior value.
The first declaration failure was computed line 34. The computed
`normal` keyword has no representation in the pixel output and remains
a skip. [ADR 108](decisions/108-line-height.md) uses numeric heights
instead of the engine's two weight classes to retain direct comparisons.
It extends [ADR 027](decisions/027-offline-wpt.md) without changing CSS.

On x86_64 Linux with Rust 1.88.0, [debug and release](verification/rendering.md#offline-line-height-vectors)
each passed five WPT integration tests and 35 CSS unit tests. The
[selection](../tests/wpt/README.md#line-height-selection) matched eight
computed, eight invalid and seven valid cases. Seven known failures and
one skip remain. The parser accepted 16 declarations including `normal`,
rejected all eight invalid inputs and rejected all seven calculations.
Zero unexpected passes, unexpected failures, crashes or timeouts.
Colors matched 90/90 and boxes 72/72. Disposable copies detected a
changed pixel reference, a simulated unexpected pass, an added call and
a changed calculation on a known failure line.

All 16 WPT hashes, engine formatting, strict all-target engine Clippy,
the source guard, documentation and staged whitespace checks passed.
No workspace, Mac, browser, JS harness or live product run. M6 remains
open. Revisit the gaps with line-height math and keyword support.

## Isolated heap measurements

**2026-12-22 · Revision 0.69 · M5 · J02, S03**

Both normal and serial Linux checks of `0583628` stopped at the
`heap-objects` deadline before the expected heap refusal. Shortening
batches alone still allowed full cycle scans within a task. The
[fixed measurement](decisions/098-script-session.md#heap-measurement-scope)
keeps the same list and two-million-object upper bound. Use 1,000 tasks
of 2,000 objects, defer cycle collection on these rooted lists and check
live bytes at refusal in both probes. No change to the ordinary VM,
the 100 ms deadline, the heap limit or the process watchdog.

The Linux debug worker suite passed. The first optimized run passed both
heap checks but timed out on the independent `async-below` case. The
next optimized run passed with one build job. Both successful runs measured
67,108,384 live bytes at refusal, 480 below the ceiling, and passed the
bare-null and infinite-loop controls. Strict Clippy and formatting passed.
Shared CPU delays can still interrupt any task. Full and signed checks
remain separate.

## Independent pre-trial review

**2026-12-22 · Revision 0.68-trial-review.1 · M4 · F02–F03, S04 · Blocked**

[ADR 102](decisions/102-trial-review.md) compares `0583628` with current
public records. Both IANA documents matched. The Mozilla CSV changed,
but all 112 compiled Websites entries matched. Independently reproduced
the 109 retained anchors and their sole constraint. No route from the four
dated keys to a retained anchor appeared in 10,472 disclosed certificates.
Fifteen V5 fingerprints lacked DER. No applicable RustSec record found for
the 20 target packages. Reproduced ring's 11 Apple arm64 assembly inputs.
The exact build and audit scope remain unverified.

Kept the clock and all gates fixed. A new 90-day window would require
a trial-date review. Reconcile 18 scheduled April removals before any
extension crosses them. Used a memory peer instead of loopback to count
writes and exercise the dormant driver without network access. This leaves
the actual system resolver, socket and signed integration untested.

On x86_64 Linux, Rust 1.88.0, Python 3.12.3 and OpenSSL 3.0.13,
[focused checks](verification/network.md#independent-pre-trial-checks)
passed in debug and release, 48/48 each, none ignored. The five optimized
executables repeated all 48 with zero network calls under strace. All four
historical vector hashes matched upstream. OpenSSL independently accepted
both server names at the pinned times using only their corresponding
roots. The dormant driver refused a private chain after one ClientHello,
retired both wrong-clock cases before lookup and refused both address
families before connecting at the inclusive clock boundaries.

During a separate public audit lookup the scratch downloader overwrote
its own source list with a Mozilla report. This caused malformed URL
errors and failed host lookups for words in the report. Stopped it and
found no unexpected HTTP response headers. Use distinct input and output
paths and one fixed URL per download.

Formatting, scoped strict Clippy, source guard, 136 documents and staged
whitespace checks passed. No Mac, full workspace run, live product
traffic, trial or permission change. Repeat with complete certificate
evidence and resolve the [remaining blockers](decisions/102-trial-review.md#still-blocking-a-trial).

## Signed page composition

**2026-12-22 · Revision 0.68 · M4 · A03, N01–N05, S01–S03**

The [two-service driver](decisions/096-signed-pages.md) sends real v4
packets derived from the controlled broker's wire 3 responses. It checks
cleanup before painting and keeps the socket implementation out of the
host, both services and their tools. Only the test app sees the comparison
pixels. Public loading and distribution remain disabled.

On arm64 macOS 27.2.1, `make composition-test` and the separately
authorized `make signed-composition-test` both passed. Each checked
all five sandbox grants and signing identities, matched 2,097,152 RGBA
bytes across two 1,024 × 256 windows, and verified the redirected URL,
title and one omitted image. Certificate, HTTP and connection failures
kept history intact. A held broker reply after Stop caused no work.
Both inline restrictions reached each scan and the raster. Back restored
the second window on a newer document. The Swift client type-checked.
The v4 Rust session passed 611 Linux tests with the 64 KiB limit and
the real-pipe session checks. The combined full suites remain separate.
No public destination, user profile or visible UI was involved.

## Controlled 64 KiB path

**2026-12-22 · Revision 0.67 · M4 · F03–F04, S02–S03**

The [target measurements](../benchmarks/page-cost.md) now support
64 KiB of HTML through broker wire 3, its Swift receiver and renderer
v4. The earlier versions still require 16 KiB. At 128 KiB a later window
exhausted the existing fuel allowance. No CPU, memory or fuel limit
changed. This is an admission cap, not a guarantee for arbitrary pages.

Three cross-crate budget checks, five broker weight tests and the
Pages.h native validation suite passed on Linux. Require the signed
broker and launcher controls in `make verify` and test the Swift receiver
at 65,535, 65,536 and 65,537 bytes. The session and signed composition
remain separate steps. The app still has no public network permission.

At `7927150`, 562 Linux and 602 Mac Rust tests passed. The signed native
script checks measured 510,960 stack bytes at the deepest accepted call.
The app refused six external operations at startup and after the self-test.

## Resolver roadmap

**2026-12-22 · Revision 0.66 · M4 and M6 · F02, X2**

[Owner direction](decisions/093-live-broker.md#resolver-roadmap) keeps
macOS resolution on the M4 path. Plan an optional in-house resolver
after live browsing, preserving system DNS for split VPN and encrypted
configurations. No resolver, setting, entitlement or gate changed.
Checked document links, the source guard and whitespace.

## Session page packets

**2026-12-22 · Revision 0.65-session-v4.1 · M4 · A03, F04, N01–N02, R05, R08–R09, S02–S03 · Verified on Linux**

[ADR 101](decisions/101-session-v4.md) replaces the temporary session wire
adapter with v4 and adds the broker's mandatory style mask to the receipt.
One manifest carries it through both scans and every raster. The launcher
and manifest now use the same operations. The session publishes a title
and content height with the first visible band. It supplies the packet's
width, height and offset on both scans and rasters so the caller can set
a reply limit even during a resize. The header only appends style_blocks
to SessionReceipt. SessionEffect keeps its layout.

**Regression checks.** On Linux with Rust 1.88, two new tests failed on
the previous implementation. A changed title on resize passed unnoticed,
and inconsistent height on a scrolled-away band halted painting. The session
now ignores obsolete bands before adopting metadata and compares titles
even across sizes. Strict Clippy flagged the larger painting stage. Boxing
the provisional surface adds one allocation per load that reaches paint
and avoids reserving the whole surface in earlier stages.

**Evidence.** On x86-64 Linux with Rust 1.88.0 and the fixtures at
`b3f527b`, all 28 tests in `cargo test --locked --offline -p session`
passed, including the C11 size and field offsets for both records.
The [service check](verification/shell.md#page-session) passed under
`sh tests/session.sh`, including 1,824,494 four-event orders and 5,000
seeded walks. The redirect committed “The color of a pixel” with all
7,372,800 RGBA bytes matching the native reference. Rows 256–511 also
matched after scrolling. Resize retired the previous window. Nine held
replies after Stop and malformed current replies made no commits. Late
meta policy produced unsupported content without retry. The synthetic
wire 3 CSP mask survived resize. Authored receipts with all four masks
produced the expected image requests and colors. The renderer ceiling
on this branch is 16 KiB. Tests follow PageRequest::MAX_HTML.

Package formatting, strict all-target Clippy, documentation validation,
the single-engine and binary guards and diff checks passed. No Mac, XPC,
workspace-wide suite or live traffic. Signed composition and verification
at any higher limit remain open. No gate changed.

## Page limit alignment

**2026-12-22 · Revision 0.65 · M4 · F03–F04, S03**

The [integrated budget check](../crates/protocol/tests/page_budget.rs)
failed with 524,288 broker bytes and 16,384 renderer bytes. The controlled
broker now applies the smaller ceiling. Keep it in sync with measured
renderer changes. A test checks both constants because the import-free
guest must not link the broker. The wire 3 policy and v4 decoder are
still separate components pending session integration. All three packet
budget checks, five broker weight checks and six policy tests passed
on Linux with Rust 1.88.

## Attended desktop checks

**2026-12-22 · Revision 0.63-sidecar.1 · M2 · B01–B05, B10–B12**

On arm64 macOS 27.2.1, the Mac display was 1,512 × 982 points and the
extended iPad display was 1,164 × 727 points. Both reported 2×. Launching
a bare tool from the background session timed out waiting for key status.
Using separate temporary app bundles through Launch Services made AppKit
deliver real focus changes. The [attended mode](verification/shell.md#attended-run-with-sidecar)
starts only on explicit request. The unattended mode retains the idle rule.

During the agreed window, the visible programs reported focus, accessibility
order, Library presentation, copy and paste, B3 simulated transfers and B4
permission decisions passed. The copy test runs the restore path after
checking the pasted fixture. No clipboard text was logged. The reader
moved to the second screen and back. Both moves checked distinct screen
identity, focus, scroll, zoom, link activation and matching pixels against
a window created at the destination. No settings were changed.

The rehearsal passed selection of a different scale first, equal scales
only on the partial path, refusal of one display or a duplicate identity,
and the private clipboard tests. The two visible binaries ran via
`open -W -n` with the same inputs as the runner. The new wrapper itself
was syntax checked only. A real scale change is still open. The tests
drive AppKit programmatically and check accessible names, without
enabling spoken VoiceOver or granting actual file or external app access.

## Local development identity

**2026-12-22 · Revision 0.64 · M4 · A03, S01–S04**

The [separate local signing check](decisions/100-local-identity.md)
verified the existing developer certificate, team, application identity,
build pair and nested pins. In the first namespace a differently signed
control timed out, as did a later run there. Neither counts as a
refusal. Keep the ad hoc comparison static. In an independent namespace
the runtime case instead signs every participant with the same developer
identity and changes only the service's expected leaf and the resulting
outer seal.

On Apple Silicon the three positive replies matched in 158.308, 15.636
and 205.352 ms. The same launcher recovered after active Stop. The
wrong leaf yielded an interrupted connection with zero matches. The
signature and entitlement checks passed. No identity was created or
account changed. No public loading, normal app changes or distribution.
The full combined suites and general service checks remain separate.

## Guard the desktop clipboard

**2026-12-22 · Revision 0.63 · M2 · B04–B05, P01**

The shell wrapper previously saved the general clipboard before checking
the screen lock. Its exit trap could restore old data over a later copy.
The [visible check](verification/shell.md#visible-desktop-run) now takes
a bounded plain-text snapshot in memory after the lock and idle checks.
Restore only while the fixture still owns that pasteboard change. This
skips unsupported representations and avoids passing contents through a
shell. There is no atomic comparison-and-write operation in this API.

On Apple Silicon macOS, Swift type checking and `make desktop-rehearse`
passed with focus, accessibility order, Library presentation and a
private pasteboard. The original Unicode text with trailing newlines
survived, a newer copy won and image data was refused. The general
clipboard, visible windows and second display remain untested.

## Desktop shell evidence

**2026-12-22 · Revision 0.58-desktop.1 · M2 · A02, B01–B05, B10–B12, S01–S02 · Partial**

S1 host is closed. B1 needs only its visible, clipboard and display steps.
The development Mac was locked with its lid closed and no display attached,
so no window was brought forward and the clipboard was not touched.

**S1 host.** The [access check](verification/shell.md#denials-in-the-shipped-app)
loads the probe into the unchanged Browser.app at launch. Earlier probes
used a second identity. All six operations returned EPERM at launch and
again after the full self-test. All six succeeded in the control. The code
hash was the same before and after.

**B1.** The [focus and accessibility cases](verification/shell.md#focus-and-accessibility)
passed in the self-test. They cover background commits, private refusal,
find wrapping, zoomed links, reading order and wrapped links.

**Finding.** The new tree walk failed at first. AppKit exposes a control's
cell, but labels were set only on the view. The address and find fields had
no name, and each Remove button in Library omitted its address. Labels now
reach both. Nothing changes on screen. The History case also checks the cell.
A real client could not be queried while the Mac was locked.

**Choice.** One [desktop program](../tests/macos/desktop/DesktopChecks.swift)
shares its assertions with the self-test, so visible and offscreen runs
cannot drift apart. Manual steps would be hard to repeat. The cost is a
guard that refuses to run on a Mac in use.

**Checks.** On macOS 27.2.1 the native self-test, offscreen rehearsal,
navigation, action fixture, reader action, signed host, page and packaged
suites passed, along with the access check. No Rust source changed. Document,
source guard and diff checks passed on Linux.

**Next.** Run `make desktop-test` on an unlocked, idle Mac and
`make display-test` with a second display. The visible modes compile and
were refused by their guard, but have not run past it. Physical input
provenance needs a control that accepts real clicks.

## Script stack ceiling

**2026-12-22 · Revision 0.62 · M5 · J02, S03**

The [byte probe](#script-session-evidence) showed a deepest accepted
recursion of 527,040 bytes, 2,752 above the S03 ceiling. The VM checks only on
entry to a script frame and does not count the native callback below it.
Its limit is now 496 KiB, which leaves 16 KiB for that callback. The test
no longer tolerates any excess over 512 KiB. Scripts lose about 16 levels
of the probe's recursion. The alternative was to raise the ceiling to match
the measurement, which would turn a limit into a description. This revision
also joins the [shipped app checks](#desktop-shell-evidence). The merged
Linux worker passed at 514,464 bytes with a 720-byte step. The integrated
Mac measurement remains a separate check.

## Script session evidence

**2026-12-22 · Revision 0.58-script-evidence.1 · M5 · J01–J03, S02–S03 · J1–J3 verified**

A [fixed session](decisions/098-script-session.md) now drives the script
worker with compiled inputs and returns one frame per task. The host shows
it only for the current document and operation. J1–J3 are closed. M5 stays
open for S1–S3, and no script route exists in Browser.app.

**J1.** Each of five event frames matched an independent static document in
all 128,000 bytes. A complete late frame from the same fixture with the same
operation number was refused because its document had been replaced.

**J2.** Before the [stack correction](#script-stack-ceiling), on macOS 27.2.1 the last accepted recursion used 527,040 bytes with
1,008 per step against 524,288. The excess is the native callback below the
VM's check. The heap held 101,384 live bytes plus a 67,007,159-byte buffer
and refused one byte more. Small objects filled 67,108,488 of 67,108,864.
Medians from deadline to return were 8, 10 and 52 µs and the maximum was
84 µs over 33 samples. The [queue counts](decisions/034-job-admission.md)
show that internal bursts can pass 1,000 entries before the VM stops. None ran.

**Two findings.** A heap filled by small objects had no room for its own
error text and exited as a script error (3). It now exits as heap (12), and
a bare `throw null` still exits 3. One native string search never polls the
interrupt. Only the two-second process deadline ends it, so that watchdog
must stay independent of the VM.

**Native navigation.** Beside a real unordered `ReaderWindow`, the longest
main queue gap was 22.6 ms idle and 25.0 ms while a worker was stalled for
its whole life. The limit is 100 ms. Native commits replaced a stalled and
a looping callback in 1–40 ms, each worker ended by our signal. Late
callbacks and frames changed nothing. Reload, Back, Forward and recovery
began with zero submissions. Thirteen consecutive runs passed. The first
measurement failed at 257 ms with the same 245 ms gap when idle. The cause
was the unoptimized painter, so the target now builds the reader as shipped.
One early run sent input before a reopened page was ready. The test now waits.

**J3.** An [observer](../crates/script/macos/observe.c) loaded into the signed,
sandboxed worker counted zero sockets, sends, Mach messages, files opened
for writing, shared mappings, children or disk writes in eleven cases and
two sessions. The kernel's message total was 2 in every run, both from the
observer. Each counter moved in a separate control. None of 126 imports
opens a network or service connection. No sudo was used.

**Checks.** The signed worker suite and denials, observer and native test
passed on the Mac with Rust 1.88.0. The portable suite, format and Clippy
passed on Linux. The observer cannot name a raw system call, but kernel
totals include them. The native test uses unordered windows, so it does
not cover visible focus. No workspace run.

## Page session

**2026-12-22 · Revision 0.58-session.1 · M4 · A01–A03, B06–B09, F02–F03, N01–N05, S01–S03 · Portable part**

[ADR 095](decisions/095-page-session.md) adds `crates/session`, the
coordinator from the [page path](#page-path-contracts). One tab takes an
address or link through the broker, both scans, the fetches and the raster to
a commit. Back, forward, reload, stop, close and one manual retry keep the
earlier page, scroll and history on failure. Tall pages use bands. A C
interface with copied, bounded buffers is ready for Swift. No Swift, UI,
ordinary reader or gate change.

Enumerating short event orders found a real fault. Resizing and returning to
the first size while its raster ran lost the page height, which left the
lower part blank for good. Each frame now keeps the height of its size.
Eight deliberate faults were then added one at a time. Seven failed the
rules. The eighth reported an outdated frame as a renderer crash, so the
rules now also refuse any failure caused by a valid reply, and catch it.

On x86-64 Linux with Rust 1.88.0 the package tests passed, including the
header layout compiled as C11. `tests/session.sh` passed 1,824,494 orders of
four choices and the service check over real pipes: a redirected color page
with 7,372,800 matching RGBA bytes, a 404 image, a certificate failure, seven
other failures and eight replies held across Stop. The reader's dependency
tree is unchanged.

The renderer wire here is still v2 and v3, so more than one band is tested
only with synthetic replies. Next, adopt page packets v4 in the wire module
and compose the signed services. The [record](decisions/095-page-session.md#limits-of-this-record)
lists what a person cannot see yet, including anchors and DNS failures.

## Broker service

**2026-12-22 · Revision 0.61-broker-service.1 · M4 · A03, F01–F04, N01–N05, S01–S03 · Controlled component**

[ADR 097](decisions/097-broker-service.md) records the choices.

**Public pipe.** Wire 3 carries any named HTTPS origin, allows 35 s per
exchange and names a DNS failure. Wire 2 and every study keep their rules.
A second [synthetic child](../crates/broker/examples/public-broker.rs) speaks
wire 3 over the same in-memory peers. Its self-check covers a DNS name with
no address and six stalled loads beside a working one. A load over a capacity
ceiling now waits in the app's pool, where the studies refuse it.

**Page weight.** The first wire 3 build allowed 512 KiB of HTML.
The current renderer still takes only 16 KiB. The service build therefore
limits wire 3 to 16 KiB too. Wire 3 leaves out a sheet
or image that is too heavy, which on wire 2 ends the page. The numbers live in
one place and tests compare two of the three with the existing renderer.

**Static policy.** Wire 3 discards reviewed inert metadata, applies header
CSP to each resource and carries two inline restrictions with the document.
The first regression run admitted an opaque sandbox. It now refuses the
document before accepting its origin. Keep meta pragmas refused and omit
nonce or hash exceptions until the guest can prove them. The alternative
of passing nonces would lose the original markup needed for that check.
Separate the pool client from admission so receipt state stays with its
document. [Threat review](decisions/097-broker-service.md#static-response-policy)
and [reproduction](verification/network.md#wire-3-static-policy).

Linux x86-64, Rust 1.88.0, passed 102 resources tests, 41 broker IPC and
pool tests, the synthetic public-broker self-check, strict all-target
Clippy for both crates, formatting, documentation, source and diff checks.
The policy slice used no live reads, shell, renderer or signed integration.

**Packaged service.** [One signed service](decisions/097-broker-service.md#packaged-service)
runs independent serial tab queues under one admission pool. This allows
concurrent loads without multiplying capacity per service. Releasing a
document drains its queue before replacement. Keeping an owner through
fetches consumes a slot even between calls. The coordinator must release
it when finished. [Client contract](implementation/network.md#packaged-brokerxpc).

The added immediate Stop check initially failed checked close. The writer
could already be closed before XPC admission. Keep the stopped lease long
enough to acknowledge release without launching or reading input. The
same case and explicit recovery then passed.

On arm64 macOS 27.2.1 with Rust 1.88.0 and Swift 6.4.2, the offscreen
[ad hoc signed checks](verification/network.md#packaged-broker) passed
with the ordinary packaged service and a separate probe build. The latter
checked three mismatched identities, exact rights, six file and loopback
denials in each of service and child with positive controls, two tabs,
local 404, skipped sequence, early and partial-reply Stop, expiry, CSP,
DNS and replacement on the same service. The observer saw a live held
child disappear within two seconds of abrupt caller exit. This is not
a wait status or proof for other phases.

Both bridge tests passed on Mac and Linux. Linux also passed the 41 IPC
and pool tests after resizing, the public-broker self-check, strict Clippy
for both crates and the standalone bridge tests, rustfmt, source guards,
documentation and diff checks. No live traffic, entitlement changes, UI,
full workspace run or distribution. Next verify the separate signed
composition with Launcher, session and repeated renderer policy delivery.
Production signing and atomic launch verification remain open.

## Network child

**2026-12-22 · Revision 0.58-live-broker.1 · M4 · F01–F04, N01–N05, S01–S04 · Component**

The broker can now make a real HTTPS request, but no build that ships or runs
contains the code. [ADR 093](decisions/093-live-broker.md) records the choices
and the nine things activation still needs. The adapter owns a single-use
authority, connects without blocking and notices a stop within a 50 ms slice.
Public documents have their own scheduler mode, keep their queries and get
the 10 s and 30 s limits of S03. The controlled path keeps its rules and waits.

**The resolver choice changed during the work.** Reading `resolv.conf` and
sending UDP was the expected route. On macOS 27.2.1 that file says most
processes do not consult it, and plain queries would bypass encrypted DNS and
split VPN rules. The child asks the system service instead, through a call
libSystem already exports. It gives up seeing DNS messages and alias chains.

A first version claimed the authority before checking the launch arguments.
It now claims only for a valid launch. One test server also failed on the
reset that a refused certificate causes. It now treats that as closure, and
the assertion that no request arrived is unchanged.

The first Mac run failed two of 49 broker cases. One was a defect. Darwin
reports a closed pipe only when `POLLHUP` is requested, so a child whose owner
vanished would have worked on to its deadline. Linux reports it regardless and
hid this. The other was the test's way to stall a connection. Darwin resets a
full accept queue, so that case now dials an unowned `127/8` address, which
routes to `lo0`. Its deadline and stop assertions are unchanged.

On x86-64 Linux with Rust 1.88.0 the broker, resources, tls and transport
suites passed 212 tests, and the socket and driver cases passed twelve
repeat runs. On arm64 macOS 27.2.1 the same suites passed 214 at `6b2e21f`,
with twelve clean repeats. The two extra cases asked the real system service
for `localhost` from the Mac's own records and stopped a lookup early.

Signed ad hoc with App Sandbox alone, that same lookup failed to reach the
service. The child under the same signature denied loopback and private URLs
and reported a transport failure for an `.invalid` name, each within 0.2 s.
It links the same two system libraries as the controlled child. The app,
broker study, packaged app and page study built and passed with the guard at
`dae3ee2`. The later fix touches only flagged and test code.

The guard refused the real child, a stripped copy, a flagged library, a rogue
recipe and an app dependency on the broker. It passed the ordinary library
and controlled example. No public address or resolver was contacted, so a
public lookup, a public certificate and the entitlement remain unverified.
No gate change.

## Signed broker Stop

**2026-12-22 · Revision 0.56-broker-lease.1 · M4 · A03, F03, N01–N02, S02–S03 · Partial N3**

[ADR 090](decisions/090-broker-lease.md) keeps the Rust owner serialized.
A private pipe per operation lets the caller signal Stop while XPC
invalidation is queued. Synchronous checks add polling cost but preserve
the caller's exact clock through Rust and both ends of the reply pipe.
The earlier synthetic transport timeout completed immediately. The new
standalone child flushes a partial header so Stop requires observable
work. The page build shares the deadline and checked close without
admitting the new action. A failed wait now prevents a successful close
or usage report even when the wait right was consumed.

The first signed negative control tried Foundation's abstract null handle.
XPC aborted during encoding. Passing a concrete read handle for the null
device exercised non-pipe rejection on the service. On arm64 macOS 27.2.1,
Rust 1.88.0 and Swift 6.4.2, [the signed check](verification/network.md#signed-offline-broker)
then passed, including a rerun after adding a zero-time poll before
caller reads. Review then made that poll retry a signal interruption
and gave the held child an uninterruptible sleep. Both signed studies
ran again from a clean clone of `feb382b`. The cold HTML matched in
120,521,000 ns. Serial 21 acknowledged Stop in 16,193,000 ns, 22 and 23 were stale,
24 delivered generation 6 HTML, 25 was stale and 31 matched its CSS.
The original service PID held throughout. These are individual observations.
All six malformed caller controls, 32 admitted exchanges, serial 33
refusal, single close, three bridge tests, five fixture checksums,
signatures, entitlements, access controls and three identity mismatches
passed. The Mac release broker example passed.

`make page-test` also exited successfully at `feb382b`. The page matched
six deliveries and three renderer replies in 410,308,000 ns. The checked
close preceded a broker child report of 6,076 us CPU and 4,210,688 bytes
RSS. Page totals of 454,970 us CPU and 312,721,408 bytes RSS stayed within
the unchanged limits. Tab recovery, launcher and raster identity refusals
and external access checks passed. On Linux, 29 library tests, 18 driver
tests, the controlled example, the page bridge tests and the portable
page check passed. The paired pressure run was not repeated. Its client
only passed type checking, before the review edits.

## Offline page launcher

**2026-12-22 · Revision 0.62-launch-pages.1 · M4 · A03, B13, N01–N02, S01–S03 · Verified offline**

[ADR 099](decisions/099-page-launcher.md) separates general calls from
sealed packet replay. Sharing descriptor setup and terminal waits avoids
two versions of the child limits, at the cost of checking both old build
variants after extraction.

**Child boundary.** On arm64 macOS 27.2.1 with deployment target 14,
the [C control](../tests/launch-pages/Child.c) checked a scan, caller
EOF after input, wrong role, oversize, wrong identity, trailing bytes,
a nonzero exit and a held reply past a 250 ms deadline. Each returned
PID yielded ECHILD on a second wait. A new regression exited 2 when
the second lease check forgot a forbidden byte. Latching the invalid
state through reap fixed it.
Both old C variants compiled with warnings fatal. The existing owner,
transfer and paint progress controls passed. The rebuilt sealed
`--verify-renderer` diagnostic matched 45, 83 and 7,373,277 bytes.

**Signed fixture run.** With Rust 1.88.0 and Swift 6.4.2 in Swift 5 mode,
[the v4 check](verification/renderer.md#offline-page-launcher) passed on
that Mac. Rejected calls returned no child or bytes. Both discovery roles,
the policy byte, title, offset, 2,048 × 2,048 frame, packet boundaries,
typed failures and counter exhaustion passed. Two active stops returned
confirmed kills and the earlier document then rendered on the same
launcher. A wrong window released no bytes. The three changed builds
gave 4097, 4102 and Untrusted respectively. Foundation could not encode
its null handle singleton, so the descriptor control opens /dev/null.
The initial wrong-service case got 4099 when progress could arrive first.
Making a refusal the first response exposed the required signing error.

**Scope.** Linux formatting, strict protocol Clippy with page-abi and all
targets, source guard, documentation and diff checks passed. No workspace,
desktop, full signed study, unconfirmed-wait fault injection, development
identity, broker composition or public run. Integrate the session and
signed services separately. All activation gates remain closed.

## Interpreted page costs

**2026-12-22 · Revision 0.58-packets.4 · M4 · A03, R05–R09, V03, S02–S03 · Controlled renderer only**

[ADR 094](decisions/094-page-packets.md#renderer-capacity) selects 64 KiB
for v4 HTML. The 1 MiB packet, legacy versions, controlled broker, fuel,
memory, CPU and deadline limits stay in force. This increases renderer
capacity only. Public input remains disabled.

[Raw measurements and reproduction](../benchmarks/page-cost.md) cover
16, 64, 128, 256 and 512 KiB on Linux and an M3 Pro. Each platform
matched 34 reference replies with eight expected fuel stops. A 128 KiB
opening frame hid a failure when scrolling. The worst 64 KiB window
used 381,938,638 of 500 million fuel. On the Mac the 64 KiB maxima
were 0.314050 s CPU, 0.325009 s wall and 96.3 MiB peak RSS. The ordinary
ad hoc worker matched the native control on all three operations at
65,535 and 65,536 bytes and refused all three at 65,537 with no output.

The baseline failed even a one-row 16 KiB render. Retain the selector
index, byte scans, width and shape caches, row paint and guest allocator.
A separate paragraph path, new node hashing and reader API changes proved
unnecessary. Exclude the scratch native profiler, an unverified 128 KiB
default and a probe that would run past the fuel cutoff. The initial
ASCII shortcut exhausted fuel on the accented 64 KiB later window.
Caching pairs within mixed runs restored headroom. Two fixed fuel slices
again captured the same advancing partial fill, at 7,680 and 40,320
pixels on both machines. A variable-step probe could stop during memory
growth, so keep the [fixed check](decisions/071-paint-checkpoint.md).

Rust 1.88.0 release checks on both machines passed 172 engine tests,
four pinned WPT checks, 29 reader cases, 14 v4 protocol cases, five
isolator unit tests, six image admission cases, four interpreted page
and policy cases, two allocator tests and the C caller. Linux also
passed the debug engine and WPT suites and seven protocol unit tests.
The Linux isolation suite passed import and storage denials, cancellation,
recovery, controlled broker cases and complete pinned color replies.
Strict Clippy passed for native engine, protocol, isolator and module
targets with the ABI, measurement and checkpoint features and for the
wasm32 module. Formatting, 16 fixture and 13 WPT hashes, source guard,
documentation and diff checks passed. The C caller now runs in
`make check`. The Mac runs used a private
offscreen checkout and no signing account. No workspace, Swift, packaged
XPC, aggregate pressure or public run. Repeat signed cancellation, denial
and resource checks on the composed services before any activation.

## App reply validation

**2026-12-22 · Revision 0.58-packets.3 · M4 · A03, N01–N02, S02–S03 · Verified on Linux**

The [Pages.h test](verification/renderer.md#app-reply-validation) links the
native protocol archive and exercises all five functions from C. Rust owns
the decoded result until release, avoiding a caller pin on the original
buffer at the cost of the reader's pixel copy. [ADR 094](decisions/094-page-packets.md#app-ownership)
keeps policy, operation and sender ownership outside that view.

Rust 1.88.0 release and C11 checks passed for both discovery roles, frame,
typed failures, independent field mutations, all truncated prefixes and
ownership after input overwrite. Strict protocol Clippy with the feature,
formatting, source and documentation checks passed. The standalone archive
build requires `--lib` to select one target. No Swift, signed launch, Mac,
live or workspace run. Exercise the admission path in the packaged caller
separately. No gate or wire change.

## Inline style restrictions

**2026-12-22 · Revision 0.58-packets.2 · M4 · F04, A03, R05, S02–S03 · Verified offline**

[ADR 094](decisions/094-page-packets.md#inline-restrictions) binds the policy
byte to both discovery passes and each independent raster. Reject unknown
bits before parsing. Skip blocked declarations in the engine so the app
never rewrites HTML. The linked sheet stays subject to separate approval.
The unshipped v4 request layout changes at byte 40. Replies and v1–v3
keep their formats. HTML remains limited to 16 KiB.

[Linux release checks](verification/renderer.md#page-restrictions) with
Rust 1.88.0 passed 14 protocol cases, 33 CSS cases and the real Wasmi
guest test for all four masks. The first pixel control sampled an empty
body with no height. Giving the linked sheet a fixed height made its
background observable. Strict all-target engine, protocol and embedded
isolator Clippy, formatting, source and documentation checks passed.
No broker, signed Mac, live or workspace run. The next step is to carry
the trusted receipt through the coordinator. No activation change.

## General page packets

**2026-12-22 · Revision 0.58-packets.1 · M4 · A03, R08–R09, N01–N02, S01–S03 · In progress**

[ADR 094](decisions/094-page-packets.md) and the
[v4 contract](contracts/isolation.md#page-packets-v4) fix the wire format, the
launcher call and the Rust and C signatures before the code, so the coordinator
can build against them.

**Tall pages.** The [v4 reader and writer](../crates/protocol/src/page.rs)
and three new guest modes render any window of a page. Paint and hit regions
round in document rows and then subtract the offset. Eight uneven frames
across a page of half-pixel edges matched one 2,048 px frame in every pixel
and link. The first frame also matched v2 on the color page. Subtracting the
offset before rounding was the simpler choice but can move an edge by one
row between frames. v1–v3 keep their bytes and limits. Record coding moved
into shared modules, and one manifest now serves the fixture and page formats.

**Titles.** Each v4 frame carries the page title as at most 512 bytes of plain
text, so the shell never parses HTML for a tab label. The guest collapses
whitespace and drops control and bidirectional formatting characters. The
reader refuses a frame whose title contains any. A page without a title sends
an empty field and the shell chooses its own fallback.

## Page path contracts

**2026-12-22 · Revision 0.58 · M4 · A01–A03, B06–B09, N01–N05, S01–S03 · Plan**

[ADR 092](decisions/092-page-path.md) sets the roles, the coordinator and
both service contracts for taking an address to isolated pixels. Earlier
slices proved each part against sealed bytes. Fixing the seams first lets
the socket adapter, general renderer packets and tab state proceed in
parallel. The order of activation is explicit: the network entitlement is
the last change of M4. This revision also integrates [compact edges](#compact-computed-edges).
No runtime change of its own and no gate change.

## Compact computed edges

**2026-12-22 · Revision 0.56-compact-edges.1 · M6 · R05–R06, S03, V01–V03 · Partial**

The new size check failed at `3c506da` with 312 bytes. [ADR 091](decisions/091-compact-edges.md)
groups unit tags and preserves all f64 coefficients inline. This avoids
a pool and keeps dense calculations allocation-free within each value.
Rust callers now read four accessors. Image layout passes resolved sizes
directly to the shared block formatter. The 64-bit size check passed at
232 bytes and the fractional inheritance and clone control passed before
and after the change.

The [Linux probes and raw runs](../benchmarks/compact-edges.md) compared
literal, sparse and dense 100,000-node trees with both visible and hidden
content. Median paired peak RSS fell by 5,116–5,118 KiB on visible trees
and 10,204–10,232 KiB on hidden trees. The dense visible repeat saved
5,052 KiB. All 140 measured pairs reduced both post-style and peak RSS.
The dense layout timing changes were smaller than their dispersion.
A separate replay checked pair order, capacities, sizes and all 35 summaries.
All 12 inputs matched across builds in HTML, complete scenes and every
RGBA byte at 1024 and 320 × 1800. The existing probe also matched six
1024 × 480 frames and counts. Two renders per build per original case
passed the offline example checks and all 24 frame stage sums matched.

On x86-64 Linux with Rust 1.88.0 both locked offline profiles passed 168
engine library tests, four WPT tests and six serial benchmark checks each.
All 90 colors and 72 box observations matched, with no failures, skips,
unexpected passes, timeouts or crashes. The release wasm32 engine and
bounded renderer built. Engine Clippy with warnings denied, formatting,
source guard, 16 fixture and 13 WPT hashes passed.

No workspace, upstream harness, signed worker, Mac or live traffic run.
Check target allocation, fuel, cancellation and recovery with admitted
inputs before expansion. No limit or milestone change.

## Packaged recovery

**2026-12-22 · Revision 0.57 · M4 · A03, B13, N01–N02**

Stopping an active raster previously ended the only sequence its launcher
would accept. [ADR 088](decisions/088-active-stop.md#recovery-on-the-same-service)
now admits one fresh scan, but only after the launcher reaped the cancelled
child and the app received that receipt. Nothing restarts by itself. Each
side builds the second generation's packets from its own signed template,
so a late reply for the first document fails the byte comparison even
though both documents have the same body.

On arm64 macOS 27.2.1 `make packaged-test` passed. After an active Stop the
app opened the page again explicitly, matched operations 4–6 from three
new children under the same launcher process, drew the frame and returned
with Back. The four signing and reply mismatch controls still refused.
The result covers one recovery of one sealed page. Repeated recoveries,
arbitrary documents and the integrated suite are separate.

## Interrupted launcher pipes

**2026-12-22 · Revision 0.56 · M4 · A03, B13, S02–S03**

[ADR 088](decisions/088-active-stop.md#loss-of-the-only-writer) distinguishes
an explicit Stop from losing the only writer. A separate macOS test runs
the same C transfer and process owner with a synthetic caller. The caller
exits during an incomplete write, during an incomplete read, and after
the launcher's complete input transfer. The third case requires no output,
a confirmed reap and no remaining wait right for that child.

On arm64 macOS 27.2.1 the standalone control passed once and on five
further runs with warnings as errors and a macOS 14 deployment target.
No runtime or privilege changes. Signed XPC caller loss, guest progress
at cancellation and end-to-end recovery remain open. The integrated
suite for this revision is separate.

## Calculated style memory

**2026-12-22 · Revision 0.55-style-memory.1 · M6 · V03, S03, R05–R06 · Partial**

On the M3 Pro with macOS 27.2.1 and Rust 1.88.0, [ADR 089](decisions/089-style-memory.md)
confirmed an extra 80 bytes per computed style, even without calculations.
At 100,000 nodes the paired median peak RSS increase was 5,200 KiB,
then 5,192 KiB on repeat. Smaller cases varied in direction. The 50,001
styles explain 4,000,080 bytes of additional value storage. Process
peaks also include allocator effects and other live data.

The [procedure and raw reports](../benchmarks/style-memory.md) compare
`dc63148` with `5783bc7`. The example, fixtures, fonts, inflate and
Cargo inputs matched locally. Both private exports matched their SHA-256
manifests on Mac (403 and 412 files) and all 16 fixture checks. Each
fresh release child produced its own peak without inheriting prior
high-water marks. This loses steady-state timing. A separate probe kept output
capture out of the measurements. Color and three generated trees matched
across builds in HTML, every frame byte and reported counts. Both runs
used three excluded warm-up pairs and 20 alternating measured pairs per
case. Color dispersion and a high large-tree baseline peak prompted
the repeat.

All 368 children succeeded with 736 checked renders, zero failures,
timeouts, crashes or skips. Independent replay of both reports verified
order, raw frame sums, positive peaks and all 24 RSS summaries. Both
release examples passed six tests each. Eleven altered reports or probe
outputs were rejected in a local driver check. Shell syntax, probe
formatting, 120 documentation checks and staged whitespace passed.

No app launch, signed worker run, workspace tests, speed claim or gate
change. The largest document exceeds the worker input cap. Next measure
allocation and signed pressure within the existing limits before deciding
whether to store mixed edges separately.

## Active packaged stop

**2026-12-22 · Revision 0.55 · M4 · A03, B13, S02–S03**

[ADR 088](decisions/088-active-stop.md) adds a private cancellation pipe
and one deadline per exchange. The existing cancellation checks hold
completed replies. The new case requests Stop between sending the last
request and receiving any frame. It requires an explicit termination
receipt from the child owner. No change to entitlements or public gates.

On arm64 macOS 27.2.1 `make packaged-test` passed, including the new
lifetime and deadline controls, all four original mismatches and all tab
cases. Five further independent active stops each matched two scans,
retired the job and confirmed termination without delivering a raster.
Swift type checking, shell syntax, whitespace and 116 documentation checks
passed. The notice identifies sent input only. It cannot identify the
guest's execution stage. Abrupt caller exit and shared service recovery
remain separate checks.

The previous tree `dc63148` passed 494 Linux and 533 Mac Rust tests with
full signed verification. The new active case awaits the integrated run.

## Controlled broker stop

**2026-12-22 · Revision 0.54-broker-stop.1 · M4 · A03, F03, N01–N02, S02–S03 · Partial N3**

On `dc63148` the new nonzero exit control failed because the broker
discarded the status. [ADR 087](decisions/087-broker-stop.md) keeps the
wait right and nonblocking parent pipes on one off-main Rust owner.
A scoped join depended on the peer releasing both ends. Polling now
costs periodic wakes while blocked. Stop and expiry retire the generation
even on cleanup failure. A separate bounded wait preserves the failure
cause and keeps unconfirmed capacity reserved, including after client
drop. Quarantine can reduce capacity for the rest of the pool lifetime.

The [blocked pipe tests](verification/network.md#controlled-broker-stop)
covered both directions with each cause, a failed wait, late output,
stale followups and explicit cleanup. The initial parallel Linux run
saw would-block instead of immediate EOF. An isolated trace showed both
closes, EOF and broken pipe. Exclude the transient pre-exec inheritance
window of sibling test launches with a test-only lock. Keep the exact
EOF and broken pipe assertions. The real acknowledged stop, buffered
success, deadline boundaries, interrupted and lost waits, abnormal status,
reservation turnover and descriptor guards passed.

On x86_64 Linux and arm64 macOS 27.2.1 with Rust 1.88.0, locked offline
`cargo test -p broker` passed 28 library and 18 driver tests plus the
harness-free example in debug and release on each OS. No skips. Strict
all-target broker Clippy passed in both profiles on each OS. Linux release
`strace` of the example recorded 17 empty-environment child execs, 17
descriptor range closures, 17 matching terminal waits with WNOHANG
(14 SIGKILL, three zero exits) and zero network calls. The split between
exit and signal depends on scheduling. Formatting, documentation links,
the single-engine guard and staged whitespace passed.

No full workspace, signed XPC or production checks here. A persistent
OS cleanup failure can outlast the final owner. Synchronous spawn can
delay return. Verify signed caller loss during work, shared client expiry,
cleanup reporting and same-service recovery separately. No live input,
new permissions, dependency change or gate change.

## Signed renderer tab delivery

**2026-12-22 · Revision 0.54 · M4 · B5, N01–N02, S02**

The optional [packaged reader](decisions/083-packaged-renderer.md#delivering-the-raster-to-its-tab)
now exercises an offscreen tab through the ordinary queue. The previous
signed diagnostic ended after comparing replies. Reusing the queue puts
the actual Rust ticket check between the isolated image and the displayed
scene. The original app route and chrome are unchanged.

On arm64 macOS 27.2.1 `make packaged-test` passed. The positive run
matched the two scans and the complete raster, committed in the background,
drew the checked image twice and released it on Back. The guide loaded in
a sibling. Stop and retained close each rejected all late pixels after
three verified replies. Altering one expected pixel kept the old document
with a loading error. The four original signing and reply controls passed.
Reviewed top and bottom captures against the [earlier width-fit choice](progress/2026-12-22-presentation.md#signed-reader-presentation).
The title, swatches, fallback text and full return link were visible.
The result is limited to the fixed page. Active cancellation, production
identity, real navigation and the full suite remain separate.

At `e610ba1`, Linux passed 494 Rust tests and Mac passed 533. The signed
MDN case, descriptor controls and packaged renderer all passed. No live
traffic, new entitlements or distribution.

## Signed launch review

**2026-12-22 · Revision 0.53-launch-review.1 · M4 · A03, S01–S04 · Blocked**

[ADR 086](decisions/086-production-launch.md) traces the packaged renderer
and controlled broker at `e610ba1`. A signer requirement can break the
app and service hash cycle at the cost of trusting that signer across
builds. The current UUID pairs builds only. Path-based launch integrity
and cancellation during an active exchange remain unproved. Next, test
caller loss and confirmed child cleanup offline under one deadline.

Static review only. All 11 cited Apple pages returned HTTP 200 and were
reviewed for the relevant APIs and signing guidance. On Linux,
`python3 tests/documentation.py` validated 115 documents. Staged whitespace
checks passed. No builds, Mac runs, signing, permission changes, public
requests by the browser or gate changes.

## MDN event delegation

**2026-12-22 · Revision 0.53-mdn-interaction.1 · M5 · J1, J01–J02, R03, R05, R08, S04**

The [compiled case](verification/script.md#mdn-event-delegation) runs MDN's
unchanged 1,257-byte Useful event target example. The HTML and shared
CC0 license matched the [upstream blobs](decisions/084-mdn-delegation.md#source-review).
This older revision has a self-contained example. The video example would
need media APIs. The initial run returned script status 3 on the tag-only
binding. The first RGB check also rejected spaces after commas. Accept
spaces around decimal channels while rejecting extra declarations.
The driver fixes nine random samples to make extra calls observable and
replay colors without changing the page listener.

Capture and target stops preserved the second listener in each group
and suppressed the delegated edit. Non-bubbling dispatch also left the
frame clean. A bubble stop suppressed the body listener after the edit.
With default prevention, dispatch returned false and the first tile
still repainted. All six 320×1616 frames matched independent expectations
in all 2,068,480 RGBA bytes each. Floats remain unsupported, so this tests
vertical tiles. The old owner expired and a stale edit failed without
repaint. A fresh last-tile click used only the new listener and samples.
No fixture reads, submissions or pending timers.

With Rust 1.88.0, the [Linux debug and signed Mac release suites](verification/script.md#m5-script-experiments)
each passed all 47 supervised cases without skips or unexpected exits.
Both MDN cases exited silently. On x86_64 Linux the
[filtered syscall summaries](verification/script.md#offline-request-observation)
each recorded one execve and nothing else. On arm64 macOS 27.2.1, 351
transferred files matched SHA-256 checks before building. Strict ad hoc
signature verification, App Sandbox alone, only libSystem linked directly
and all six synthetic denials passed. Five fixture hashes, strict script
Clippy, package formatting, the source guard, 115 documents and staged
whitespace checks passed.

This checks compiled inputs only. No workspace run, Mac syscall trace,
reader integration or public scripting. Keep M5 open for isolated input
and late-frame checks. No changes to runtime limits, scheduling or grants.

## Calculated box edges

**2026-12-22 · Revision 0.53-calc-edges.1 · M6 · X1, V01–V02, R05–R06 · Partial**

The original 146 observations passed at `e610ba1`. Enabling the remaining
box calls first failed at margin-computed line 30, where the parser dropped
`calc(0.5em + 10px)`. Five synthetic cases also exposed missing sums and
their effects on reflow and inline hit regions. [ADR 085](decisions/085-calculated-edges.md)
keeps fixed coefficients instead of retaining an expression tree. This lets
one style map cross the padding minimum on resize. Computed styles cost
80 more bytes each on this Linux build. The style pass uses the CSS half-em
fallback for ex. Only flat addition and subtraction on edges are supported.

The [offline selection](../tests/wpt/README.md#margin-and-padding-selection)
now includes 12 more calculations and four plain percentage cases. Nine
explicit pixel references use normal-flow blocks so all sides are observable
without CSSOM or absolute positioning. Other calls retain pre-layout checks.
On x86-64 Linux with Rust 1.88.0, debug and release each matched all 90 colors
and all 72 box calls (21 computed, 26 valid, eight shorthand, 17 invalid).
No expected or unexpected failures, unexpected passes, skips, timeouts or
crashes. The parser admitted 55 single declarations and rejected 17.
Changing two pixel expectations, one percentage expectation and one invalid
input in disposable copies produced exactly four mismatches.

Locked offline engine runs in each profile passed 166 library tests
(including 31 CSS and 23 styled), four WPT tests and six serial
[benchmark checks](verification/rendering.md#offline-rendering-baseline).
The release engine built for wasm32-unknown-unknown. A temporary Linux
comparison against `e610ba1` used the offline example's color fixture,
pinned painter and scale one. Display items, runs, links and all RGBA bytes
matched at 320 × 1800 (2,304,000 bytes) and 1024 × 1800 (7,372,800 bytes).
Strict all-target engine Clippy, formatting, the source guard, 13 WPT and
16 fixture hashes, documentation and staged whitespace checks passed.

No workspace, Mac, interpreted worker, upstream harness or performance
timing run. Repeat integrated resource checks before expanding support.
M4 and M5 remain prerequisites for M6. No gate change.

## Packaged renderer

**2026-12-22 · Revision 0.53 · M4 · A03, S01–S03**

The [packaged check](verification/renderer.md#packaged-renderer) runs the
standard interpreter in the browser's optional signed build. The launcher
shares spawn and receipt code with the earlier study. A dedicated Swift
cache under the physical checkout path avoids aliasing through /tmp.
The service could not inspect the outer executable. [ADR 083](decisions/083-packaged-renderer.md)
retains the signed build attribute for offline use only.

On arm64 macOS 27.2.1 and Rust 1.88, three distinct children matched
45, 83 and 7,373,277 bytes in 121.727, 14.769 and 219.647 ms respectively,
including startup on the first operation. These are single observations.
The client, launcher, tool and altered interior pixel controls all failed
as expected. The original launcher study also passed its access checks,
interruption during paint and explicit recovery. Formatting, the source
guard and shell syntax checks passed. The app still has no public input.
Production identity, normal tab delivery and full integration remain open.

The preceding integrated tree `cd0042e` passed 491 Linux and 530 Mac
Rust tests. The signed worker passed the new form and timer cases. The
isolated process driver passed all six omissions, three terminal failures
and the exact recovery comparison on the Mac.

## Controlled broker descriptors

**2026-12-22 · Revision 0.52-broker-stdio.1 · M4 · A03, S01–S03 · Partial S1**

On `cd0042e` with the [new controls](verification/network.md#controlled-broker-descriptors),
Rust 1.88.0's original launcher retained an inheritable writer. Closing
the parent writer after HTML yielded `WouldBlock` on Linux and macOS.
The standalone signed study refused operation one with status zero.
[ADR 082](decisions/082-broker-stdio.md) uses public spawn actions to
exclude unrelated descriptors without racing a parent-side scan. It adds
explicit child wait ownership and reuses locked libc 0.2.192. The Linux
runner now needs glibc 2.34+. No new package, grant or wire change.

On x86_64 Linux with glibc 2.39 and arm64 macOS 27.2.1, locked offline
`cargo test -p broker` passed 20 library and 18 driver tests plus the
harness-free example in debug and release. No skips. Strict all-target
broker Clippy passed in both profiles on both machines. The marker gave
one byte, then would-block before launch and immediate EOF after closing
the writer. The same child served CSS. Tests checked the empty environment,
root directory, FIFO streams and write-only null stderr, rejection of a
NUL path, cancellation during a blocked read and confirmed reap.
Linux release `strace` recorded 17 child execs with empty environments,
34 pipe duplications, 17 null opens, 17 changes to `/`, 17 closures
from descriptor three upward and zero network calls. Normal dependencies
exclude the reference server and the release library excludes sockets.rs.

On the Mac, `sh tests/broker-study/run.sh` passed five checksums, two
bridge tests, signatures and entitlements, the writer check, all 32
serials, refusal at 33 and three identity mismatches. The same generation
returned exact HTML, CSS and all three images. Service and child each
denied six operations after positive controls. No extra connections or
file changes. Package formatting, the source guard, 16 fixture checksums,
112 documents and staged whitespace checks passed.

The marker covers the controlled broker only. No full workspace, combined
page, production identity, atomic validation, descendant or public loading
checks here. Keep [M4](gates.md#m4--static-browsing) open.

## Offline MDN page

**2026-12-22 · Revision 0.52-offline-pages.1 · M5 · J1, J01–J02, R03, S04**

The compiled worker ran the complete 1,057-byte MDN Learning Area
[Prevent default example](decisions/080-offline-page.md#source-review),
including its unchanged inline JavaScript. Both upstream files matched
the pinned Git blobs. The first run returned script status 3 without
`querySelector`. A regular expression in the binding also broke the
authored interaction case in this restricted VM. Validate tag names
in Rust to keep the same VM features. A document walk per lookup
preserves tree order without maintaining another index.

The [case](verification/script.md#mdn-prevent-default) painted both
labels, left a complete synthetic form alone and cancelled with
“You need to fill in both names!” for either missing field. On reopening
the same bytes, the old DOM owner expired and its paragraph handle
returned `Stale` without dirtying the new page. All four frames matched
independently authored static markup in text runs and all 256,000 RGBA
bytes each. The taller viewport includes the warning. The reference
shares the software renderer. No fixture reads or submissions occurred.

With Rust 1.88.0, the [Linux debug and signed Mac release suites](verification/script.md#m5-script-experiments)
each passed all 46 supervised cases, including the original limits and
mid-timer cancellation. No skips or unexpected exits. Linux x86_64
[filtered tracing](verification/script.md#offline-request-observation)
of the MDN case counted only one execve. On arm64 macOS 27.2.1 the
ad hoc signature verified with only App Sandbox, only libSystem linked
directly and all six synthetic access probes denied. The four fixture
hashes, targeted strict Clippy, formatting, single-engine guard,
112 document checks and staged whitespace check passed.
The Linux run provides no OS sandbox evidence. Full workspace checks,
native navigation with late frames and public scripting remain separate.
No reader, permissions or distribution change.

## Offline margin and padding vectors

**2026-12-22 · Revision 0.52-more-standards.1 · M6 · X1, V01–V02, R05–R06 · Partial**

The [box selection](../tests/wpt/README.md#margin-and-padding-selection)
adds 56 of 72 calls from eight files at the existing WPT revision
`b8217f317aaa5186cfff734334c4620f574481ce`. Each file matched its upstream
Git blob ID. Following [ADR 027](decisions/027-offline-wpt.md), use the
literal calls and named side expectations in fresh documents. Keeping
the checks before layout preserves percentages and avoids simulating
CSSOM. That excludes four resolved-percentage cases. Twelve more positive
calls require unsupported `calc()`. All invalid calls remain in scope.

On Linux x86_64 with Rust 1.88.0, the [offline runs](verification/rendering.md#offline-margin-and-padding-vectors)
in debug and release each matched 12 computed, 19 valid, eight shorthand
and 17 invalid box cases, plus the unchanged 90 color cases. Zero expected
or unexpected failures, unexpected passes, skips, crashes or timeouts.
All 27 CSS unit tests passed. Checking the parser separately confirmed
39 single declarations and 17 rejections before the cascade. In disposable
copies, changing a shorthand reference and making an invalid padding
positive produced exactly two failures. An extra call stopped selection.

All 13 hashes, strict engine test Clippy, engine formatting, the single-engine
guard and documentation checks passed. No runtime code or gate changed.
No workspace, Mac, JS harness or live run. Revisit the exclusions with
calculation and resolved-value support. M6 still requires M4 and M5.

## Script task costs

**2026-12-22 · Revision 0.52 · M5 · J02–J03, S03**

Linux workspace checks on `6aa0b93` hit the real 100 ms task deadline
in `form-bounds` and, with serial execution, `timers`. One of seven
standalone debug form runs also timed out. Keep that deadline, the
two-second process watchdog and both admission checks unchanged.
[Timer dispatch](decisions/034-job-admission.md#timer-dispatch) no longer
shifts the queue on each tick. Form encoding borrows unchanged text and
strips CR and LF in place on owned edits. This trades two cheap byte
searches for fewer allocations on ordinary inputs.

Temporary Linux debug builds with timing counters alternated old and new
code for ten pairs per case. Median process time for 1,000 equal timers
was 152.3 and 35.7 ms. Median total time reading values in the form
boundary task was 2,932 and 3.5 µs. These counters ran outside the normal
worker. Process time spans multiple tasks. Shared-host variability and
instrumentation preclude a general speed claim or a guarantee against
scheduler delays. The normal worker emits no timing or form contents.

The [debug worker suite](verification/script.md#m5-script-experiments)
passed both new cases, the queue boundaries, form limits, interruption
checks and replacement. In a separate Node 24 comparison, 64 seeded
timer traces matched the previous callback order and slot counts across
mixed delays, cancellations and nested registration. Targeted strict
Clippy, rustfmt and 111 document checks passed. Full workspace, release
and signed Mac checks remain separate. No browser integration or public
scripting change.

## Partial resource delivery

**2026-12-22 · Revision 0.51 · M4 · N3, F03–F04, S02**

The isolated driver first stopped on `Policy` when a sheet returned GIF
bytes. It now [matches the next pipe exchange](decisions/060-document-receipts.md#recoverable-replies)
before accepting even a bodyless subresource failure. It keeps valid
resources, skips the refused ones and discards the entire assembly if
the reply cannot be matched. The fixture broker remains offline and the
signed XPC client retains its fixed sequence.

On Linux with Rust 1.88, `sh tests/isolated.sh` passed all six image
admission cases and five paint checks. The [partial fixture](verification/network.md#document-receipt-binding)
kept the valid CSS and PNG across six omissions. Its 307,200 RGBA bytes
and hit regions matched an independently assembled packet in the same
interpreter. A timeout, cancellation and malformed HTTP each retired
their document and rejected a later fetch. One denied reference and
63 misses spent the full attempt budget. The next request returned
`Limit` and a follow-up returned `Stale`. A repeat under Linux
`strace -f -e trace=%network` showed no network calls. Targeted Clippy,
formatting, 111 documents and whitespace checks passed. Full workspace,
Mac, desktop display and real transport checks remain separate.

## Budget failures in broker replies

**2026-12-22 · Revision 0.50 · M4 · N3, F03, S03**

The [broker tests](verification/network.md#decoded-body-budgets) first
reported `Protocol` for an encoded limit and for a real DEFLATE body
that expanded one byte beyond 16 MiB. HTTP ceilings now use the existing
[limit reply](decisions/047-broker-receipts.md#wire-v2). Decoder cancellation
uses its own terminal reply. Neither exposes payload or diagnostics.
The two tests passed on Linux in debug and release. The decoded prefix
stayed charged, the image ticket retired, the reply was exactly 32 bytes
and the next queued request remained unread. The test shares the original
decoder fixture and uses in-memory IPC. No live input or gate change.

In the first workspace run, the unrelated QuickJS `timers-below` case
hit the 100 ms wall deadline. The focused script suite passed immediately
afterward with unchanged limits. The cause of the deadline miss is unknown.
With two Cargo build jobs, `make check` passed 491 Linux Rust tests and
five coordinator cases. The combined tree with the [redirect checks](#redirect-peer-checks)
passed the same Linux suite, 37 optimized broker tests and the controlled
example. Mac verification of the combined tree remains separate.

## Redirect peer checks

**2026-12-22 · Revision 0.49-recheck-hops.1 · M4 · F01–F03, N03–N05 · Partial N2**

The [controlled example](verification/network.md#redirect-peer-checks)
now drives three redirect scenarios through `Tab::navigate`. Each second
hop used a fresh ticket and DNS pair. A valid pair changed the sole pin
from `93.184.216.34:443` to `93.184.216.35:443`. Both TLS peers received
`fixture.test` SNI and the exact GET with that Host. Adding loopback AAAA
prevented a second connection. Reporting the old peer on the new stream
caused zero writes and immediate stream disposal. Neither refusal retried.
Both returned `Policy`, rejected a fetch and a replacement using the spent
generation, then delivered the exact color page and canonical final URL
on explicit fresh navigation.

Keep the distinct DNS and peer errors and traffic assertions inside the
child. Adding diagnostic fields would change the [v2 protocol](decisions/047-broker-receipts.md).
A failed assertion breaks the pipe, so the host can detect failure but
cannot diagnose the specific child assertion. Before adding the fixtures,
the first mixed case failed as expected with `Denied` for an unknown path.

On `f164a6f` with this revision, x86_64 Linux and Rust 1.88.0,
`cargo test --locked --offline -p broker` passed 17 library tests, 18
driver tests and the harness-free example in both debug and release.
None ignored or filtered. Strict all-target broker Clippy passed in both
profiles. Package formatting, the source guard, 16 fixture checksums,
validation of 111 documents and staged whitespace review passed.
Normal dependencies exclude the reference server. The release library
excludes the socket adapter. Linux `strace` saw zero network calls in the debug test binaries
and release example, no fixture or profile opens in the example and
exactly one child for each of tab 9's four generations.

No production changes, new authority or gate changes. No workspace,
Mac, signed shell, actual DNS or socket tests. Repeat on the isolated
target path under the [remaining M4 checks](gates.md#m4--static-browsing).

## Signed scene stability

**2026-12-22 · Revision 0.49 · M2 · B5, B13, A03**

The signed page test on `e5bfcc4` failed after operation 36. Forcing layout
during loading reproduced the race. Removing the loading line expanded
the viewport from 529 to 555 points. The bottom scroll limit moved from
664.7012 to 638.7012 points after the test had recorded its baseline.

The [recovery check](verification/shell.md#signed-tab-recovery) now lays out
the loading state and requires the original viewport height before focusing
and scrolling. A fixed delay would still depend on AppKit scheduling.
Separate diagnostics keep exact scroll, frame, geometry and history checks.
The focused signed Mac run passed all five operations, including explicit
recovery. Linux `make check` passed 489 Rust tests and five coordinator
cases. This changes the test only. Full `make verify` on the development
Mac passed at `f164a6f` with 528 Rust tests, native history controls,
all five signed tab operations and both pressure scenarios.

## Reader quick start

**2026-12-22 · Revision 0.48 · M2 · B01–B10, P04**

The [quick start](../README.md) now groups keyboard commands and explains
which records an individual deletion affects. The Library and test guides
retain the full keyboard workflow. On the merged reader and concurrent
study tree `b43df68`, 489 Linux Rust tests and five coordinator cases
passed. The combined Mac suite remains a separate check.

## Concurrent signed pages

**2026-12-22 · Revision 0.45-load-pressure.1 · M4 · A03, S03, V03 · Partial S3**

The [paired study](verification/network.md#concurrent-signed-pages)
on `243cdf9` with these changes uses separate signed clients to keep
one document per service. [ADR 077](decisions/077-page-pressure.md)
uses a pipe barrier in place of a timed delay. Separate sealed UUIDs cost
a second signed tool build but preserve independent marker ownership
under the original sandbox identities. Both clients must finish their
two discovery scans and first five deliveries before either proceeds.
The next exchange on each original pipe proves the controlled workers
overlapped. No broker admission, viewer, permission or gate change.

An initial Mac run passed both pairs. Two subsequent negative tests
exposed acceptance of underscores in decimal fields and mutation of
the caller's PID set. Require ASCII digits and check each pair against
a private set. Also reject a late 404 after the cancellation, and require
one explicit completion from the coordinator to pass the outer driver.

On arm64 macOS 27.2.1 (26B131), Rust 1.88.0 and Swift 6.4.2, the final
optimized ad hoc build in a private temporary checkout matched 478 input
hashes. `python3 tests/launch-study/check.py --pressure` passed both
five-second pairs. Each barrier saw ten distinct host, service and
completed scan PIDs. Three fresh rasters matched the signed frames.
The fourth client returned the injected read cancellation with no bytes,
rejected the late 404 and exited before its sibling resumed and finished.
Both launchers refused early and repeated reports. All three signing
mismatches, five isolator tests, four adapter tests, resource boundaries,
bounded pipes and external access checks passed.

| Final run | CPU µs | RSS peaks B | Sampled heap B | Bulk B | Host buffers B |
| --- | ---: | ---: | ---: | ---: | ---: |
| Pair 1 first | 315,714 | 128,286,720 | 34,336,432 | 14,772,066 | 29,537,668 |
| Pair 1 second | 309,363 | 127,975,424 | 34,339,328 | 14,772,066 | 29,537,668 |
| Pair 1 sum | 625,077 | 256,262,144 | 68,675,760 | 29,544,132 | 59,075,336 |
| Pair 2 survivor | 306,912 | 128,008,192 | 34,341,824 | 14,772,066 | 29,537,668 |
| Pair 2 cancelled | 85,079 | 60,506,112 | 1,108,544 | 17,238 | 33,185 |
| Pair 2 sum | 391,991 | 188,514,304 | 35,450,368 | 14,789,304 | 29,570,853 |

The serial `make page-test` and `make launcher-test` each passed with
32 distinct measured children, paint stop and recovery, external access
checks and signing controls. The serial page retained 14,772,066 bulk
and 29,537,668 host bytes and passed signed tab recovery. Five
[coordinator checks](../tests/page-study/pressure/test_pair.py) passed
on macOS and Linux. Linux also passed the source guard, 16 fixture
hashes, shell syntax, 109 document checks and staged whitespace review.
Rechecked the 478 inputs and removed the Mac checkout including its
543 MiB build cache. No full workspace or distribution run.

These are single observations ending at copy or retirement. Keep worker
CPU, deadline, memory and message controls in force. Per-page verdicts
and sums come after the work. Peak sums include different instants and
potentially shared pages. Concurrent raster execution, shared-shell tabs,
child heap peaks, graphics costs, sustained pressure, live aggregate
enforcement and visible recovery remain open. No live delivery or gate
change.

## Remove one history entry

Integration with the retry controls keeps both fields in the v3 native
frame. The ordinary close path now retires a failed destination even when
there was no retry action. This prevents a retained closed reader from
showing an earlier failure that was never part of committed history.
All 86 browser tests with navigation probes passed on Linux.

**2026-12-22 · Revision 0.45-history-removal.1 · M2 partial · B03, B10, D01, P04**

On top of `243cdf9`, a current ordinary visit and its saved copies share
one v1 snapshot replacement. Action 13 initially returned Invalid for a
valid but absent visit. With the new edit it returns Missing. Rust 1.88.0
on Linux x86_64 passed all 19 profile tests (63 filtered), including
private denial, malformed keys, stale saves, duplicate pruning, order on
reopen, recording off, interrupted replacement and uncertain sync.

[ADR 076](decisions/076-history-removal.md) records the tradeoffs.
The closed reader has the only authoritative Back and Forward stacks.
The query now requires a live reader and current frame generation. The
combined profile, history and bridge filter passed 30 tests (54 filtered),
including the branch that no longer contains the removed key.

The first native regression reopened the selected page before the worker
returned. Blocking matching closes, reopens and visits during removal
fixed that race. The debug self-test then passed, including precommit
stale refusal, uncertain sync and full clear.

**D01.** Applied the frontend UI engineering and Blob designs guidance to
two internal local HTML mockups. Compared Chrome’s installed History
strings for selected items and “Remove from history” with AppKit's
NSButton destructive action and NSAlert cancel and key equivalents.
With three possible keys, an inline Remove… beside Open keeps its target
visible without a selection column and separate toolbar. Keep two actions
on one line at 440 pt and stack the three bookmark actions as before.
Review one full key and its effect in a 196 pt confirmation. A single
filtered hit supports ⇧⌘R. Use ⌘Return to confirm so plain Return in
search cannot delete. Esc cancels. No M7 redesign.

The first control test lacked a keyboard route to History. Added ⌘2 in
the Library. A second search issued during stale refresh raced the
control test's read barrier. Now fence the existing refresh directly.
The first stale prompt still looked actionable. Disabled its button
and kept a separate refusal check for delayed actions. Reviewed all
16 corrected [native captures](verification/shell.md#native-library)
across list, confirmation, stale prompt and no matches at 440 and 520 pt,
light and dark. Full keys, controls and consequences fit the inline mockup.

**Evidence.** In a private temporary copy on arm64 macOS 27.2.1,
Swift 6.4.2 and Rust 1.88.0, the offline debug `make native-test` passed.
The selective checks exercised current, Back, Forward, discarded branch,
active tab, a separate Library, competing and uncertain writes, and
matching versus unrelated activity during deletion. Synthetic AppKit
events covered the keyboard route and native control dispatch, including
multiple hits, plain Return and pointer confirmation. A regression check
found a canceled button could confirm a later intent. Binding the action
to the existing review ID rejects detached controls and a dismissed
sheet can no longer remove a visit. All 379 build inputs matched the
final manifest. The Mac passed the same 30 Rust tests (54 filtered).
The 16 final review images matched the reviewed versions byte for byte.
Linux also passed browser rustfmt, strict Clippy, the single-engine
guard, 16 fixture hashes, validation of 109 documents and the
staged whitespace check.

No storage schema, capture default, entitlement or gate changed.
No desktop focus, physical input, VoiceOver, signed host, optimized
build, full workspace or personal profile run. Keep B3, P2 and M2 open.

## Reader action controls

**2026-12-22 · Revision 0.42-actions-shell.1 · M2 partial · B3–B4, B11–B12, D01, N01–N02, S01**

The [dedicated shell](decisions/075-actions-shell.md) uses real reader
tabs, address submission and page delivery with the existing Rust action
model. A direct selector initially confirmed a handoff without a control
click. The shell now consumes a single synthetic input inside the current
button's AppKit dispatch. The original standalone tests retain deliberate
injection for policy checks. Both targets keep fixed inputs and in-memory
effects outside the app and signed host.

**D01.** Reviewed Chrome's Notifications and Automatic Downloads settings
and the macOS SDK's NSAlert message, consequence and button hierarchy.
Applied the frontend and Blob designs guidance to two local HTML mockups.
A bottom panel separated the origin from the address. Chose the existing
decision panel below the toolbar, reserving 168 points of page height.
First captures showed the panel painting over tabs and address. Clipped
its drawing and verified the composited pixel check failed without the
clip. Reviewed all 20 corrected images across five states at 440 and 940
points in light and dark. The narrow address truncates in the middle.
The prompt retains the full origin, mode, choices and room for the page.

**Evidence.** In a private temporary copy of the relevant sources and
fixtures from `5260986` with these changes, arm64 macOS 27.2.1, Swift
6.4.2 and Rust 1.88.0 passed [both targets](verification/shell.md#reader-action-controls)
with `make actions-shell-test fixture-actions-test`. Both reported B3 and B4.
Direct calls and late approvals failed. Selection, tab close, provisional
navigation, reload, stop, denial, private transitions and window close
revoked intent. An edited draft left the fragment-free origin intact.
One sample delivered once. Cancellation and reload each discarded a
three-byte stage. A six-byte retry survived a case-only collision.
Final private close permitted the same name in a fresh private window.
`nm -gU` found reader and adapter entry points in the test executable
and neither adapter symbol in the debug browser archive. Linux standalone
rustfmt and strict Clippy, the source guard, all 16 fixture hashes,
validation of 107 documents and staged whitespace checks passed.

**Open.** Synthetic clicks and key windows do not establish physical
input, desktop focus or VoiceOver. One window per mode and one fixture
origin only. No live transfer, OS quarantine, external launch, personal
data, full workspace or signed host run. B3, B4 and M2 remain open.

## Signed tab recovery

**2026-12-22 · Revision 0.42-tab-recovery.1 · M2 · B5, B13, A01–A03, N01–N02**

On top of `5260986`, the [combined test](verification/shell.md#signed-tab-recovery)
now requires an offscreen ReaderWindow to consume the isolated color raster
for its own reload. The earlier client passed its controls but failed the
new completion check. The first build flagged main-actor access to a
constant fixture address. Only the immutable string moved outside actor
isolation. [ADR 074](decisions/074-tab-recovery.md) keeps trusted
scene preparation and history in the reader. Reusing the fixed render
request costs a second layout but avoids an alternate history model or
any public input. Successful renderers already exit, so the interruption
targets their idle launcher. A separately pinned spare avoids waiting
for same-identity relaunch. No production UI, entitlements or gates changed.

In a private temporary checkout on arm64 macOS 27.2.1 (26B131), Rust 1.88.0
and Swift 6.4.2, `make page-test launcher-test` passed after checking 73
source hashes. Each CSV had 32 distinct children. Both runs passed the five
isolator tests, bounded pipe, progress, access, paint stop and recovery
checks and all three signing refusals. The combined run passed four adapter
tests, page resource boundaries and six broker deliveries with three renderer
replies. Counted bulk and host bytes were 14,772,066 and 29,537,668.
The existing captures showed the color heading and full return link.

Five additional children ran outside those totals. Operation 34's stopped
success could not replace 35. At 36 the launcher reaped exit 73 with empty
output. Explicit Reload delivered 37. XPC reported that frame owner's
interruption. Only another Reload started the new launcher and child 38.
Each operation fit five seconds. Both losses preserved the exact drawn
image, a 1,024 × 400 point capture, scroll, focus, links, text, bounds
and both history directions. Sibling navigation and input succeeded.
Both replacements drew fresh images. Late results and an old interruption
were silent. Forward and Back traversed guide, color and index exactly.

Linux checks covered the single-engine guard, 16 fixture hashes, Rust format
for the worker, shell syntax, documentation links and staged whitespace.
No full workspace run or repeat of [unclean relaunch](verification/shell.md#signed-fixture-loss-and-recovery).
Production recovery, same-identity restart, actual app isolation and the
other [M2 checks](gates.md#m2--shell-and-privacy) remain open.

## Reopen shortcuts after clear

**2026-12-22 · Revision 0.42 · M2 · B03, P01–P04**

Extended the [native check](../crates/platform-macos/ReopenChecks.swift)
to enable recording and Saved Tabs in a temporary Library. Both ordinary
windows closed a guide visit. Clear queued behind a save, preserved the
bookmark and removed visits, saved tabs and both guide reopen entries.
AppKit declined to reopen either guide. A fresh close and ⇧⌘T worked
in both windows. The arm64 macOS 27.2.1 debug self-test passed with
offscreen key-window routing and no personal input or records.

## Shell evidence review

**2026-12-22 · Revision 0.39-shell-gates.1 · M2 open · B1–B5, P1–P2, S1 host**

Compared `0f30be3` with `e3d33ea`. The [review](m2-readiness.md)
found no other app-owned browsing log or restore store. It identified
two implementation gaps. The later [pending line](#provisional-addresses)
and [reopen changes](#clear-recently-closed-tabs) address both. See the [remaining checks](gates.md#m2--shell-and-privacy).
No runtime or gate change.

Reused signed fixture results and reviewed their callers instead of
rerunning unrelated worker studies. This cannot verify desktop behavior
or the ordinary signed identity. On x86_64 Linux with Rust 1.88.0 the
[focused runs](m2-readiness.md#focused-m2-runs) passed 79/79 browser tests
(45 reader, bridge, entry, history and site, 18 actions, 16 profile),
none ignored or filtered. The three restart cases passed under `strace`
(76 filtered). Observed exits 77 and 78, 18 exclusive stage creations,
17 renames, 38 sync calls including the expected pipe error and zero
network calls. The single-engine guard, 16 fixture checksums, validation
of 106 documents, shell syntax and staged whitespace checks passed. All
eight M2 rows remain present and the verification tables are unchanged.
No Mac run, migration, power loss, full workspace or personal data.

## QuickJS timing

**2026-12-22 · Revision 0.39 · M5 · J02, S03 · Test reliability**

On Linux `make check` at `7f2d345` failed the async-mixed case with
deadline code 10 instead of job refusal 13. Isolated runs did not reproduce
it. Sharing a CPU reproduced it on the unchanged binary. The original
run has no scheduling trace, so its exact interruption is unknown.

[Development builds](../Cargo.toml) now optimize just rquickjs-sys,
which compiles the interpreter. This costs extra time on the first build.
Rust checks, release settings, the 100 ms wall deadline and every expected
worker exit stay unchanged. A longer timeout or accepting either code
would obscure whether the queue limit actually fired.

The [diagnostic](verification/script.md#development-timing) ran three
groups of 20 workers per case on one Linux CPU. The previous binary
timed out 29/60 times on async-mixed and 31/60 on async-at. The tuned
binary returned 60/60 job refusals and 60/60 successes respectively.
A second comparison after applying the manifest change reproduced 12
and 26 timeouts on the old binary and zero on the new one. The normal
worker suite and all 482 Linux checks passed. Host suspension can still
exhaust a deadline. No script permissions changed.

## Provisional addresses

**2026-12-22 · Revision 0.41 · M2 · B2, B06–B09, D01, N01–N02**

The native label below the address field now shows the pending fixture
destination on a neutral background. Only the committed address or the
active draft belongs in the field. Drop query and fragment text before
displaying a destination. Errors and pending states have separate labels
and colors in the same reserved space.

Applied the frontend and Blob designs guidance with the Safari and Apple
[toolbar references](progress/2026-12-22-presentation.md#signed-reader-presentation) to two local
HTML mockups. Replacing the tab title obscured the current page. Keeping
a separate line made both addresses readable, at the cost of temporary
viewport space. Reviewed the 940 pt native capture. The committed home
address, pending guide, title and first heading were all visible.

On arm64 macOS 27.2.1 the new check failed before the indicator existed.
Debug self-tests and `make navigation-test` then passed, including pending
guide and color after redirect, unchanged draft and committed address,
retirement on Esc and no stale label after commit. No live requests.

## Clear recently closed tabs

**2026-12-22 · Revision 0.40 · M2 · B03, B10, P04, D01**

The [cross-window check](../crates/platform-macos/ReopenChecks.swift)
first reopened a cleared tab. The shared Library now notifies ordinary
windows synchronously on clear acceptance. Drop retained entries before
disk acknowledgement and suppress new ones while the clear is pending.
An edit failure cannot restore a discarded page. An unrelated window
keeps its entry. This trades a possible lost reopen after a storage error
for keeping deleted state out of the window.

Compared two local HTML options using the frontend and Blob designs
guidance, the current native Library and the earlier Chrome and AppKit
references. The clearer copy lists both removed and preserved records.
The 440 pt Mac capture initially left most of the panel blank. Compact
confirmations with no rows now keep the explanation close to its action.
The revised capture showed the complete message and both buttons.

The arm64 macOS 27.2.1 offscreen debug self-tests passed immediate
revocation in both ordinary windows, stale refusal, a close while the
clear was queued and a new eligible close after completion. No live data.

## Trusted retry controls

**2026-12-22 · Revision 0.47 · M2 · B2, B07–B09, D01**

[ReaderNotice](../crates/platform-macos/ReaderNotice.swift) displays the
reason and admitted fixture key separately from the address field.
Only a fresh button on the selected reader can consume a retry number.
Esc and closure retire outstanding offers. The signed study keeps any
eligible reload on its own fixture path.

Applied the frontend and Blob designs guidance and reviewed two 440 pt
local mockups against the existing reader, Safari and Apple's
[toolbar guidance](https://developer.apple.com/design/human-interface-guidelines/toolbars).
A single row left little room for the address. The two-line version
keeps the reason above the full failed key. The first AppKit captures
showed poor alignment, a stretched button and a clipped host. Explicit
label widths, button hugging and narrower toolbar gaps fixed the layout.
The final dark capture shows the whole host and failed address.

On arm64 macOS 27.2.1 `make navigation-test` passed a failed traversal,
rejected certificate override, stale button after a tab switch, explicit
retry, duplicate refusal, Forward and rejected userinfo. The cases use
synthetic replies and unordered windows. No public navigation.

## Failed reads

**2026-12-22 · Revision 0.46 · M2 · B08–B09, N01–N02, P04**

The [owning reader](decisions/078-manual-retry.md) retains a failed
eligible navigation once and exposes only its safe key and retry number.
Retaining a plan costs one entry, preserving the exact Back or Forward
movement. A fragment can be sensitive. Do not retain it for retry.

All 82 Linux browser tests with the navigation probe passed, including
new one-use, stale, redaction, denial and traversal cases. The native
frame test confirmed the key and number. Strict Clippy passed. The
AppKit button and full native checks remain separate.

## Host and display review

**2026-12-22 · Revision 0.45 · M2 · A03, B1, S1 host**

On the Mac build of `b7e3dc7`, strict signature verification passed
for `local.browser-engine.rust` and `local.browser-engine.hostchecks`.
The two entitlement dictionaries contained only App Sandbox. The normal
executable linked libSystem, Objective-C, AppKit, Foundation, CoreGraphics
and Swift runtime libraries and overlays. This verifies build inputs
and entitlements. A separate test identity supplies the denial results.

The logged-in Mac reported one NSScreen with backing scale 2. The
[desktop sequence](verification/shell.md#native-shell) still needs a
transition between displays with different scales, real keyboard focus,
clipboard and spoken accessibility checks in a disposable session.
Existing 1× and 2× rendering comparisons cannot demonstrate that transition.
No user settings or clipboard changes were made.

## Directory lock lifetime

**2026-12-22 · Revision 0.44 · M2 · P02–P04**

The Linux suite at `9366df0` returned Busy on an immediate second
transaction in the native reply ownership test. A [duplicate descriptor](../crates/browser/src/profile/storage/restart.rs)
reproduced Busy deterministically after the writer dropped. A launch in
another thread can retain a copy until exec. The original failure has no
system trace tying it to a specific child.

[Storage](decisions/024-offline-profile.md#lock-release) now explicitly
unlocks on ordinary owner teardown. The regression still requires Busy
during both live transactions. All 17 profile cases passed in 20 runs
with eight test threads on Linux. Strict browser Clippy and formatting
passed. The native suite must verify Darwin separately.

## Recovery layout boundary

**2026-12-22 · Revision 0.43 · M2 · B2, B5, N01–N02**

The full Mac run on `5260986` stopped before the fourth fixture launch.
The driver originally reported the missing launch instead of the
earlier host failure. Preserve both outcomes and check private markers
before forwarding a fixed diagnostic. A successful host must still fail
the run if any expected helper did not start or finish as required.

The pending line changed viewport height from 229 to 255 points after
reload. On the signed host, completing layout while the old job was held
advanced generation 27 to 28. A second run also observed a missing-link
test sampling the earlier height. Settle AppKit layout before capturing
the baseline. Leave the exact generation, URL, history and error checks
after releasing stale work in place.

Three consecutive signed preparation and review pairs passed on arm64
macOS 27.2.1 with the updated layout checks. The diagnostic run did not
perform the final recovery stage. Full verification remains separate.

## Native address boundaries

**2026-12-22 · Revision 0.38 · M2 · B06–B09, N03–N05**

The [native submission cases](../tests/macos/navigation/RedirectChecks.swift)
now exercise a public name, a loopback literal, a blocked port with encoded
parent segments and a userinfo-like host. The positive control uses an
explicit relative path to the guide before its fixture redirect.
This checks the actual field and Return path in addition to the Rust
classifier. The 45 focused Linux tests and all native navigation checks
on arm64 macOS 27.2.1 passed. Public loading and search
remain disabled in the reader.

## Signed delivery checkpoint

**2026-12-22 · Revision 0.37 · M4 · A03, F01–F04, S01–S03, V03**

The combined offline test uses two signed services, a controlled Rust
broker child and three fresh renderer processes. The real reader views
present a checked frame in an offscreen window. Browser.app still opens
only its three bundled documents. See [open checks](gates.md) before
changing any authority. The [revision history](contracts/revisions.md)
and [component guides](#component-guides) preserve each earlier result.

The `f20c1fd` build passed 474 Linux and 489 Mac Rust tests including
the embedded and standalone Mac checks. The signed page used 428.840 ms
aggregate CPU, 331,431,936 bytes of summed process peaks and 85,725,792
bytes of sampled parent heaps. This measures a serial workload.

With the direct child checks on `ef89cef`, the broker study and combined
page passed on arm64 macOS 27.2.1. The complete page took 394.042 ms
before presentation, used 437.486 ms aggregate CPU and matched the
14,772,066 IPC and 29,537,668 counted host bytes. Diagnostic time is
included. No concurrency, production or live loading claim.

## Broker child checks

**2026-12-22 · Revision 0.36 · M4 · A03, S01–S03 · Test only**

The [checked child](decisions/061-broker-pictures.md#direct-child-controls)
requires six permission errors before entering the ordinary controlled
broker. Previously the Swift service alone checked denials. Compiling
the synthetic coordinates into a dedicated example avoids placing them
on the control channel. No browser or network privilege change.

An unconfigured Linux build rejected both entry points with zero network
calls under `strace`. All 35 broker tests, strict Clippy, formatting,
script syntax and local documentation checks passed. Both signed Mac
studies then verified child denial with working positive controls. No
outbound broker is enabled.

## Offline address classification

**2026-12-22 · Revision 0.35-entry-policy.1 · M2 partial · B2, B06–B09, N01–N05, P01–P04**

On base `f20c1fd` the new reader test saw one dispatch and one commit
for `example.org/../guide.html`. Joining the input as a relative path
erased the host. [ADR 072](decisions/072-entry-policy.md) reserves bundled
names and explicit references before using the shared address and GET
checks. A directory path now needs an explicit prefix such as `./`.
The reader accepts only fixtures. An offline Rust harness checks plain
multiword search intent with a one-call ordinary HTTPS provider opt-in.
Private mode refuses search. No query construction, persistence, shell
change or network authority.

On x86_64 Linux with Rust 1.88.0, the [focused browser command](verification/shell.md#offline-address-classification)
passed 45/45 tests with 34 filtered out and none ignored. The host case
now produces zero dispatches and commits. The explicit relative control
produces one of each. Denials retire pending work and preserve forward
history. Browser formatting, strict library and test Clippy, the
single-engine guard and validation of 99 documents passed.
No workspace, Mac, DNS, TLS or live provider checks.
Repeat native denials on the Mac and keep [B2](gates.md#m2--shell-and-privacy)
open for visible indicators and separate integration review.

## Disposable paint cancellation

**2026-12-22 · Revision 0.35-cancel-frame.1 · M4 · A03, B13, R08–R09, S03 · Partial S3**

The [signed study](verification/renderer.md#disposable-renderer-launcher)
retains the pre-input stop and now cancels a second child after two
observations of an unfinished background fill. [ADR 071](decisions/071-paint-checkpoint.md)
uses Wasmi fuel pauses to avoid timing guesses or guest imports. This
couples the test to the pinned build. One million units stopped too early.
With 3.7 million then up to 600,000 more, the isolator test on Linux
and macOS observed 16,593 then 62,339 of 76,800 pixels at one offset.
The signed child independently reports increasing partial counts only
to its launcher. Its two values stay off XPC and out of the CSV.

The unextended launcher failed the new client at row 32. On base
`f20c1fd` with these changes, arm64 macOS 27.2.1 (26B131), Rust 1.88.0
and Swift 6.4.2, both optimized ad hoc signed runs passed in a private
temporary checkout. All 461 transferred code, fixture and build files
in the verification manifest matched. Times below span request through
client validation in one run each. They include setup and progress checks.

| Command | Distinct workers | Row 32 stop | Row 33 explicit replacement |
| --- | --- | --- | --- |
| `make launcher-test` | 32 | 26.769 ms | 21.591 ms |
| `make page-test` | 32 | 27.615 ms | 21.829 ms |

Both runs verified SIGKILL, CPU and peak RSS within bounds on row 32,
no frame bytes, exact new pixels and hit regions, early and duplicate
refusals, rows 24–25, the input limit, all 25 packet refusals, bounded
pipes, malformed progress, access controls and three signing mismatches.
The combined run passed four adapter tests, six deliveries, three renderer
replies and page accounting before the new controls. It reported 437,171
CPU µs, 331,612,160 peak RSS bytes summed per ADR 069, 85,730,608 sampled
heap bytes, 14,772,066 bulk bytes and 29,537,668 buffer bytes. The two
1880 × 1460 captures showed the offline page at the top and the return
link after scrolling.
Removed the Mac test checkout.

On Linux, the optimized guest build, five release isolator library tests
with `paint-checkpoint`, strict release Clippy for that library and tests,
Rust formatting, shell syntax, single-engine guard, documentation and
staged whitespace checks passed. No full workspace run here. The guest
was suspended inside paint at termination. No image decoder was active.
Manual recovery here means an explicit test-client call. Caller-driven
stop, concurrency, pressure and visible shell recovery remain open.
No changes to production UI, entitlements or public gates.

## Static document admission

**2026-12-22 · Revision 0.35 · M4 · R01, F02–F04, N2–N3, S02**

[ADR 070](decisions/070-static-response-review.md#integrated-document-admission)
now requires one shared document check before CSS lookup. The first test
admitted a late Windows-1252 declaration. All six discovery and six
direct raster tests now pass, including stale-frame preservation and
mixed-case UTF-8 labels.

On Linux, `sh tests/isolated.sh` passed the broker refusals, policy and
encoding scan failures and local stylesheet omission with no dependent
fetches. The ordinary full-page comparisons and six embedded image cases
still passed. Strict broker and protocol Clippy passed. This covers only
controlled inputs. No public authority, personal data or OS traffic.

## Integrity metadata

**2026-12-22 · Revision 0.34 · M4 · F04, R05, S02**

The name-only stylesheet loader has no way to verify
[Subresource Integrity](https://www.w3.org/TR/SRI/). Skip a link with
nonempty metadata before calling the shared resource lookup. A check
limited to discovery would still apply supplied CSS during the image
scan or final paint. This conservative rule can omit valid sheets.
A separate unprotected link remains eligible for its own lookup.

The initial scan returned both protected and ordinary names. The corrected
Linux worker returned only the ordinary name. A supplied protected sheet
could no longer hide an image. All 26 CSS and five discovery tests passed
with strict Clippy. No digest verification or public traffic.

## Blocked ports

**2026-12-22 · Revision 0.33 · M4 · F01–F04, N02**

[Fetch §2.9](https://fetch.spec.whatwg.org/#port-blocking) specifies
83 blocked ports as of the 2026-12-21 standard. The URL parser already
rejects zero. Reject the other 82 when forming a GET, before replacing
a document or issuing DNS. Keeping this rule out of the general URL
parser preserves valid address inspection. Same-origin checks bind the
effective port on every dependent fetch and redirect.

The [tests](../crates/resources/tests/ports.rs) first reproduced a plan
on port 1 and a superseded ticket. They now compare all 65,535 nonzero
ports against the independently extracted table and check padded ports
with names and both literal families. All 128 resource, broker and
transport tests and strict Clippy passed on Linux. No public request.

## Static response review

**2026-12-22 · Revision 0.32-response-review.1 · M4 · F02–F04, R01 · Partial N2–N3**

[ADR 070](decisions/070-static-response-review.md) compares the controlled
path at `777a895` with Fetch, CSP and Mixed Content. Apply the existing
media grammar to optional redirect declarations before requeuing. This
excludes unsupported types even for discarded bodies, while keeping the
original destination for the next hop. Reject decoded HTML and CSS with
either UTF-16 mark before UTF-8 processing. No new parser or privileges.

Three initial [broker tests](../crates/resources/tests/broker/response_policy.rs)
failed. An empty Content-Type allowed a redirect, and UTF-16 HTML and a
compressed UTF-16 sheet reached delivery. After the fix all six new tests
passed, including all 394 terminal statuses, unsupported headers, HTTP
refusal and local recovery with rejected bytes still charged.

On x86_64 Linux with Rust 1.88.0, `cargo test --locked --offline -p resources`
passed 89/89 in each of debug and release, none ignored or filtered.
Package formatting, strict Clippy for the library and tests in both profiles,
all 16 fixture checksums, the single-engine guard, documentation checks
for 97 files and staged whitespace checks passed.
No Mac, full workspace, live traffic, integrated discovery, TLS or persistence
audit in the isolated review. The integrated branch now also covers
[blocked ports](#blocked-ports) and [integrity metadata](#integrity-metadata).
Keep public loading disabled pending the [remaining checks](gates.md#m4--static-browsing).

## Signed page resources

**2026-12-22 · Revision 0.32-resource-envelope.1 · M4 · A03, S03, V03 · Partial S3**

The [combined study](verification/network.md#signed-page-resources) checks
aggregate costs of the signed color page on tab 2. Reusing the driver
keeps host copies and presentation in scope. The host cannot reap XPC
services. [ADR 069](decisions/069-page-resources.md) adds one test-only
report per connection, uses public Darwin readings and checks fixed byte
counts. Reports add work to rows 28 and 30. The allocator peak field read
zero on this Mac, so the heap figures are maxima of live samples.

On base `777a895` with this revision in a temporary checkout, arm64
macOS 27.2.1 (26B131), Rust 1.88.0 and Swift 6.4.2, the optimized ad hoc
signed offline `make page-test` passed. The final run matched six broker
deliveries including a local 404 and three renderer replies in 389.406 ms
before presentation. Rows 28–30 took 133.842, 27.405 and 226.390 ms.
The host CPU reading includes the subsequent offscreen tab checks and
both captures. These are diagnostic samples from one build.

| Scope | CPU µs | RSS high-water bytes | Sampled heap bytes |
| --- | ---: | ---: | ---: |
| Host | 169,255 | 235,372,544 | 75,969,024 |
| Broker service | 20,903 | 10,895,360 | 275,552 |
| Controlled child | 5,883 | 4,128,768 | Unmeasured |
| Launcher | 20,274 | 20,086,784 | 9,470,752 |
| Three serial renderers, CPU sum and largest RSS | 232,786 | 60,293,120 | Unmeasured |
| Combined | 449,101 | 330,776,576 | 85,715,328 |

Both signed page runs counted 14,772,066 accepted bulk bytes and
29,537,668 logical host buffer bytes. The first instrumented run preceded
exact-count and report refusal assertions. The final run passed those
assertions, below/at/above counter checks, four adapter tests, bounded
pipes, all 25 packet refusals, 30 distinct renderer children, pre-input
stop and recovery, signing mismatches and external access checks.
Standalone `make launcher-test` also passed 30 children and all controls.
`sh tests/broker-study/run.sh` passed both bridge tests and signed service
controls. Fixture checksums and the three study source trees matched
across machines. Validation passed for 97 documents, the single-engine
guard, shell syntax and staged whitespace. Existing budgets, entitlements
and application behavior are unchanged.

No full workspace or release verification. The RSS sum includes earlier
process peaks. Simultaneous pressure, live enforcement, child heap peaks,
all IPC overhead, mid-work cancellation, visible recovery under load and
production identity remain open. Public access stays disabled.

## Component guides

- [Signed presentation](progress/2026-12-22-presentation.md)
- [Service transport](progress/2026-12-22-services.md)
- [Isolation and image costs](progress/2026-12-22-isolation.md)
- [Server trust](progress/2026-12-22-trust.md)
- [Native navigation and records](progress/2026-12-22-native.md)
- [Signed launcher and frame checks](progress/2026-12-21-launcher.md)
- [Navigation, privacy and integration](progress/2026-12-21-shell-integration.md)
- [Reviewed peer policy](progress/2026-12-21-peer-review.md)
- [Styled documents and acceptance](progress/2026-12-21-acceptance.md)
- [Library, navigation and profile](progress/2026-12-21-records.md)
- [Isolation and resource controls](progress/2026-12-21-containment.md)
- [DNS, TLS and HTTP](progress/2026-12-21-transport.md)
- [Document delivery and workers](progress/2026-12-21-pipeline.md)
- [QuickJS and DOM interaction](progress/2026-12-21-script.md)
- [Decisions and readiness reviews](progress/2026-12-21-review.md)
- [Rendering measurements](progress/2026-12-21-measurement.md)
