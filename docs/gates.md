# Single-engine gate checklist

At `b50d887`, M1 has [Mac evidence](progress/2026-12-21-baseline.md#offline-reader).
M2 and M3 can advance independently. M4 needs both. M5 needs M3.
M3 subsequently passed the controlled checks. M2, M4 and M5 remain open. Use [the spec](../SPEC.md#milestones) for requirements
and the [verification guide](verification.md#recording-results) to record each
result on the revision tested. **Mac** means a logged-in Apple Silicon target.
Use synthetic inputs and temporary profiles throughout. Ayan must approve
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

| Case | Evidence in tree | Next check |
| --- | --- | --- |
| B1 | [Shell](../crates/platform-macos/ShellChecks.swift), [shortcut](../crates/platform-macos/ShortcutChecks.swift) and [text](../crates/platform-macos/TextChecks.swift) checks use offscreen windows. | **Mac** Exercise two visible windows by keyboard, including focus after background changes, private reopen refusal, find, clipboard, wrapped links with VoiceOver and zoom across displays. |
| B2 | [Reader and native checks](verification/shell.md#m2-provisional-navigation) cover delayed A after B, Esc, stop, denial and background delivery. [Native fixture replies](verification/shell.md#native-fixture-replies) count dispatches and commits across redirects, drafts, rejection, typed failures and history. [Offline address checks](verification/shell.md#offline-address-classification) classify HTTPS and one-call search intent. Only fixtures dispatch. [Broker receipts](progress/2026-12-21-pipeline.md#controlled-broker-receipts) run separately. | **Mac** Verify visible provisional and committed origin indicators and repeat submission denials. Provider controls, live reads and actual broker certificate failures still need integration and gate review. |
| B3 | [Library controls](verification/shell.md#native-library) exercise bookmark edits, search and confirmation offscreen. [In-memory transfers](verification/shell.md#m2-synthetic-transfers) cover a scoped chooser, safe destinations, progress, cancellation, collisions and metadata-only reveal. [Offscreen AppKit](verification/shell.md#offscreen-action-workflows) drives both sample choices, cancellation, retry and collision through Rust. | **Mac** Verify visible bookmark controls and the synthetic chooser and transfer lifecycle through the shell. OS quarantine and crash cleanup remain untested. Keep auto-open disabled. Real file authority requires owner direction and isolation. |
| B4 | [Offline decisions](verification/shell.md#m2-foreground-decisions) exercise origin and capability, default denials, single use and revocation. [Offscreen AppKit](verification/shell.md#offscreen-action-workflows) checks ordinary and private prompts, stale clicks and inert handoff. | **Mac** Verify visible prompts, genuine input provenance and revocation through the shell, including background and private windows. Keep pop-ups blocked and external actions disabled. |
| B5 | [Signed fixture exits](verification/shell.md#signed-fixture-loss-and-recovery) gate native jobs on loading and idle helpers, check sibling input, stale delivery, manual reload and lazy relaunch. [One-shot XPC tests](progress/2026-12-21-launcher.md#one-shot-signed-renderer) cover separate renderer loss and stop. | **Mac** Repeat with the shell owning an isolated renderer and consuming its actual frames. Verify production interruption and review after unclean quit. The [test helper](decisions/057-host-recovery.md) has a separate driver and never supplies host pixels. |
| P1 | [Signed profile relaunch](progress/2026-12-21-shell-integration.md#signed-profile-relaunch) checks the same fixture in ordinary and private windows, private teardown and reopen, no marker in ordinary records, staging or captured streams and lazy selection after restart. | **Mac** Review any other application log or persistence destinations before claiming full coverage. No system log inspection. |
| P2 | [Three signed launches](verification/shell.md#signed-native-host) cover clear during save, stale refusal, an abandoned complete stage and unchanged damaged and newer files. [Rust tests](../crates/browser/src/profile/storage/restart.rs) exit either side of rename and force a final sync error. [Native recovery](verification/shell.md#uncertain-library-writes) injects the corresponding Swift error after commit and checks explicit reload without replay. | Migration interruption remains untested. [No migration exists](decisions/024-offline-profile.md#atomic-local-storage). Test interruption before introducing one. Never import old data silently. |
| S1 host | [Build checks](../Makefile) inspect signature and direct frameworks. [Host tests](progress/2026-12-21-records.md#signed-host-checks) now run a second signed identity with matching entitlements and six permission denials. | **Mac** Inspect signed app entitlements and dependencies, then verify unauthorized file, profile and network denial with positive controls through the actual host. Pair with B5. |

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
- [ ] **S3 · Mac** Extend [boundary tests](verification/network.md#decoded-body-budgets)
  across every applicable [ceiling](../SPEC.md#security) below, at and above.
  Extend [worker samples](verification/renderer.md#signed-worker-resource-samples)
  to concurrent shell and broker CPU, IPC, allocations and peak memory.
  [Signed page accounting](verification/network.md#signed-page-resources)
  covers a serial fixture, selected host copies and sampled parent heaps.
  Verify live bounds, child allocations and aggregate pressure separately.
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
Production identity, atomic launch verification, concurrency, mid-decode
stop and caller-driven interruption of a running paint remain open.
[Native access checks](progress/2026-12-22-isolation.md#launcher-access-checks) cover external
synthetic files, profile records and IPv4 loopback on this route.
[Signed client packets](progress/2026-12-22-services.md#signed-renderer-requests) test exact
fixture admission on the second tab. [Bounded renderer pipes](progress/2026-12-22-services.md#bounded-renderer-pipes)
avoid archived renderer bodies. Sender and descriptor provenance still
need review for real deployments.

## M4 · Static browsing

The [signed offline broker](verification/network.md#signed-offline-broker)
checks a separate sandboxed service, identity mismatches and fixed HTML,
CSS and image receipts. [Service access checks](progress/2026-12-22-services.md#signed-image-receipts-and-access-checks)
cover external file and IPv4 loopback denials. The [child entry](decisions/061-broker-pictures.md#direct-child-controls)
checks the inherited offline sandbox separately. Review the production
broker, descriptor inheritance and service lifetime before public use.

| Case | Evidence in tree | Next check |
| --- | --- | --- |
| N2 | [Private document pipes](verification/network.md#controlled-broker-process) check delivery and stale replies. [Broker tests](verification/network.md#controlled-broker) reject live intent, callbacks, submissions and bad peers. [IANA boundary tests](verification/network.md#special-purpose-addresses) cover literals and supplied DNS replies. [Controlled I/O](verification/network.md#controlled-connector) verifies the DNS source and numeric TCP pin in memory. [HTTPS](verification/network.md#controlled-https) uses supplied answers and trust. | Repeat changed-answer and redirect cases across shell and broker. Count zero connections on rejection and verify no fallback. Actual resolver, pinned connection and TLS identity together require the privilege review below. |
| N3 | [Scheduling and coding](../crates/resources/tests/broker.rs) cover deadlines, accounting and slot reuse. [Policy](../crates/resources/tests/static_policy.rs) rejects unsupported fields and checks [inert metadata](verification/network.md#static-response-policy) on 200 responses. | Drive stalls, cancellation during decoding, excess output, wrong media and unsupported policy through integrated loading. Check underlying work stops, slots return, missing images stay local and no persistent HTTP cache appears. |
| B6 static | [In-memory delivery](../crates/protocol/tests/support/pipeline.rs) supplies HTML, CSS, three images and a localized 404. Worker discovery now runs in the test harness. The [combined signed client](progress/2026-12-22-presentation.md#combined-swift-build) checks the final URL and complete styled frame across both services. The [signed offscreen tab](progress/2026-12-22-presentation.md#signed-reader-presentation) displays the final address and pixels. No public shell browsing. | **Mac** Use a fresh synthetic profile and approved isolated transport. Read static documentation, verify discovered resources against policy and check visible origin, navigation and failures. Keep the M6 workflow separate. |

The [offline review of `f7572a4`](network-readiness.md) prioritizes the
remaining checks. It grants no authority and closes no acceptance case.

The [internal readiness review](m4-readiness.md) separates guest storage
denial from native authority and identifies open launch, timeout and
redirect checks at the reviewed revision.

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
   isolation and independent M4 reviews of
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
   downloads, persistent HTTP cache, automatic retries or fallback. Public
   scripting needs separate approval. Distribution needs S04 and owner approval.

## M5 · Offline interaction

[Signed script checks](verification/script.md#m5-script-experiments) use a separate
test worker with compiled cases and fixed exit statuses. Keep the reader
disconnected from scripts. Verify isolation before executing fixture scripts.

| Case | Evidence in tree | Next check |
| --- | --- | --- |
| J1 | [Event fixture](../crates/script/src/page.rs) checks dispatch, prevention, promise and timer order, text and pixels at selected checkpoints. | Retain those assertions through isolated fixture input and task-boundary rendering. Verify dirty work reaches only the current document. |
| J2 | [Supervisor](../crates/script/tests/supervisor/mod.rs) kills a stall and exercises exhaustion. It [replaces a worker](progress/2026-12-21-script.md#navigation-during-a-timer) during a timer and checks fresh pixels. [A secondary promise budget](decisions/034-job-admission.md) catches mixed async bursts. [Budget probes](progress/2026-12-21-script.md#script-budget-boundaries) cover clock comparisons, allocation requests and adjacent recursion depths. | Measure actual stack and heap byte boundaries, interrupt latency and VM-level pending-job limits. **Mac** Repeat through native navigation and verify shell responsiveness and rejection of late callbacks and frames. |
| J3 | [Worker assertions](../crates/script/src/requests.rs) compare GET and POST bytes, local denials, replacement and deferred fetch. [Reopens and failed comparisons](progress/2026-12-21-script.md#silent-request-comparisons) check silent output with Linux syscall counts. | **Mac** Observe the actual fixture run for zero socket opens, body writes or IPC transfers. Verify reload, history and recovery never replay a submission. Keep observations free of body data. |
