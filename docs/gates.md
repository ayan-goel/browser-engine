# Single-engine gate checklist

At `b50d887`, M1 has [Mac evidence](progress/2026-12-21-baseline.md#offline-reader).
M2 and M3 can advance independently. M4 needs both. M5 needs M3.
M2 and M3 passed the controlled checks. M4 and M5 remain open.
J1–J3 are closed, and M5 waits on S1–S3. Use [the spec](../SPEC.md#milestones) for requirements
and the [verification guide](verification.md#recording-results) to record each
result on the revision tested. **Mac** means a logged-in Apple Silicon target.
Use synthetic inputs and temporary profiles throughout. The J1 worker also
embeds a reviewed [form](decisions/080-offline-page.md) and
[tile example](decisions/084-mdn-delegation.md). Ayan must approve
any change to privacy defaults or addition of privileges. Keep the current
[design process](../SPEC.md#design) for UI work.

[ADR 013](decisions/013-one-engine.md) governs every page. The [app](../Makefile)
links the Rust reader. Its Cargo dependency tree includes only engine, resources
and shared inflate in normal builds. The two
[layout paths](../crates/browser/src/reader/resources.rs)
use the same Rust engine and CPU painter. QuickJS belongs to the separate script
worker. TLS uses ring and webpki. The reference server is test-only.
Keep the [source guard](../tests/single-engine.sh) and inspect signed binaries.
A source scan cannot establish runtime isolation. Retired host results do not count.

## M2 · Shell and privacy

**Passed on fixtures, 2026-12-28.** The [restart review](progress.md#signed-restart-checks)
completes the offline cases with the owner's [mixed-scale waiver](first-load.md#answers-from-ayan).
See the [scope comparison and destination audit](m2-readiness.md)
and [focused runs](m2-readiness.md#focused-m2-runs). The [fixture contract](contracts/shell.md)
keeps action simulations separate. [A01–A03](../SPEC.md#architecture)
allow trusted pages in process.
The last column preserves outstanding integration checks. It grants no
authority to turn on disabled capabilities.

| Case | Recorded evidence | Remaining check |
| --- | --- | --- |
| B1 | [Window, shortcut and text tests](verification/shell.md#native-shell) use an offscreen key window, explicit accessibility actions and a separate pasteboard. [Frame tests](progress/2026-12-21-acceptance.md#styled-document-acceptance) cover 1× and 2×. [Focus and accessibility checks](verification/shell.md#focus-and-accessibility) now cover background commits, private reopen refusal, find wrapping, zoomed link focus and Return, reading order and wrapped links. | [Visible focus, clipboard and Sidecar](progress.md#attended-desktop-checks) passed. Both displays reported 2×. The owner waived a real backing-scale transition for this gate. It remains unmeasured. |
| B2 | [Native jobs](verification/shell.md#m2-provisional-navigation), [fixed replies](verification/shell.md#native-fixture-replies) and [entry policy](verification/shell.md#offline-address-classification) cover stale delivery, stop, redirects, drafts, counts, history, failures and local denial. | [Native chrome](progress.md#provisional-addresses) now shows pending destinations on both hops. [Typed failures and retry](progress.md#trusted-retry-controls) preserve the old page and forward history. Provider controls, live reads and broker certificate failures need separate integration and gate review. |
| B3 | [Library](verification/shell.md#native-library) covers bookmark confirmation, rename, search and removal, plus [individual history deletion](progress.md#remove-one-history-entry). [In-memory transfers](verification/shell.md#m2-synthetic-transfers) and [AppKit](verification/shell.md#offscreen-action-workflows) cover sample choice, cancellation, retry, collision and reveal. [Reader controls](verification/shell.md#reader-action-controls) route synthetic clicks and clear the private shelf on close. | **Passed on fixtures.** [Visible Library, chooser and transfer controls](progress.md#attended-desktop-checks) ran on the Mac. OS quarantine and crash cleanup remain untested. Keep auto-open disabled. Real file authority requires owner direction and isolation. |
| B4 | [Decision tests](verification/shell.md#m2-foreground-decisions) and [AppKit](verification/shell.md#offscreen-action-workflows) cover attributed prompts, single use, refusal, stale clicks and mock handoff. [Reader controls](verification/shell.md#reader-action-controls) exercise tab selection, navigation, closure and simulated private focus changes. | **Passed on fixtures.** [Visible decisions and focus transitions](progress.md#attended-desktop-checks) ran on the Mac. Physical input provenance stays open, since the fixture button accepts only a test click. Keep pop-ups and external launches blocked. |
| B5 | [Four helper exits](verification/shell.md#signed-fixture-loss-and-recovery) exercise loading and idle loss, sibling input, explicit recovery and unclean relaunch. [Signed tab recovery](verification/shell.md#signed-tab-recovery) binds a premature renderer exit and idle launcher interruption to the reader displaying isolated pixels. | [Four launches](decisions/306-signed-restart.md) now exercise the same signed app and service pins, a sibling after loss and two unclean exits. A fresh process requires an explicit request. No in-place service reconnection or automatic restoration. |
| P1 | [Three signed launches](progress/2026-12-21-shell-integration.md#signed-profile-relaunch) plus [source review](m2-readiness.md#p1-application-destinations) account for the fixture profile, staging, saved tabs and captured streams. | No additional app-owned browsing log found. Repeat on changes to storage, restoration or diagnostics. No OS-wide claim. |
| P2 | [Signed clear and restart](verification/shell.md#signed-native-host), [Rust interruption](verification/shell.md#m2-fixture-records) and [uncertain writes](verification/shell.md#uncertain-library-writes) cover v1 replacement, stale refusal and unchanged newer or damaged records. [Single visits](decisions/076-history-removal.md) prune matching saved and closed tabs. | [Shared window clears](progress.md#clear-recently-closed-tabs) now revoke reopen entries. The [recorded-history case](progress.md#reopen-shortcuts-after-clear) exercises ⇧⌘T in both windows. Migration interruption is untested. [No migration exists](decisions/024-offline-profile.md#atomic-local-storage). Require interruption tests before introducing one. Never silently import old data. |
| S1 host | [Bundle checks](../Makefile) inspect signatures and direct frameworks. [Signed app review](progress.md#host-and-display-review) covers entitlements and dependencies. The [app access check](verification/shell.md#denials-in-the-shipped-app) loads the probe into the unchanged Browser.app. All six file, profile and loopback operations are refused at launch and after the full self-test, and all six succeed without the sandbox. | **Closed** for the offline app. Repeat on changes to entitlements, signing or launch. The probe stays outside the app. |

## M3 · Styled documents

[Verified subset](progress/2026-12-21-acceptance.md#styled-document-acceptance) on Linux and the development Mac.

| Case | Evidence |
| --- | --- |
| R3 | [Cascade](verification/rendering.md#m3-style-reproduction) and [90 color tests](progress/2026-12-21-acceptance.md#escaped-color-functions) |
| R4 | [Pinned widths](../crates/browser/src/reader/acceptance.rs), [inline edges](../crates/engine/src/styled/tests/fragments.rs), [pending images](../crates/engine/src/styled/tests/pending.rs) and [font metrics](verification/rendering.md#truetype-fonts) |
| R5 | [Retained DOM edits](progress/2026-12-21-acceptance.md#reader-acceptance-replay), [viewport replay](../crates/engine/src/paint/replay_tests.rs) and [generation rejection](../crates/browser/src/bridge/tests.rs) |
| R6 | [Split recovery](../crates/engine/src/html/fixtures.rs), [limits](../crates/engine/src/html/tests.rs) and [document handles](../crates/engine/src/html/dom.rs) |
| N1 | [Authored geometry, colors and navigation counts](../crates/browser/src/reader/acceptance.rs) and [isolated parity](../crates/protocol/tests/support/color.rs) |

## M4 and M5 · Shared isolation

For the M4 wire 3 and v4 composition, use the
[five-role evidence matrix](decisions/109-isolation-matrix.md) to trace
each measurement to its executable. The signed run verified grants and
delivery. The separate [composed access test](progress.md#composed-access-checks)
verified six denials in each of five instrumented roles in one ad hoc
signed bundle. The [development-signed run](progress.md#development-signed-access-checks)
repeated them on the bound renderer variant. Unmodified launches, active Stop and aggregate costs still
need evidence on the intended path. S1 host above stays scoped to the
ordinary reader.

[Recorded Mac probes](progress/2026-12-21-pipeline.md#raster-parity) used a distinct ad hoc signed
[test bundle](../tests/protocol-sandbox.sh) with only App Sandbox and only
libSystem linked directly. The [driver](../crates/protocol/examples/sandbox-check.rs)
could open both synthetic files read/write and reach its loopback listener.
The worker received six explicit permission denials for document and profile
read and write opens, loopback connect and bind. The same binary returned
layout, cancelled work, preserved a frame on failure and recovered manually.
[Two raster comparisons](progress/2026-12-21-pipeline.md#https-to-pixels) matched 7,372,800 RGBA
bytes each and link hits at 1024 × 1800. The original driver supplied the resource list. [Version 3](progress/2026-12-21-pipeline.md#isolated-discovery) now scans in a separate child.

- [ ] **S1 · Mac** Repeat denials through the real launch path for each applicable
  worker. Check broker authority separately. Review inherited descriptors,
  descendants, services and cross-document storage in the worker's own
  container. The [signed test](progress/2026-12-21-containment.md#worker-storage-probe) confirmed
  shared empty filenames even with file growth blocked.
  [ADR 038](decisions/038-renderer-storage.md) assesses tighter isolation.
  The [guest probe](progress/2026-12-21-containment.md#guest-storage-denial) denies host file
  and socket access. The [signed XPC control](progress/2026-12-21-containment.md#signed-host-isolation)
  renders through the interpreter. The [one-shot service](progress/2026-12-21-launcher.md#one-shot-signed-renderer)
  verifies six denials per returned frame. The measured relaunch delay rules
  this path out for production. Native rendering remains confined to
  compiled fixtures. Verify every public launch goes through this boundary.
- [ ] **S2** Extend [v1](verification/renderer.md#offline-fixture-ipc) and
  [v2](verification/renderer.md#offline-raster-worker) receiver tests to the integrated
  endpoints. Bind sender and authority independently of numeric IDs. Reject
  malformed, oversized, foreign or obsolete messages before allocation or
  mutation. Verify zero grants, history writes and frame changes on rejection.
  [Rust receipt checks](verification/shell.md#broker-receipt-freshness)
  cover the session boundary only. The [signed receiver checks](decisions/129-composition-access.md#signed-receiver-checks)
  cover a mismatched scan and skipped broker operation on an instrumented
  build. Keep descriptor provenance, complete malformed input coverage and
  the [Swift ownership controls](verification/network.md#packaged-broker) separate.
- [ ] **S3 · Mac** Extend [boundary tests](verification/network.md#decoded-body-budgets)
  across every applicable [ceiling](../SPEC.md#security) below, at and above.
  Extend [worker samples](verification/renderer.md#signed-worker-resource-samples)
  to concurrent shell and broker CPU, IPC, allocations and peak memory.
  [Signed page accounting](verification/network.md#signed-page-resources)
  covers a serial fixture, selected host copies and sampled parent heaps.
  [Paired accounting](verification/network.md#concurrent-signed-pages)
  tests two independent signed clients and a cancelled broker read.
  Verify shared-shell pressure, live bounds and child allocations separately.
  [Mixed images](verification/image-costs.md) filled the 128 MiB store.
  With [worker admission](decisions/068-image-admission.md) the three dense
  controls that exhausted fuel now match missing-image frames on Linux. Check
  other content and the remaining fuel for painting on target hardware.
  Exercise cancellation, visible failure and recovery under concurrent load.
  Record dependency review, OS, signing and outstanding release checks.

The [launcher study](progress/2026-12-21-launcher.md#offline-launch-study) demonstrates a way
to meet the 5 s deadline for a fixed raster. [Signing controls](progress/2026-12-21-launcher.md#launcher-identities)
exercise both XPC peers and the nested executable in a trusted test build.
The [marker control](progress/2026-12-22-isolation.md#launcher-storage-controls) verifies guest
denial of native storage shared across tabs. The [paint stop](progress.md#disposable-paint-cancellation)
covers a suspended partial fill and an explicit fresh replacement.
[Active packaged Stop](progress.md#active-packaged-stop) confirms child
termination after raster request delivery, and [packaged recovery](progress.md#packaged-recovery)
draws a fresh frame on the same launcher afterwards. Production identity, atomic
launch verification, concurrency, caller exit and interruption at an
identified decode or paint step remain open.
The [launch binding prototype](decisions/104-launch-binding.md) now shares
its verifier with an [opt-in v4 service](decisions/128-bound-raster.md).
The [v4 wait checks](decisions/151-raster-owner.md) confirmed forced
Stop and recovery during suspended paint on the ordinary service and
retirement on the bound service. The signed witness stayed connected
through loss of the sole lease writer. Require full peer loss coverage,
atomic binding and bounded forced termination with terminal per-child
usage on the same build. The v2 diagnostic
still requires a trusted, unchanged path. The v4 and broker services no
longer do.
The [service signing study](decisions/161-service-seal.md) separately
checks the responsible app and direct parent rules in signed metadata.
Keep message checks, atomic worker selection and terminal accounting
as independent obligations.
The [embedded XPC raster](decisions/169-xpc-raster.md) eliminates a
second lookup only for one synthetic operation. Peer checks and a
spent activation give no evidence of pre-entry selection, fresh exit
or process accounting. Keep S1–S3 open.
The [managed service review](decisions/184-service-contract.md)
found no documented combination of pre-entry selection, fresh execution
and terminal accounting for both roles in the evaluated services.
The [suspended child study](decisions/133-owned-launch.md) combined
dynamic validation with forced termination and per-child wait4 usage
on synthetic helpers. Other authorized senders can resume a stopped
process. Atomic launch binding remains open for both services.
The [single-use owner](decisions/141-atomic-owner.md) forks a copy of
a kernel-bound executable and forcibly stops a fixed worker. The
post-fork call limits exclude the real workloads. Forced owner cleanup
and live resource limits remain open.
The [cooperative release study](decisions/142-release-handshake.md)
observed zero early page reads even with a running synthetic helper.
The parent withheld all page bytes on refusal. These observations
depend on cooperative code and cannot establish identity before entry.
Ayan accepted the [worker contract](decisions/236-worker-contract.md) on
2026-12-23. Both offline services now use it. The parent, not the system,
selects the image, with the residual risk recorded there. This settles
the atomic selection requirement above for these two services. S1–S3
stay open for the items in this table.

| Gate | Shown on the signed offline path | Not shown |
| --- | --- | --- |
| S1 | Wrong hash, identifier, team and swapped files refused before any request. Workers get two pipes and null stderr. All six file and socket operations denied in the app, both services and both workers, and in an unapproved broker image woken early. | The denials use instrumented copies of each role. Storage shared inside a service's container stays open under [ADR 038](decisions/038-renderer-storage.md). An unapproved image in the renderer service, other macOS versions and the network child were not tested. |
| S2 | Changed version, tab, document, operation and length refused before a worker starts, between valid pages. Stale worker replies, skipped broker operations and late results refused. No frame returned on refusal. [78 malformed requests](verification/network.md#malformed-requests) to the signed broker service refused, with its records unchanged. | History writes on rejection are shown in the [trial app](verification/shell.md#trial-app-checks) only. |
| S3 | 3 CPU seconds and 256 MiB enforced per worker for both roles. Eight tabs through both services with a full origin, Stop and recovery. Sixteen documents and four pages at once on the owners. | No live limit on the total of all workers or on the shell and services. The [limits a page can reach](verification/shell.md#trial-app-checks) hold at and past their value on this path. Limits inside the parser, fonts and images were tested in the renderer alone. The final build is not chosen. |

A killed parent loses its worker's status and usage. The worker itself ends,
in every state tested, including while held.
[Native access checks](progress/2026-12-22-isolation.md#launcher-access-checks) cover external
synthetic files, profile records and IPv4 loopback on this route.
[Signed client packets](progress/2026-12-22-services.md#signed-renderer-requests) test exact
fixture admission on the second tab. [Bounded renderer pipes](progress/2026-12-22-services.md#bounded-renderer-pipes)
avoid archived renderer bodies. Sender and descriptor provenance still
need review for real deployments.

The [packaged build](verification/renderer.md#packaged-renderer) uses a
probe-free interpreter and checks three exact replies from fresh processes.
[Packaged tab delivery](progress.md#signed-renderer-tab-delivery) binds a
verified image to a current job across Stop and retained close.
The separate [v4 build](progress.md#offline-page-launcher) checks general
packet admission, typed failures and repeated active stops with compiled
inputs. Neither ad hoc client build check authenticates a publisher. Keep actual
host denials and production launch verification open.

## M4 · Static browsing

The [first signed live page](progress.md#reusable-https) passed after the
DNS fix. General browsing still needs the reusable broker and navigation
checks across sites.

The [signed offline broker](verification/network.md#signed-offline-broker)
checks a separate sandboxed service, identity mismatches and fixed HTML,
CSS and image receipts. [Service access checks](progress/2026-12-22-services.md#signed-image-receipts-and-access-checks)
cover external file and IPv4 loopback denials. The [child entry](decisions/061-broker-pictures.md#direct-child-controls)
checks the inherited offline sandbox separately. The [controlled broker](verification/network.md#controlled-broker-descriptors)
excludes an inheritable test writer at launch. [Rust stop checks](verification/network.md#controlled-broker-stop)
cover blocked reads and writes and retention of unconfirmed slots.
The [Rust wait checks](verification/network.md#broker-terminal-usage) cover
per-child usage and forced Stop against a synthetic child ignoring SIGTERM.
They leave atomic launch binding and signed integration open.
The [signed Rust owner check](verification/network.md#signed-rust-broker-owner)
covers forced Stop, lease loss and closed admission after failed cleanup.
[Signed broker Stop](progress.md#signed-broker-stop) checks a stalled
reply and explicit recovery on the same service. The separate
[packaged broker check](verification/network.md#packaged-broker) observed
the stalled child disappear after abrupt signed caller loss. This does
not prove its wait status or cover all phases. In the separate
[bound broker study](decisions/131-bound-broker.md), the controlled child
could ignore SIGTERM beyond the cleanup window. The ordinary service
still needs atomic launch binding with safe forced termination.
Review the production broker, descriptor provenance, inheritance and
service lifetime before public use.

| Case | Evidence in tree | Next check |
| --- | --- | --- |
| N2 | [Private document pipes](verification/network.md#controlled-broker-process) check delivery and stale replies. [Redirect peer checks](verification/network.md#redirect-peer-checks) exercise changed answers, a denied set and an incorrect connected address through the same pipes. [Broker tests](verification/network.md#controlled-broker) reject live intent, callbacks, submissions and bad peers. [IANA boundary tests](verification/network.md#special-purpose-addresses) cover literals and supplied DNS replies. [Controlled I/O](verification/network.md#controlled-connector) verifies the DNS source and numeric TCP pin in memory. [HTTPS](verification/network.md#controlled-https) uses supplied answers and trust. | Repeat redirects through the native shell and isolated broker. Require zero connections for denied answers, zero writes to mismatched peers and no fallback. Actual resolver, pinned connection and TLS identity together require the privilege review below. The [trial app](decisions/244-live-path-app.md) shows the first two sentences with compiled replies. Repeat on the final build. |
| N3 | [Scheduling and coding](../crates/resources/tests/broker.rs) cover deadlines, accounting and slot reuse. [Broker reply tests](verification/network.md#decoded-body-budgets) retain terminal HTTP budget failures. [Policy](../crates/resources/tests/static_policy.rs) rejects unsupported fields and checks [inert metadata](verification/network.md#static-response-policy) on 200 responses. | [Isolated assembly](verification/network.md#document-receipt-binding) covers stalls, wrong media, disallowed headers and local omissions. Check mid-decode cancellation and excess output through the signed workflow. Check underlying work stops, slots return, missing images stay local and no persistent HTTP cache appears. Stop, close, excess output and omissions pass through the [trial app](verification/shell.md#trial-app-checks). Cancellation inside one decode step was not isolated there. |
| B6 static | [In-memory delivery](../crates/protocol/tests/support/pipeline.rs) supplies HTML, CSS, three images and a localized 404. Worker discovery now runs in the test harness. The [portable session](progress.md#session-page-packets) verifies v4 bands and inline restrictions through synthetic services. The [combined signed client](progress/2026-12-22-presentation.md#combined-swift-build) checks the final URL and complete styled frame across both services. The [signed offscreen tab](progress/2026-12-22-presentation.md#signed-reader-presentation) displays the final address and pixels. No public shell browsing. | **Mac** Use a fresh synthetic profile and approved isolated transport. Read static documentation, verify discovered resources against policy and check visible origin, navigation and failures. Keep the M6 workflow separate. |

The [independent pre-trial review](decisions/102-trial-review.md)
rechecked IANA, Mozilla trust and dependency records at `0583628`.
[Path exclusions](decisions/103-certificate-status.md) cover all 15
fingerprints absent from the PEM exports. [Eight exact matches](decisions/126-issuer-review.md)
and the [DHL archive](decisions/127-issuer-seven.md) leave six DER gaps.
Fresh status, CT, audit coverage and signed
integration remain open. Repeat on the trial date. The clock did not move.
[Synthetic issuer status](decisions/112-issuer-status.md) covers one
exact fixture path per review. Both [retained public paths](decisions/143-status-bundle.md)
expired before the clock window. No real CRLs or durable rollback protection.

[Embedded CT counts](verification/network.md#embedded-ct-counts) exercise
policy arithmetic only. A [separate Linux test](verification/network.md#historical-ct-reference)
verified the three historical Amazon signatures. [Authenticated evidence](decisions/113-ct-model.md#authenticated-integration)
is still required on every hop. The [TLS veto](verification/network.md#public-certificate-admission)
prevents a session without it. The [offline SCT verifier](decisions/239-sct-verifier.md)
now checks signatures, log eligibility and counts, and one synthetic path
passed with signed CRLs as well. No ordinary build can construct
its log set. The [trial evidence](decisions/240-trial-evidence.md) route
exists offline with an empty bundle. Public issuer coverage, a reviewed
log set and end-to-end GET and redirect controls remain open.
The [first load list](first-load.md) puts all of these in order.
The [offline Apple evaluation](decisions/148-offline-trust.md) confirmed
the exact supplied Amazon chain, but returned no positive revocation
or CT evidence. The caller's sandbox cannot account for trust daemon
traffic or storage. The controlled refusal leaves production blocked.
A [separate Mac harness](decisions/150-mac-crypto.md) verified three
historical embedded signatures and two synthetic CRLs. No single public
path has authenticated fresh evidence of both kinds.
The [manual issuer check](decisions/159-issuer-check.md) can stage
metadata from supplied lists only. It cannot admit a path or a GET.
The [audit comparison](decisions/105-audit-scope.md) found no report
covering the exact candidate build. Recheck webpki support before February 24,
2027 even inside the root window. The [offline inventory](verification/network.md#audit-coverage)
now compares [unpacked sources](decisions/114-audit-evidence.md) too.
The [Apple release replay](decisions/139-apple-inputs.md) records
compiler inputs, the guest and 24 ring objects for isolated library
builds. It cannot establish signed linkage or close F03.

The [offline review of `f7572a4`](network-readiness.md) prioritizes the
remaining checks. It grants no authority and closes no acceptance case.

The [internal readiness review](m4-readiness.md) separates guest storage
denial from native authority and identifies open launch, timeout and
redirect checks at the reviewed revision.

The [development variant](decisions/168-team-seal.md) checks the
responsible app and direct parents by team and identifier. A positive
run cannot establish launch denial or atomic executable selection.
Keep the ordinary and identity-bound cleanup results separate.

### Personal self-audit

Ayan expects to be the only user. On December 22 he chose a thorough
[self-audit](decisions/149-personal-audit.md) in place of an independent
audit for personal browsing. Keep the review local, with no outside
engagement, source sharing or fees. The [current findings](self-audit.md)
are partial. All of the following must hold for the exact candidate.

1. Identify the source tree, targets, toolchain and OS, dependency and build
   inputs, flags, generated code, embedded guest, signed executables and
   entitlements by role. Explain differences from prior reviewed artifacts.
2. Trace each untrusted input through its authority checks to its effects.
   Review changed, uncovered and unsafe code, dependency support, licenses,
   advisories and mitigations. Include the five topics in step 2 below.
3. Record expected outcomes and actual positive and refusal results. Exercise
   stale, malformed and cancelled operations and prove recovery on the
   target. Distinguish test roles from shipped code and source checks from
   observed enforcement.
4. Resolve each material finding, link the fix and repeat the affected
   controls. Record remaining limits and a dated decision per boundary.
   Unknown coverage or a material unresolved risk blocks that path. Repeat
   after relevant changes and before activation. Retain F03 and S04.

The [private HTTPS browser](decisions/315-macos-trust.md) requires
webpki and system SSL server trust with positive CT and local revocation
checking. Disable both network fetch modes before calling Security.framework.
Keep the old offline study independent. The following publisher restrictions
apply to the [manual trial tool](decisions/160-trial-maintenance.md), which
may retrieve the CRLs of Root CA 3 and one [approved sister issuer](decisions/258-first-load-answers.md#sister-issuers) and Apple CT data with publisher review
materials. One pre-trial batch per 24 hours except for the
[single M01 retry](decisions/302-m01-scope.md) of the exact failed reservation. Keep the private
record outside browser profiles and require verified provenance, freshness,
reuse terms and rollback checks. No evidence enters the browser.
The CT list's age counts from [our own verified fetch](decisions/238-ct-freshness.md)
under Ayan's decision of 2026-12-23. The list expires after seven days
and cannot go back to a lower version. A stale list from Apple's host still
passes if its versions are not lower. The [offline tests](verification/network.md#ct-list-freshness)
use synthetic lists. [ADR 258](decisions/258-first-load-answers.md)
records the first reviewed batch and the owner's approval for private
copies. The [review entry](../maintenance/trial/review.py) pins the
Apple list, schema and policy. Amazon's policy page is no longer required.
The first batch produced no accepted snapshot.

- The [second batch](progress.md#certificate-exclusion-refresh) passed on the one approved retry.
  The [patched CT reader passed offline](progress.md#ct-schema-identity-and-state-revisions).
  Do not fetch again. Keep Norton unchanged. Only the [reviewed preparation
  conditions](decisions/307-preparation-review.md) can clear the stop for this one snapshot.
- Both revocation lists must pass their checks and remain inside their
  signed dates and the 24-hour fetch window. No extension at equality.
- [Conditional permission to sign](decisions/301-trial-signing-consent.md)
  applies only after the other prerequisites pass. A successful refresh
  alone cannot authorize packaging or a page load.
  The [runbook stop](trial-day.md#stop-here-today), final signed
  [inventory](verification/shell.md#signed-network-build-inventory)
  and [operator confirmation of the exact build](trial-day.md#operator) still apply.

### Before adding network privilege

1. [Ayan approved broker-only outbound access](decisions/036-broker-authority.md).
   Obtain direction before adding any further privileged capability under
   [the contributor rules](../AGENTS.md#verification-and-scope). The roadmap
   and test probes grant none. Update [SPEC first](../SPEC.md#development).
   Keep the offline app and renderers free of network entitlements. Only an
   isolated broker may open network connections. Never relax production
   policy for a test.
2. Verify URL, HTTP and TLS on controlled transports before connecting the
   broker. Before public use, require M2 and M3 acceptance, verified target
   isolation and the [M4 self-audit](#personal-self-audit) of
   [address exclusions and peer binding](decisions/016-resource-boundary.md#review),
   [TLS](decisions/020-tls.md), [trust and dependencies](decisions/054-broker-trust.md),
   [decoder costs](decisions/065-image-costs.md) and
   [response policy](decisions/022-offline-broker.md) including the
   [metadata assumptions](decisions/041-inert-metadata.md#threat-review).
   The [static response review](decisions/070-static-response-review.md#remaining-blockers)
   identified two gaps at `777a895`. The [GET check](progress.md#blocked-ports)
   now rejects restricted ports and the [stylesheet check](progress.md#integrity-metadata)
   omits unverified links before lookup. The [controlled pipeline](progress.md#static-document-admission)
   covers both. Repeat on the intended public path before activation.
   Record N2–N3, S1–S3 and B6 static before claiming M4. Missing evidence
   keeps the gate closed.
3. Enforce [F01–F04](../SPEC.md#networking) and [A03](../SPEC.md#architecture).
   Only deliberate public HTTPS GET documents and same-origin styles and
   images. Use a fresh sandboxed renderer per document. Strip fragments,
   reject local, private, link-local and loopback destinations, check every
   answer, pin the checked numeric peer and repeat on every same-origin
   redirect. Reject origin changes. Verify chain, name, time and protocol
   state with audited primitives and certificate validation. Fail closed.
4. Apply Fetch, CSP and mixed-content restrictions before loading. Block
   unsupported required policies. Keep [S03 limits](../SPEC.md#security),
   cancellation and per-hop checks.
   No credentials, cookies, client certificates, frames, scripts, uploads,
   downloads, persistent HTTP cache, automatic retries or fallback.
   The static path excludes scripts even after the
   [separate approval](decisions/272-inline-script-policy.md).
   Distribution needs S04 and owner approval.

The [signed composition](decisions/096-signed-pages.md) exercises both
controlled services and the Rust session in one profile-free client.
It does not close B6, authorize a public load or replace the physical
display check. Keep the app path, simultaneous pressure and launch
integrity checks separate.

## M5 · Offline interaction

The owner approved public JavaScript on 2026-12-26. The first load
remains [static](decisions/293-static-script-guard.md) and needs final
approval of the exact page and build. All public execution stays off.

| Gate | Offline study | Still required for public scripts |
| --- | --- | --- |
| S1 | [Signed worker](verification/script.md#signed-inline-worker-study), [running identity](verification/script.md#inline-worker-identity), [launch pipes](verification/script.md#inline-pipe-inheritance) and [stream checks](verification/script.md#inline-stream-checks) | Authenticate the actual sender and worker on the browser route. Repeat denials and verify storage isolation on the final signed build. |
| S2 | [Policy](decisions/272-inline-script-policy.md), [document](decisions/273-script-document.md), [handoff](verification/script.md#inline-script-handoff) and [destination](verification/script.md#inline-frame-destination) | Bind the real policy source to private endpoints. Verify stale replies, authority and host state on rejection through the actual owner. |
| S3 | [Reserved VM](decisions/224-vm-queue.md), [terminal usage](verification/script.md#inline-worker-accounting), stop during [opening](verification/script.md#stopping-an-inline-opening) and [reply](verification/script.md#stopping-an-inline-reply) | Verify live and combined limits, cancellation, caller loss and recovery in the intended application. |

These are study procedures. See the [progress log](progress.md) for
the actual trees tested. The signed study uses synthetic documents
and an ad hoc identity. It does not establish production launch.

Ayan approved a [read-only local file grant](decisions/235-local-file.md)
on 2026-12-23. It covers one HTML file he picks and nothing else. It does
not close S1–S3 for public pages or enable public scripts. Its [signed
checks](progress.md#open-file-package) pass on the Mac. A person has yet to
use the real open panel.

[Signed script checks](verification/script.md#m5-script-experiments) use a separate
test worker with compiled cases and fixed exit statuses. Keep the reader
disconnected from scripts. Verify isolation before executing fixture scripts.

| Case | Evidence in tree | Next check |
| --- | --- | --- |
| J1 | [Event fixture](../crates/script/src/page.rs) checks dispatch, prevention, promise and timer order, text and pixels at selected checkpoints. [DOM actions](verification/script.md#offline-dom-actions) exercise listener removal, nested dispatch and class-driven restyling. [Keyboard and input events](verification/script.md#synthetic-keyboard-and-input-events) check synthetic editing and nested timeouts. The [MDN form](progress.md#offline-mdn-page) and [delegated clicks](progress.md#mdn-event-delegation) check current and stale edits on repeated loads. [Sessions](verification/script.md#script-sessions) deliver one frame per task to the current document only. The [catalog](verification/script.md#catalog-session) adds repeated selection, preview cancellation and late input checks. | **Closed** for compiled fixtures. Repeat when a fixture or the message changes. |
| J2 | [Supervisor](../crates/script/tests/supervisor/mod.rs) kills a stall and exercises exhaustion. [Measured limits](verification/script.md#script-limits-in-bytes-and-time) cover stack and heap bytes, interrupt latency and VM queue entries. [Native navigation](verification/script.md#native-script-navigation) stays responsive and refuses late callbacks and frames. | **Closed** for compiled fixtures. Internal jobs can pass 1,000 entries before the VM stops. [Two patterns](decisions/034-job-admission.md) also avoid the observer, and up to 1,000 of their jobs can run before the task fails. Arbitrary scripts still need [VM-level admission](decisions/034-job-admission.md). |
| J3 | [Worker assertions](../crates/script/src/requests.rs) compare GET and POST bytes, local denials, replacement and deferred fetch. The [Mac observer](verification/script.md#mac-request-observation) counts zero sockets, body writes and IPC transfers. Reload, history and recovery begin with no submission. | **Closed** for compiled fixtures. |
