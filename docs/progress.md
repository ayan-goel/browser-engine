# Project progress

**Current stage** · M1 and M3 passed for the controlled fixtures. M2 remains open.
M4 components run on controlled input. Public access, scripts and distribution
remain disabled in the app.

See [milestones](../SPEC.md#milestones), [decisions](decisions/README.md) and
[earlier evidence](progress/2026-12-21.md). Newest entries come first.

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

## Signed reader presentation

**2026-12-22 · Revision 0.32 · M2/M4 · A03, B2, B5, D01, N01–N02, R08–R09**

The signed study now presents [checked pixels](decisions/063-controlled-page.md#native-reader)
in the existing native reader. It verifies stale, duplicate, background
and retained-close delivery, final address, tab title, scroll and closure.
The earlier comparison dropped the pixels after validating them.

**D01.** Reviewed the existing dark reader capture, Chrome's appearance
controls, [Safari's separate tabs and address](https://support.apple.com/guide/safari/customize-the-safari-window-ibrw1012/mac)
and [Apple's toolbar guidance](https://developer.apple.com/design/human-interface-guidelines/toolbars).
Applied the frontend and Blob designs guidance to two local HTML mockups.
Fitting the full 1,800 px frame shrank the article to an unreadable column.
Fitting the viewport width retained its margins and left the URL in trusted
chrome. Reviewed both native captures. The first end capture clipped the
return link above a blank viewport. Using the last painted edge fixed it.
The test now checks the complete return-link span at the final offset.

Linux passed the portable page comparison and four adapter tests. On
arm64 macOS 27.2.1 `make page-test` passed 30 children and all signing
and packet checks. Six receipts and three replies matched in 370.133 ms
on the last run, excluding presentation. The window stayed offscreen.
The fixed raster supports scroll and tab changes only. Link activation,
text semantics, live loading and ordinary application routing remain open.

## Checked frame ownership

**2026-12-22 · Revision 0.31 · M4 · A03, R08–R09, N01–N02, S02**

The [test owner](decisions/063-controlled-page.md#presentation) retains
a complete verified address and frame until the next operation or release.
A separate static archive would link the Rust runtime twice. Include the
ordinary reader symbols in the test host archive only.

The Linux adapter suite passed all four checks. The portable service test
saw no borrowed frame during any of the nine exchanges. After commit,
the URL and all 7,372,800 pixel bytes matched the reference, and a later
rejected call retired the borrow. Native presentation remains separate.

## Interpreted image admission

**2026-12-22 · Revision 0.30-image-admission.1 · M4 · A03, R07, S03 · Partial S3**

The wasm32 v2 raster now asks the engine for validated output pixels and
expansion counts during the existing parse. [ADR 068](decisions/068-image-admission.md)
keeps sparse GIFs eligible and counts padded JPEG blocks and PNG filter
bytes. A blanket reduction of decoder dimensions would break the mixed
store control. A guest refusal now uses ordinary missing-image layout.
The native path, 500 million fuel, 192 MiB guest memory and public gates
are unchanged.

At `8345fc9` the new Linux host tests reproduced three traps and the
third alias still painted. With admission, the [release checks](verification/image-costs.md#native-wasmi-host)
passed on x86_64 Linux with Rust 1.88.0, Python 3.12.3 and zlib 1.3.
Engine image tests passed 41/41, protocol admission 3/3, native raster
process 5/5 and embedded Wasmi 2.0.6 host 6/6. The two filtered suites
excluded 118 and 3 unrelated cases respectively. None ignored.
Each 4000 × 4000 solid matched the missing-image control across all
44,928 RGBA bytes and all hit regions, including text, alt text, two
links and a later PNG. Native controls painted the solids. The mixed
128 MiB raster, exact-name reuse, aliases and late failure charges passed.
An initial 510 × 510 PNG cost 262,222 units, 78 above the estimate,
and correctly fell back. Use 500 × 500 for the positive control to leave
compression margin. The near-limit JPEG and GIF also painted.

Release guest SHA-256
`43b4f16ee61e704c2cee495cecf8449e005083a82bc99716ee5f5ec45b87d05b`.
The [standalone comparison](verification/image-costs.md#fixed-interpreter-profile)
under Node 24.22.1 with `--wasm-jitless` checked every pixel of all three
solids outside Wasmi and matched 10/10 frames through Wasmi. Three pattern
checksums, scoped formatting, strict release Clippy for engine and protocol
libraries and tests, the embedded test and wasm32 module, the source guard,
validation of 96 documents and staged whitespace checks passed.

The estimate can reject valid images and cannot guarantee remaining fuel
for arbitrary streams or the rest of a page. No Mac, full workspace, signed
launcher, live traffic, mid-decode cancellation, timing or concurrent memory
checks. Verify those resource and recovery cases before public use.

## Broker reply pipes

**2026-12-22 · Revision 0.30 · A03, F02, S01–S03 · Test only**

The [broker reply](decisions/067-bounded-pipes.md#broker-transfer) now
travels over one pipe per success. The client checks URL and body lengths
separately before receiving either. Errors permit no bytes or handle.

On arm64 macOS 27.2.1 the standalone service passed its serial, size,
identity, media and external denial cases. The combined client verified
all six receipts and three renderer results in 386.319 ms. The Swift
controls rejected inconsistent lengths, error attachments, truncated
streams and extra bytes. This covers controlled peers only.

## Bounded renderer pipes

**2026-12-22 · Revision 0.29 · A03, S01–S03 · Controlled Mac build**

The [renderer channel](decisions/067-bounded-pipes.md) carries a length
and read handle. The receiver can check both before allocating the packet.
The previous Data argument arrived through Foundation decoding first.
One active write and one queued successor bound the sender.

On arm64 macOS 27.2.1 `make page-test` passed the pipe unit checks and
all 25 signed packet refusals, including missing, short and surplus
streams. The complete page matched six broker deliveries and three
renderer replies in 383.365 ms. All three launcher identity controls
and external denials passed. The broker still uses a separate data
channel. No production identity or public loading claim.

The preceding `fb96163` passed 451 Linux and 459 Mac Rust tests, including
the Mac-only adapter checks. The full signed page matched in 369.042 ms.

## Retained root paths

**2026-12-22 · Revision 0.28-chain-evidence.1 · M4, F03, S04 · Offline only**

Two [public test vectors](verification/network.md#retained-root-paths)
verified against two of the 109 anchors retained by [ADR 056](decisions/056-trust-filter.md).
Only the leaf and intermediate enter each test. Both leaves have expired,
so the tests call webpki at fixed instants with the ordinary Mozilla
identity and the two applicable ring algorithms. This avoids a clock
override in the handshake. It covers certificate paths separately from
TLS framing, server proof and the broker.

The TÜBİTAK name passed under the retained `.tr` constraint. The Amazon
path initially passed when the negative control lacked the constraint,
failing the expected rejection. Copying that constraint to the Amazon
anchor in a test-local list produced `NameConstraintViolation` with the
same signed bytes and time. No key generation or changed trust in the app.

On x86_64 Linux with Rust 1.88.0 at `fb96163` plus this change, the
[focused commands](verification/network.md#retained-root-paths) passed
four checksums and 5/5 tests in both debug and release, none ignored.
The optimized cases passed again under `strace -f -qq -e trace=%network`
with zero network calls. Both pairs and licenses matched upstream Git
objects. The upstream root certificates matched the locked PEM comments.
OpenSSL independently verified both names and server paths at the fixed
times with only the corresponding root. TLS formatting, strict all-target
Clippy, normal dependency inspection and the source guard passed. The
release TLS library input list excluded the tests and vectors. Validation
of 91 documents and staged whitespace checks passed.

No Mac, full workspace, live traffic or public-chain handshake check.
Current policy, alternate paths, clock, revocation, CT, signed broker
integration and [other reviews](decisions/054-broker-trust.md#maintenance-and-scope)
remain open. No permissions or gates changed.

## Native navigation proof

**2026-12-22 · Revision 0.28-navigation-proof.1 · M2 partial · B2, B06–B09, N01–N02**

[ADR 064](decisions/064-navigation-proof.md) keeps fixed replies in a
separate build. Bind the reply to the prepared job and count in Rust so
layout events cannot inflate the totals. An initial probe accepted an
unstarted job and could mask queue refusal. A regression reproduced it.
The probe now requires a prepared result.

On Linux with Rust 1.88.0, 33 reader and bridge tests passed with 38
unrelated tests filtered out. Browser formatting, strict all-target
Clippy with and without `navigation-probe`, 16 fixture checksums, the
single-engine guard and validation of 92 documents passed.
On arm64 macOS 27.2.1 with Swift 6.4.2 and Rust 1.88.0,
209 source, fixture and build inputs matched by SHA-256. The ordinary
`make native-test`, [`make navigation-test`](verification/shell.md#native-fixture-replies)
and an optimized browser-only Rust and Swift self-test passed. Only the
probe executable exported the two test functions.

Twelve rejected inputs produced zero dispatches and commits. Delayed A
after B and guide redirected to color each produced two dispatches and
one commit. The editor retained its draft while blur showed home. Stop
and a same-address restart rejected the old error and completion without
republishing. Certificate, 404, transport and foreign redirect refusals
preserved both history stacks. After explicit reload, traversal and a local
fragment the combined scenario ended at 15 dispatches and 10 commits.

The bundled pages share one origin. Visible provisional indicators, bare
host conversion, opt-in search and integrated certificate checks remain
open. No live traffic, permission changes, signed host run or full workspace
verification in this slice.

## Image decoder costs

**2026-12-22 · Revision 0.28-image-review.1 · M4 · R07, A03, S03 · Partial S3**

[ADR 065](decisions/065-image-costs.md) reviews the three decoders at
`fb96163`. The new [mixed test](../crates/engine/src/image/tests.rs)
uses sparse GIF screens to reach the real store limit without large
encoded fixtures. JPEG and PNG share that budget. A truncated final
image and a one-pixel excess consumed no slots. Unlike a seeded counter,
this requires 128 MiB of live pixels. No retained-byte discrepancy found.
Keep temporary storage visible separately and preserve existing limits.

On Linux x86_64 with Rust 1.88.0, the optimized standalone wasm32 image
suite returned zero (40 tests). The three pattern hashes, targeted
rustfmt and strict wasm32 engine Clippy with tests passed. All 93
documents validated. A separate standalone run also checked every pixel
of three 4000 × 4000 solid images. All matched. Python and zlib 1.3
generated these locally using the [reproduction](verification/image-costs.md).

The release renderer SHA-256 was
`e517a8983ea5fc384ab6065e013cd8ebe99f9a308e14ae832f61fcfdd7008eef`.
Node 24.22.1 with `--wasm-jitless` ran the wasm32 test host, which used
Wasmi 2.0.6 with the unchanged profile. Seven of ten v2 cases matched
all 400 RGBA bytes each, including the full store. The three full solid
images each exhausted fuel with no frame. The documented reproduction
matched these outcomes. Fresh small requests succeeded after each trap.
No native builds, signed launches, live traffic, timing, peak RSS,
mid-decode stop or integrated recovery checks. Verify those limits and
local failure handling before public input. All gates remain unchanged.

## Combined Swift build

**2026-12-22 · Revision 0.28 · M4 · A03, F02, N01–N02, S01–S03**

The two XPC interfaces originally shared the filename `Study.swift`.
Swift refused both inputs in one module. The broker interface now lives
in `BrokerStudy.swift` so both test builds use the same source directly.

On arm64 macOS 27.2.1 the combined client passed Swift type checking and
`make page-test`. Six broker receipts and three independently launched
renderer replies matched in 374.004 ms, including intervening refusal
controls. Rows 28–30 took 130.292, 25.356 and 216.536 ms in this run.
All three launcher signing controls and external access checks passed.
The client used only the signed styled fixture. Production shell wiring,
public transport and independent isolation review remain open.

## Signed page client

**2026-12-22 · Revision 0.27 · M4 · A03, B06–B09, F01–F04, N01–N02, S01–S03**

The [combined test client](decisions/063-controlled-page.md#combined-client)
keeps the launcher and broker in separate services. The renderer request
now comes from broker deliveries and verified scan results. The signed
build's reference bytes are only comparison inputs. Keep the standalone
studies to isolate setup failures.

On Linux the [portable path](verification/network.md#combined-page)
delivered HTML after a redirect, one sheet, PNG, JPEG, GIF and one local
404 through the controlled child. Three fresh interpreted processes
matched all request and reply bytes, including the full frame and link
geometry. A Linux `strace -f -qq -e trace=%network` of the portable
driver and its children reported no network calls. Both adapter
configurations rejected mixed tab settings. Linux `make check` passed
451 Rust tests and all fixture, format, Clippy and documentation checks.
The first attempt lost Mac access before compilation. See the
[combined run](#combined-swift-build) for subsequent evidence.
Public loading stays disabled. No new privileges or production executable changes.

## Controlled page driver

**2026-12-22 · Revision 0.26 · M4 · A03, F02, N01–N02, S02**

[ADR 063](decisions/063-controlled-page.md) connects the fixed action
sequence to the host receipt validator. A separate static library keeps
these test controls out of the app. The three Linux adapter checks passed
for packet capacity, one complete nine-step exchange and terminal
rejection of stale, misordered, oversized and malformed input. The native
renderer supplies only the test oracle. No XPC or public run in this slice.

The preceding `9e1f7f7` tree passed 450 Rust tests in Linux `make check`.
On arm64 macOS 27.2.1 `make verify` passed 454 Rust tests including the
standalone broker bridge test, the host and profile recovery cases,
signing controls and the separate launcher and broker studies. All 514
tracked files matched the development tree.

## External raster receipts

**2026-12-22 · Revision 0.25 · A03, R08–R09, N01–N02, S02**

[PendingFrame](decisions/060-document-receipts.md#external-launcher)
holds an expected address, operation and viewport while a controlled
launcher carries the bytes. It consumes one response. The pipe driver
retains its existing supervision and uses the same final commit check.
All six document tests and strict protocol Clippy passed on Linux. The
new case rejected ten changed header, shape and opacity fields, a short
reply and a surplus byte. No new authority or native activation.

## Signed image receipts and access checks

**2026-12-22 · Revision 0.24-broker-pictures.1 · M4 partial · A03, F01–F04, N01–N02, S01–S03**

The [signed broker study](verification/network.md#signed-offline-broker)
uses three spare stale calls for the PNG, JPEG and GIF. [ADR 061](decisions/061-broker-pictures.md)
keeps the 32-call limit, local failures and signing controls. The service
uses the existing Swift access probe before opening a tab. Keeping the
control listener open across signing costs a separate driver and avoids
treating an unreachable endpoint as evidence of isolation.

On `9e1f7f7` plus this change, a temporary Linux Rust 1.88.0 test against
the locked offline release example first got `Malformed` for PNG and
tab 7 in the page configuration. After the change both configurations
returned the expected tab, generation, image statuses, URLs and bodies.
A C driver against Study.h checked both builds through cancellation and
stale refusal. `strace -f -qq -e trace=%network` showed only cancellation
signals and no network calls. Both bridge tests passed in each build,
including nine size combinations and refusal of the other tab. Rustfmt,
strict Clippy, shell and Python syntax, five checksums, source guard,
89-document validation and staged whitespace checks passed.

On arm64 macOS 27.2.1 with Swift 6.4.2 and Rust 1.88.0, an initial signed
test deliberately compiled only Rust for the page study. The six positive
controls and service denials passed with unchanged files and no extra
connections. The mismatched build still passed 32 operations, four envelope
refusals and three signing controls (4097, 4102 and empty identity refusal).
Serials 5–7 matched 239 PNG, 1,257 JPEG and 52 GIF bytes, media and URLs.
This exposed an unchecked tab mismatch. The bridge now checks the fixed
Swift owner before returning a tab.

Recovered the final signed results after the Mac reconnected. All nine
study source files matched `d30840d`. On the same Mac, `sh tests/broker-study/run.sh`
passed with tab 7. A temporary copy with the [page flags and caller](implementation/network.md#signed-offline-broker)
and tab 2 passed the same checks, including refusal of tab 7. Both runs
required the exact image receipts, 32 admitted calls, four envelope refusals,
three signing controls and six service denials. Compiling only the Rust
static library with `--cfg page_study` now failed the service PID check
before the first exchange. The driver exited successfully after checking
that rejection. Timing output was unavailable after reconnection.

The page test used the broker client with the launch study identity.
No renderer integration, direct child access checks, workspace-wide run,
privilege changes or public loads in this study.

## Signed renderer requests

**2026-12-22 · Revision 0.24-renderer-requests.1 · M4 · A03, S01–S03 · Test only**

The signed client now sends the two discovery packets and the raster
packet for tab 2, document 1. [ADR 062](decisions/062-renderer-requests.md)
keeps a signed copy in each bundle. This costs a comparison and extra
storage but tests transfer through XPC while admitting only the three
known inputs. The launcher forwards the received bytes and keeps the
reply lengths private.

On arm64 macOS 27.2.1 with Rust 1.88.0 and Swift 6.4.2, the new
number-only check first failed on the original launcher at row 28.
In a private source subset of `9e1f7f7` plus this change, all 16 fixture
checksums and `make launcher-test` passed. The 22 [request controls](verification/renderer.md#disposable-renderer-launcher)
rejected wrong methods, an early row, short and excess data and individual
role, ID and body changes before spawn. Each valid row still ran.

One launcher returned 30 distinct child PIDs, including the pre-input
cancellation. Recovery, exact replies, access denials, marker checks,
entitlements and all three signing mismatches passed. Client and launcher
mismatches gave 4097 and 4102. The tool mismatch returned PID −1 with
zero timings. The two scans took 28.135 and 27.548 ms and the final
1024 × 1800 raster took 259.765 ms. These are single observations.

The Mac went offline during a follow-up with additional stale and
boundary packets. Kept the exact sources from the completed run.
Shell syntax, the single-engine guard, documentation validation and
staged whitespace checks passed on Linux.

Foundation decodes data before both peers apply their limits. Keep this
path restricted to trusted local builds. Broker handoff, shell integration,
the one-shot service and full workspace verification were outside this
check. Public access remains blocked.

## Document receipts

**2026-12-22 · Revision 0.24 · A03, B06–B09, F02, N01–N02, S02**

The [controlled driver](decisions/060-document-receipts.md) now retains
the broker document identity through both scans and the final raster.
The old pixel comparison switched to an unrelated test tab. Deliver a
checked frame with its final address only to the matching current operation.

Linux Rust 1.88 passed all 159 resource, broker and protocol tests, including
five new document cases. Stale replies, duplicate deliveries, wrong roles,
foreign origins, partial discovery and a rejected child produced no invalid
commit. The isolated release run delivered four dependent resources, one
missing image and the redirected document address. All three comparisons
matched 7,372,800 RGBA bytes and the return link. Strict Clippy, formatting,
source guard and link checks passed. This uses trusted fixture paths on
private pipes. Real shell presentation, user input and public access remain
outside this check.

## Native Library recovery

**2026-12-22 · Revision 0.23-record-sync.1 · M2 partial · P2, P02–P04**

The [native check](verification/shell.md#uncertain-library-writes) exercises
the existing [Library policy](decisions/044-native-library.md#scheduling).
One self-test coordinator replaces a successful Swift edit result at a
specific revision with `.durabilityUnknown`. This exercises the storage
code on synthetic data without disrupting the filesystem. Rust has
already synced the directory here. Only the separate Rust pipe test
forces a sync call to fail after rename.

With injection absent the new check failed on a successful acknowledgment.
With injection enabled the coordinator dropped both waiting visits after
a tab save and a pending clear after a visit. An explicit clear left no
visits or saved tabs. In all three cases the coordinator discarded its
snapshot, refused writes through reload, then showed one revision advance
with the bookmark and both opt-ins intact. A stale save failed and a
fresh rename survived reopening.

On `d2bba3a` plus this change, Rust 1.88.0 passed all three
`cargo test --offline --locked -p browser profile::storage::restart` tests
on x86_64 Linux and arm64 macOS 27.2.1. On that Mac, Swift 6.4.2 passed
all nine groups in `make native-test` and `target/release/Reader --self-test`.
The optimized run used `cargo build --offline --locked --release -p browser`
and the Makefile Swift flags with `-O`. The signed host sources passed
type checking with `HOST_PROBE`. Documentation validation, source guard
and staged whitespace checks passed.

Synthetic temporary records only. No signed launches, full workspace run,
physical disk fault or power loss. Migration remains absent and untested.
No change to permissions, capture defaults or acceptance gates.

## Signed offline broker

**2026-12-22 · Revision 0.23-broker-service.1 · M4 · A03, F01–F04, N01–N02, S01–S03 · Test only**

The [broker study](verification/network.md#signed-offline-broker) in `make verify`
uses a separate XPC service to own the Rust v2 tab and launch the signed
example. [ADR 058](decisions/058-broker-service.md) keeps the private pipes
and synthetic trust outside the host at the cost of a bounded extra copy.
The initial run checked the tool on navigation. The final build checks
every admitted operation to keep signing independent of action dispatch.

On arm64 macOS 27.2.1, Swift 6.4.2 and Rust 1.88.0 in a private temporary
source subset at `d2bba3a` plus this study, `sh tests/broker-study/run.sh`
passed five fixture checksums, strict nested signatures, exact entitlements
and three mismatches. Wrong client and service pins yielded 4097 and 4102.
The wrong tool pin returned an empty identity refusal. In the normal run,
32 admitted operations and four envelope refusals passed. One service PID
survived all five generations. The handshake took 112.949 ms and the first
validated HTML took 123.435 ms including startup. The local 404 took
2.414 ms and subsequent CSS 2.200 ms. These are single observations.

Exact `/color.html` and `/color.css` URLs and bodies matched after the
redirect. Foreign origin, bad certificate, stale work and excess input
failed. Injected TLS cancellation and pre-dispatch stop retired their
generations. The nine bridge size combinations passed on Mac and x86_64
Linux. On Linux, the locked offline release example passed under
`strace -f -qq -e trace=%network` with zero network calls. Bridge rustfmt,
strict Clippy, shell syntax, source guard, documentation and staged
whitespace checks passed.

The signed host trusts the pinned service's output bounds before Foundation
decoding. No concurrent interrupt, target OS access probes, storage or
descriptor audit, browser integration or workspace-wide run. Keep the
[public gates](gates.md#before-adding-network-privilege) closed.

## Evidence by component

**2026-12-22 · Revision 0.23 · D0, G4**

Moved the previous day's launch, shell and peer results to the
[component guides](#component-guides). The [revision index](contracts/revisions.md)
preserves each original entry and links to its evidence. This keeps the
current log readable as parallel checks land. Local documentation links,
revision tables and decision coverage passed validation.

## Launcher access checks

**2026-12-22 · Revision 0.22 · M4 · A03, S01–S03 · Test only**

[Two positive controls](decisions/049-launch-study.md#external-access-checks)
first opened both synthetic files for reading and writing, connected
to the temporary loopback listener and bound a second socket. After
signing, the service required all six permission denials before opening a
session. Each child required the same denials before releasing its reply.

On arm64 macOS 27.2.1, `make launcher-test` passed for the service and
all 29 children returning data. The cancellation case never received
input. The driver detected no additional connections or file changes.
All three signing mismatches, exact replies and storage controls passed.
The color page took 213.480 ms with probes enabled in this run. No
production authority, browser wiring, live networking or gate change.
The study does not cover UDP, IPv6, other services or native compromise.

## Launcher storage controls

**2026-12-22 · Revision 0.21 · M4 · A03, S01–S03 · Test only**

The [launcher](decisions/049-launch-study.md#cross-tab-storage-control) leaves
a unique empty marker after the first tab. All three native wrappers for
the second tab must see it. A separate probe module must fail all seven
guest operations in each of three instances before a reply can leave the
process. This checks denial despite a shared name. It also shows exactly
why the native host remains trusted.

The initial run stopped on the first scan. The inherited sandbox with an
empty environment did not resolve the marker using the child's home lookup.
Using the build machine's fixed study container and a per-build UUID
restored the native positive control. Two runs on arm64 macOS 27.2.1
passed 30 children, exact replies, guest denials and three signing controls.
The final run left no test markers and returned the color frame in
218.288 ms including probe work. On Linux, `sh tests/isolated.sh` and
optimized strict Clippy with the probe feature passed. Native external
access on this route and public readiness are separate checks.

## Offline trust filter

**2026-12-22 · Revision 0.20-trust-filter.1 · M4, F03, S04 · Offline only**

[ADR 056](decisions/056-trust-filter.md) narrows ordinary broker trust
from 112 to 109 anchors. Exclude all three dated keys even for old chains
to avoid adding a certificate parser. Pin the complete input separately
so an equal-size substitution cannot silently change trust. Reuse the
immutable result across flights at the cost of retaining one filtered
list per process. Explicit fixture trust and webpki checks are unchanged.

The [membership regression](../crates/tls/src/certificate/roots/tests.rs)
first failed on the original unfiltered set. All five trust tests then
passed, including key renaming, reordering, drift and exact preservation
of the one `.tr` constraint. Offline, the cached roots archive matched
the lock and the license matched the bundled copy. Python hashlib and
OpenSSL checked all 112 PEM fingerprints and exported key contents
against the cached source. The independently computed snapshot digest
and all three certificate and key pins matched ADR 056.

On x86_64 Linux with Rust 1.88.0, `cargo test --locked --offline -p tls -p transport -p broker`
passed 79/79 in debug and 79/79 with `--release`, none ignored, plus
the controlled example in both builds. The ordinary driver rejected the
private chain after one ClientHello with no GET or retry. In a disposable
copy, flipping the first byte of the snapshot pin from `0xbf` to `0xbe` produced
two certificate failures after synthetic DNS, both with retired tickets,
zero TCP opens and zero writes. Both interleaved private fixture loads
succeeded. No test override in the product.

All ten optimized binaries passed under `strace -f -qq -e trace=%network`
with zero network calls. Scoped formatting and strict all-target Clippy,
normal broker dependency inspection, the release library input check,
six RSA checksums, source guard, documentation and staged diff checks
passed. No Mac, full workspace, live or public-chain check. Current
policy, alternate paths, constrained-name behavior, dependency review
and the [remaining gates](gates.md#before-adding-network-privilege) stay open.

## Signed fixture loss and recovery

**2026-12-22 · Revision 0.20-host-recovery.1 · M2 · B5, B13, A01–A02, N01–N02**

The [signed host checks](verification/shell.md#signed-fixture-loss-and-recovery)
attach four real helper lifetimes to asynchronous ReaderPage jobs. A direct
nested launch with separate App Sandbox signing exited 5. The driver now
starts a fixed, independently sandboxed fixture executable and acknowledges
loss only after reaping it. This avoids inheriting the host profile and
leaves the renderer verification path untouched. The cost is a trusted test
controller and duplicate preparation for idle jobs. [ADR 057](decisions/057-host-recovery.md)
records the boundary.

On `6b9fdc7` plus this change, arm64 macOS 27.2.1, Swift 6.4.2 and Rust
1.88.0, built only the release browser library and optimized Swift reader
with the Makefile flags, then ran `make -o release browser` and
`make -o browser signed-host-test` offline. Signatures and sandbox checks
passed. All four helpers exited 79. Failed Back and idle loss preserved
the guide scene, focus, scroll and both history destinations. Sibling
navigation, explicit reload without automatic resubmission, stop, late
success and stale loading and idle exits passed. Three host launches
(76, 77, 0) verified no automatic restore before saved-tab selection,
profile checks and four one-shot renderer exits. The normal binary string
scan found none of the test pipe name, attachment type or success marker.

Separate signed helper controls rejected an unknown phase (2), bad release
and EOF (both 8). On x86_64 Linux, Rust 1.88.0 passed 31/31 with
`cargo test --locked --offline -p browser -- bridge:: reader::` (38 filtered,
none ignored). Documentation validation (81 files), the single-engine guard,
helper build script syntax and staged whitespace checks passed.

The [remaining B5 check](gates.md) requires a shell-owned renderer that
supplies actual frames. The helper prepares compiled fixtures, while the
offscreen host renders its own scenes. No production recovery, visible
window, public input, full workspace or distribution check. M2 remains open.

## Native delivery and relaunch

**2026-12-22 · Revision 0.20 · M2 · B2, B5, P01–P04, N01–N02**

The signed profile driver now waits off-main for the specific delivery
created by each ordinary and private visit and by explicit saved-tab
selection. Checking immediately would see the previous address. A stale
delivery group cannot satisfy the wait. Same-document fragment checks
remain synchronous. Signed host sources passed Swift type checking.

Linux `make check` passed 441 Rust tests. On arm64 macOS 27.2.1
`make verify` passed 444 Rust tests plus native checks, including both
builds of the navigation suite, three signed profile launches, four
separate one-shot renderer replies, 30 launcher children and all three
identity controls. Native launch and storage evidence remains limited to
synthetic profiles and offscreen windows. M2 remains incomplete and public access stays disabled.

## Broker trust review

**2026-12-22 · Revision 0.19-broker-review.1 · M4, F03, S04 · Public use blocked**

[ADR 054](decisions/054-broker-trust.md) compares `1e4ce8d` with Mozilla
policy 3.1, CCADB, Firefox source and the upstream generator. All 112
compiled anchors matched the Websites entries, including the one applied
name constraint. Three lack NSS issuance cutoffs. Prefer excluding them
for a future trial even at the cost of older valid paths. No trust,
dependency, permission or gate change.

On x86_64 Linux with Rust 1.88.0 the [target trees](verification/network.md#trust-maintenance)
had 20 distinct registry packages including build dependencies. All archive
checksums matched the lock and index. The roots license matched byte for
byte. All eight font and six RSA fixture checksums passed. The comparison
used Python 3.12.3 and cryptography 41.0.7 on public certificate data.

`cargo test --locked --offline -p tls -p transport -p broker` passed
75/75 in debug and 75/75 with `--release`, none ignored. The controlled
example passed in both builds. Default trust rejected the private chain with
no GET or retry. Replaying all ten optimized binaries under
`strace -f -qq -e trace=%network` showed zero network calls. The release
broker library input list excluded the socket adapter. The source guard,
documentation validation (79 files) and staged diff check passed.

Next, verify distrust and positive path cases offline and complete the
[remaining reviews](decisions/054-broker-trust.md#maintenance-and-scope).
No public-chain acceptance, live product traffic, advisory or audit
assessment, Mac build, full workspace suite or distribution check.

## Offscreen action workflows

**2026-12-22 ET · Revision 0.19-fixture-actions.1 · M2 partial · B11–B12, D01, S01**

The [Mac scenarios](verification/shell.md#offscreen-action-workflows) drive the
existing Rust model from AppKit buttons. The [standalone build](decisions/055-fixture-actions.md)
avoids test switches in the reader. It keeps one displaced prompt so stale
button actions reach Rust after retry. Window selection hides the old
panel and revokes its request. No privileges, product controls or real
transfers were added.

**D01.** Studied Chrome's local Notifications and Automatic Downloads
settings for the distinction between asking and granting access. Used the
macOS SDK's NSAlert hierarchy and the reader Library's native button layout.
Applied the frontend and Blob designs guidance to two local HTML mockups.
A centered question with stacked buttons put the origin below the action.
Chose a fixed origin and mode row above a separator, then the question,
consequence and trailing actions. This costs a row and keeps identity
stable across choices. No Return shortcut approves a request.

**Evidence.** On arm64 macOS 27.2.1, Swift 6.4.2 and Rust 1.88.0,
`make fixture-actions-test` passed both B4 and B3 in a private temporary
copy containing the four browser workspace packages and bundled fixtures
from `1e4ce8d`. The ordinary and private windows showed only
`fixture://reader` for a document with a fragment. Background, pop-up,
unknown, unsolicited, unapproved and stale requests failed. One mock
handoff succeeded. Both samples delivered once each. Cancellation at
three bytes allowed a fresh six-byte completion under the same name.
A late cancel and a case-only collision left that result intact.
`nm -gU` found both test entry points in the checks executable and neither
in the debug browser archive.

Reviewed all 36 captures across nine states at 360 and 480 points, light
and dark. The header, choices and error text fit at both widths. AppKit
supplied its current button shape and colors. On Linux x86_64, Rust 1.88
passed 18/18 locked offline browser action tests in both debug and release.
Standalone rustfmt and strict Clippy, documentation validation, the source
guard and staged whitespace checks passed.

**Open.** The harness supplies gestures and selection. Real shell routing,
visible focus, VoiceOver, OS quarantine and crash cleanup remain unverified.
No full workspace or signed host run here. B3, B4 and M2 remain open.

## Component guides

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
