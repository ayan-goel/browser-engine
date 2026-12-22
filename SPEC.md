# Browser Engine specification

**Revision 0.35-entry-policy.1 · 2026-12-22 · One Rust engine on Apple Silicon macOS**

[Milestones](#milestones) · [Component guides](#component-guides) · [Design](#design) · [Rendering](#rendering) · [Networking](#networking) ·
[Security](#security) · [Verification](#verification) · [Revision record](#revision-record)

## Goals

- **G1** Own the entire path from document bytes to interactive pixels.
- **G2** Browse documentation, articles and applications in one desktop browser.
- **G3** Keep the origin, loading state, privacy mode and failures visible.
- **G4** Make intermediate representations, compatibility gaps and costs reproducible.

The owner authorized incremental implementation. Every document uses our engine.
No alternate renderer, system HTML view, fallback navigation or hosted service.
Extensions, sync, DRM, password management, other platforms and a new JS VM are out
of scope. [ADR 013](docs/decisions/013-one-engine.md) records the ownership boundary.

## Milestones

M1 and the [M3 controlled subset](docs/progress/2026-12-21-acceptance.md#styled-document-acceptance)
passed on the development Mac. M2 remains open. M2 and M3 are independent after M1.
Later components may be tested offline in isolation. A gate passes only with
recorded [acceptance evidence](docs/verification.md) and its prerequisites.

| Gate | Requires | Result | Cases |
| --- | --- | --- | --- |
| M0 Design | Owner direction | Current contract, decisions and working verification guide | D0 |
| M1 Reader | M0 | Read two bundled pages, resize, scroll, activate links and traverse history | R1–R2 |
| M2 Browser shell | M1 | Native tabs and windows, private sessions, navigation, history, recovery and keyboard access on fixtures | B1–B5, P1–P2, S1 host |
| M3 Styled documents | M1 | CSS, boxes, inline flow, original image and font decoders, glyph rasterization, paint and hit testing | R3–R6, N1 |
| M4 Static browsing | M2, M3 | Isolated renderer and broker, reviewed HTTPS GET path and static browsing workflow | N2–N3, S1–S3, B6 static |
| M5 Interactive fixtures | M3 | Isolated offline JS, events, DOM updates, forms and in-memory fetch | J1–J3, S1–S3 |
| M6 Compatibility | M4, M5 | Standards corpus, performance baseline, reviewed feature increments and everyday workflow | X1–X2, B6, regressions |
| M7 Browser design | M6 | Distinctive, polished chrome verified against reviewed mockups | D1, B1–B6 |

**Order of work.** Preserve the reader while completing the remaining shell checks.
Verify CSS values before flow, decoded pixels before image placement and glyph
bounds before rasterization. Exercise URL, HTTP and TLS against controlled
transports before connecting the broker. Verify sandbox restrictions before
enabling remote content or isolated script execution. Public scripting requires
separate approval. Distribution requires S04 and owner approval.

## Design

**D01.** The window, tabs, address bar, menus, settings, new-tab page and error
pages must look distinctive, beautiful and polished as one browser. Avoid generic
AI-default styling. Before UI work, read and apply `frontend-ui-engineering` and
use `blob:designs` for mockups. Study real browsers and design systems, mock
multiple options before building and compare the result with screenshots.
Schedule the full visual redesign for M7. Keep current work focused on the engine.
The M2 [Library review](docs/progress/2026-12-21-records.md#native-offline-library) compares
Chrome's local managers and AppKit controls with two fixture mockups.
The [offscreen action review](docs/progress.md#offscreen-action-workflows)
covers test-only approval, sample selection and transfer controls.

## Browser behavior

- **B01–B03** Trusted chrome owns tabs, committed address, Back, Forward, reload,
  stop and focus. Keep independent draft, viewport, scroll and zoom per tab.
  Support ⌘T/W, ⇧⌘T for eligible normal tabs, ⌘N, ⇧⌘N, ⌘L, ⌘R, Esc and ⌘[ / ⌘].
  Close a window with its last tab. Background tabs cannot take focus.
  Keep one closed, fragment-free fixture tab in the same ordinary window.
  Private windows never retain closed tabs. Disable native window restoration.
  Show the committed address on blur and resume a per-tab draft with ⌘L.
  Esc and submission discard the draft.
- **B04–B05** Expose ordered accessible text and link actions, keyboard focus,
  selection, copy, paste, ⌘F find in both directions and ⌘+/−/0 zoom. Browser
  shortcuts take priority. Clear matches on navigation.
- **B06–B09** Parse addresses locally. Bare hosts use HTTPS. Reject unsupported
  schemes, credentials and malformed URLs without searching. Only submit a search
  on Enter with an opted-in HTTPS provider. In the [offline classifier](docs/decisions/072-entry-policy.md),
  ignore edits and recognize only plain multiword queries. Keep the provider
  opt-in local to one ordinary submission. Never construct a search URL or
  send a query. The reader has no provider and opens only bundled pages.
  Preserve drafts during redirects.
  Show provisional destinations separately. Commit content and origin together.
  Preserve history on failure, branch on successful reads, reuse fragments, replace
  on reload and never resubmit a form. Show actionable trusted errors without
  certificate bypasses or automatic retries.
- **B10–B11** Search, rename and remove bookmarks. Search and clear history.
  File transfers remain gated until isolated. Require explicit chooser, intent,
  safe names, quarantine, collision refusal, progress, cancellation, partial cleanup
  and reveal without automatic opening. Exercise these on synthetic inputs first.
- **B12–B13** Deny unsupported, background and unsolicited requests. Attribute
  one-time grants to origin and capability. Revoke on navigation or closure.
  Cancel on stop. Isolate renderer failure to its tab, offer manual recovery,
  review after unclean exit and prevent crash loops.

## Navigation

**N01–N02.** Use stable, non-recycled tab, document and request identities.
Provisional loads retain the old commit. New generations retire pending work.
Check identity before accepting redirects, responses, titles, writes or frames.
Commit only a prepared replacement. Preserve the prior page on precommit failure.
Invalidate work on close, including a tab retained for reopening. Treat an
HTTP error separately from transport failure. Prepare native fixture replacements
off the main thread. Esc with page focus stops a pending replacement. Keep
same-document moves local and publish only a current result on the main thread.
See the [shell contract](docs/contracts/shell.md) for queue limits.
In a separate native test build, bind fixed synthetic redirects and certificate,
HTTP and transport failures to dispatched fixture jobs. Count document dispatches
and history commits on the reader. Keep the app free of these test controls.

**N03–N05.** Only exact bundled destinations resolve before M4. Address
submission accepts a relative or absolute fixture reference up to 4,096 UTF-8
bytes. Trim outer spaces, reject control characters and never treat address
text as a command. Reserve bundled filenames, fragments and explicit relative
paths for fixture lookup. Classify a bare host before normalizing its path
so parent segments cannot turn it into a fixture. Deny other destinations
locally and visibly. No automatic retries, engine switching or
credential transfer. A denied action issues zero requests. Previous switch
preferences and method conversion rules are retired.

## Architecture

**A01–A03.** Swift owns native windows, controls, input and graphics presentation.
Rust owns navigation and document algorithms. One mutable document owner produces
immutable snapshots. Keep blocking I/O and expensive decoding off the UI thread.
Bound queues and coalesce obsolete resizes without reordering navigation or input.
Trusted bundled fixtures may run in process. Public documents require a fresh
sandboxed renderer per document and broker-only networking. Validate version,
sender, authority, IDs, sizes, offsets and variants before allocation or mutation.

The [renderer contract](docs/contracts/isolation.md) requires fresh Wasmi
instances with zero imports for isolated rendering. Ayan approved Wasmi
only for that boundary. Native document processing stays restricted to
trusted bundled fixtures.

For the separate [offline launch study](docs/contracts/isolation.md#renderer-isolation-and-ipc),
require both XPC directions to enforce the local build's signing identities
before processing messages. Verify the nested raster executable against
its signed parent’s pin before every spawn. Reject mismatches without a
frame. Ad hoc checks assume a trusted, unchanged test bundle and confer
no distribution or public loading authority.
For rows 28–30 only, forward the signed client's bounded discovery and
raster packets after exact comparison with the launcher's signed fixtures.
Refuse wrong roles, sequence, sizes or bytes before spawning. Foundation
decodes the packet before these checks, so keep both peers test-only.

For the [offline broker study](docs/decisions/058-broker-service.md), bind
both XPC peers and check the nested controlled broker before each launch.
Keep the host and service under distinct App Sandbox identities without
grants. Only the service may launch the sandbox-inheriting example. Accept
fixed synthetic operations on one serial connection. Require bounded
generation-bound replies, exact final URLs, media and bytes for the color
page, stylesheet and PNG, JPEG and GIF, local 404 recovery and retirement
on cancellation. [Both study builds](docs/decisions/061-broker-pictures.md)
must check six external file and loopback denials before opening a tab.
Fix the caller identity and tab at build time. Reject a mismatch between
the service and bridge tab before startup succeeds. No browser integration,
live resource loads or extra privileges.

## Rendering

- **R01–R03** Decode UTF-8 incrementally with BOM, replacement and newline
  normalization. Reject unsupported encodings. Separate tokenizer and tree builder.
  Handle attributes, references, comments, doctype, raw text, void tags, implied
  structure, paragraph closure and malformed input with bounded progress.
  Preserve unknown children. Document-scoped handles reject stale nodes. Maintain
  reciprocal parent and child order, no cycles and explicit mutation invalidation.
- **R04** Keep headings, lists, emphasis, preformatted text, whitespace collapse,
  line wrapping, keyboard links and fragment targets. Never expose script or
  metadata source. The original reader resolves index.html and guide.html under
  `fixture://reader/` and preserves history and scroll on failed navigation.
- **R05** Tokenize embedded, linked fixture and inline CSS. Match type, universal,
  class, ID, compound, list, child and descendant selectors. Resolve origin,
  importance, inline style, specificity, order, inheritance, initial values and
  relative units. Recover at declaration boundaries. Invalid selectors cannot
  broaden a match. Follow the [cascade](https://www.w3.org/TR/css-cascade-5/).
- **R06** Normal block, inline, hidden and anonymous line boxes. Content width,
  auto sizing, explicit height, margins, borders, padding, background, color,
  family, size, weight, line height, decoration and whitespace. Resolve px, em,
  rem and percentage widths. Collapse ordinary sibling margins. Verify empty
  blocks, overflow, long words and fragmented inlines. Defer floats, tables,
  positioning, complex collapse, Flexbox, Grid and vertical writing.
- **R07** Parse TrueType/OpenType and rasterize glyph outlines here. Start with
  Latin shaping and measured fractional advances. Pin fonts, preserve clusters
  and test fallback. Only complex shaping may use a library such as rustybuzz.
  Implement PNG, GIF and JPEG decoding here. WebP and AVIF may use libraries.
  Respect image budgets, reserve declared space, derive missing dimensions from
  intrinsic ratio, reflow on discovery and expose alt text on failure.
  In the controlled interpreted v2 renderer only, [preflight image work](docs/decisions/068-image-admission.md)
  and cumulative pixels before expansion. On refusal use the missing-image
  path and continue layout. Preserve native decoding and all S03 ceilings.
- **R08–R09** Generate ordered rectangles, borders, images, glyphs and clips.
  Use a CPU painting path. Store the effective intersection of ancestor clips
  per display item. Hit test that same list in reverse, respecting both the
  viewport and the item clip.
  Reader zoom is 50–300% in 10 point steps. Store scroll in CSS pixels, reflow
  at logical width divided by zoom and transform pointer input once. macOS owns
  backing scale. Scroll without parsing. Compare recolor, text edit, resize and
  scale changes with full recomputation. Reject obsolete frames.

## Networking

**Owner authorization · 2026-12-21, 20:50 ET.** Only a separately
sandboxed broker may receive outbound access. Limit use to DNS and deliberate
user-initiated public HTTPS GET documents with same-origin CSS and images.
Keep the shell, renderer and script worker offline. Exclude logins, form
submissions, public scripts and downloads. [ADR 036](docs/decisions/036-broker-authority.md)
requires verified isolation, including removal of cross-document storage,
before public loading. This approval does not open the gate.

- **F01** Implement URL parsing, canonical origins, reference resolution, request
  identity, policy and cancellation here. Strip fragments on the wire.
- **F02** Initially admit only deliberate public HTTPS GET documents and same-origin
  styles and images after M4 review. No credentials, cookies, client certificates,
  frames, scripts, uploads or downloads. Reject local, private, link-local and
  loopback addresses. Deny every [reviewed IANA special-purpose prefix](docs/decisions/052-special-addresses.md)
  for both URL literals and DNS answers, including globally reachable entries.
  Check all answers and pin the connection to a checked address.
  Recheck every redirect and reject origin changes.
- **F03** Implement the scheduler, HTTP framing, decompression and TLS 1.3 handshake
  and records here. Use audited libraries for **all cryptographic primitives and
  certificate validation**. Verify chain, hostname, time and protocol state.
  Fail closed. For ordinary offline broker tests, use only the
  [reviewed Mozilla subset](docs/decisions/056-trust-filter.md)
  and reject a changed trust set before ClientHello.
  Prioritize documents, critical CSS then visible images. Bound
  concurrency, deadlines and bodies. Localize subresource failures.
- **F04** No persistent HTTP cache initially. Enforce applicable Fetch, CSP and
  mixed-content restrictions before loads. Reject Fetch bad ports before DNS.
  Block unsupported required policies. Omit linked sheets whose integrity
  metadata cannot be verified.
  In [controlled responses](docs/contracts/transport.md), validate any redirect
  media declaration before the next hop. Reject HTML and CSS with a UTF-16
  byte order mark before releasing text to the UTF-8-only path.

## Scripting

**J01–J03.** Embed QuickJS through rquickjs in an isolated offline process.
Own DOM bindings, node lifetimes, event capture/target/bubble, preventDefault,
task and promise ordering, timers, dirty rendering, text inputs, URL-encoded
forms and fixture fetch. Start with classic inline scripts, ID lookup, text
content, attributes, create, append and remove. No modules, privileged globals,
native filesystem, process or network APIs. Interrupt over-budget tasks, enforce
an independent watchdog and retire old callbacks and roots on navigation.

## Data

**P01–P04.** Separate normal local records from private in-memory state.
Opt-in lazy restoration, no remote suggestions or telemetry. Never persist
credentials, submissions, sensitive URLs, private activity or page bodies.
Strip queries and fragments from automatic visits. Omit sensitive titles and
redaction-dependent restores. Confirm exact bookmarks. Clear history, site
data, preferences and transfers independently, invalidate pending writes,
discard private state on final close, recover transactions and never overwrite
a damaged or newer profile. Do not migrate the retired host's data silently.

## Security

**S01–S02.** Treat bytes, titles, filenames, records and IPC as untrusted.
Only trusted shell actions confer authority. Test denial of file, profile and
network access on the target OS. Process separation alone is insufficient.
Disabled capabilities stay disabled if isolation cannot be demonstrated.

**S03.** Fail visibly at limits. Test below, at and above each boundary.

| Resource | Initial ceiling |
| --- | --- |
| Fetch | 5 redirects, 10 s to headers, 30 s total, 8 concurrent per document, 16 overall |
| Bodies | 8 MiB encoded, 16 MiB decoded per resource, 64 MiB decoded per document |
| Images | 16 million pixels each, 128 MiB live decoded buffers per document |
| HTML | 100,000 nodes, depth 256, 256 attributes per tag, 1 MiB per token |
| Font | 8 MiB per face, 4,096 Unicode scalars per run, 0 < size ≤ 512 px |
| Outlines | 12 glyph levels, 16,384 glyph visits and 262,144 points per run |
| Fixture paint | 33,554,432 pixels per frame, 512 cached runs and 16 MiB of text and coverage per painter |
| Font raster | 4,194,304 pixels, 262,144 segments, 1,048,576 crossings (65,536 per glyph) and 67,108,864 sample writes per run |
| Fixture IPC v1 | 32-byte header, 16 KiB HTML plus 1–4,096 CSS px width, 64 KiB reply payload, absolute geometry up to 1,048,576 CSS px, 5 s worker runtime |
| Fixture IPC v2 | 32-byte header, 1 MiB request payload including 16 KiB HTML and up to 64 named resources, 256-byte names and link targets, 1–2,048 px per axis, 16 MiB RGBA plus dimensions and 64 KiB for up to 1,024 hit regions, 5 s worker runtime |
| Offline DNS | 4,096 bytes and 64 answers per message, 8 CNAME links per chain, 16 compression jumps and 255 expanded wire bytes per name, 63 bytes per label |
| macOS fixture worker (v1–v3) | 3 CPU seconds per process, 256 MiB sampled resident memory, 5 s wall deadline |
| Controlled broker IPC v2 | 32-byte header, 8 KiB each for initial and final URLs, 256-byte references, one active exchange and 64 subresource attempts per child, 16 KiB HTML, 64 KiB CSS per reply, 1 MiB total delivered bodies, 5 s per exchange |
| Script | 64 MiB heap, 512 KiB stack, 100 ms per task including microtasks, 1,000 pending timers or jobs |

Apply Darwin CPU limits before handling input. The driver rejects a worker
on a resident sample above the ceiling or a task query failure. If Darwin
reports the task gone, still require clean exit within the deadline.
This test watchdog samples at nominal 5 ms intervals and can miss brief
overshoots. Its private Darwin query is unsuitable for production. Require
a supported mechanism with equivalent limits before public activation. Keep public input disabled. See [ADR 035](docs/decisions/035-worker-limits.md).

For the [signed color-page study](docs/decisions/069-page-resources.md)
only, reject missing readings or a run above 3 aggregate CPU seconds,
512 MiB combined RSS high-water marks, 256 MiB sampled parent heap,
16 MiB accepted bulk traffic or 32 MiB counted host buffers. Keep the
existing process, message and deadline limits. These study checks do
not establish live limits or concurrent coverage.

Measure aggregate CPU, IPC, allocation and peak memory on target hardware before
public use. **S04.** Track dependency provenance, licenses, updates and OS support.
Require signing, notarization, rollback and security reporting before distribution.

On macOS, require a zero hard file growth limit in the fixture worker
before any request or probe. Fail closed on setup error. In the test build
only, try a one-byte extension and check visibility of the empty marker
across two launches. Clean up only that synthetic marker. Shared metadata
or storage remains a blocker for public documents.

## Verification

**V01–V04.** Compare tokens, tree, computed style, geometry, display lists, pixels
and interactions separately. Pin standards tests and disclose denominators,
failures, timeouts, crashes and skips. Measure stage costs, memory, reflow and
input latency on paired builds. Crashes, leaks, policy bypasses, stale commits,
data loss or missing required evidence block the affected milestone.

## Development

Follow [AGENTS.md](AGENTS.md), [verification](docs/verification.md) and
[progress](docs/progress.md). Update the spec first and log every change set.
Confirm platform expansion, privacy changes, privileged capabilities and releases.

## Revision record

| Revision | Date | Change and evidence |
| --- | --- | --- |
| 0.35-entry-policy.1 | 2026-12-22 | M2, B06–B09, N03–N05 [offline address classification](docs/progress.md#offline-address-classification) with fixture-only reader dispatch. |
| 0.35 | 2026-12-22 | [Static document admission](docs/progress.md#static-document-admission) before discovery and rasterization. |
| 0.34 | 2026-12-22 | [Integrity metadata](docs/progress.md#integrity-metadata) on linked sheets blocks unverified use. |
| 0.33 | 2026-12-22 | [Blocked ports](docs/progress.md#blocked-ports) before broker admission. |
| 0.32-response-review.1 | 2026-12-22 | M4, F02–F04, R01 [static response review](docs/progress.md#static-response-review) covers redirect metadata, text encoding and remaining policy gaps. |
| 0.32-resource-envelope.1 | 2026-12-22 | M4, A03, S03, V03 [signed page resources](docs/progress.md#signed-page-resources) for the controlled two-service path. |
| 0.32 | 2026-12-22 | [Signed reader presentation](docs/progress.md#signed-reader-presentation) displays checked pixels in a native tab. |
| 0.31 | 2026-12-22 | [Checked frame ownership](docs/progress.md#checked-frame-ownership) at the host presentation boundary. |
| 0.30-image-admission.1 | 2026-12-22 | M4, R07, A03, S03 [interpreted image admission](docs/progress.md#interpreted-image-admission) for local fallback under the existing fuel ceiling. |
| 0.30 | 2026-12-22 | [Broker reply pipes](docs/progress.md#broker-reply-pipes) validate both lengths before receiving bytes. |
| 0.29 | 2026-12-22 | [Bounded renderer pipes](docs/progress.md#bounded-renderer-pipes) check sizes before copying bulk data. |
| 0.28-chain-evidence.1 | 2026-12-22 | M4, F03, S04 [retained root paths](docs/progress.md#retained-root-paths) with historical server certificates and fixed times in offline tests only. |
| 0.28-navigation-proof.1 | 2026-12-22 | M2, B2, B06–B09, N01–N02 [native navigation proof](docs/progress.md#native-navigation-proof) with test-only fixture replies and exact counters. |
| 0.28-image-review.1 | 2026-12-22 | M4, R07, A03, S03 [image decoder costs](docs/progress.md#image-decoder-costs) and mixed-format store boundaries. No change to limits or public gates. |
| 0.28 | 2026-12-22 | [Combined Swift build](docs/progress.md#combined-swift-build) separates the two service interfaces. |
| 0.27 | 2026-12-22 | [Signed page client](docs/progress.md#signed-page-client) for the two offline services. |
| 0.26 | 2026-12-22 | [Controlled page driver](docs/progress.md#controlled-page-driver) for a two-service fixture host. |
| 0.25 | 2026-12-22 | [External raster receipts](docs/progress.md#external-raster-receipts) for bounded single-use replies. |
| 0.24-renderer-requests.1 | 2026-12-22 | M4, A03, S01–S03 [signed renderer requests](docs/progress.md#signed-renderer-requests) on fixed fixtures only. |
| 0.24-broker-pictures.1 | 2026-12-22 | M4, A03, F01–F04, N01–N02, S01–S03 [signed image receipts and access checks](docs/progress.md#signed-image-receipts-and-access-checks) passed on both signed broker builds. Mixed tabs refused at startup. |
| 0.24 | 2026-12-22 | [Document receipts](docs/progress.md#document-receipts) through discovery and the final frame. |
| 0.23-record-sync.1 | 2026-12-22 | M2, P02–P04 [native Library recovery](docs/progress.md#native-library-recovery) after an uncertain commit. Test coverage only. |
| 0.23-broker-service.1 | 2026-12-22 | M4, A03, F01–F04, N01–N02, S01–S03 [signed offline broker](docs/progress.md#signed-offline-broker) with controlled v2 pipes. |
| 0.23 | 2026-12-22 | [Evidence by component](docs/progress.md#evidence-by-component) for the latest shell and launch changes. |
| 0.22 | 2026-12-22 | [Launcher access checks](docs/progress.md#launcher-access-checks) in the service and disposable tools. |
| 0.21 | 2026-12-22 | [Launcher storage controls](docs/progress.md#launcher-storage-controls) across signed child processes. |
| 0.20-trust-filter.1 | 2026-12-22 | M4, F03, S04 [offline trust filter](docs/progress.md#offline-trust-filter) excludes the three dated root keys. Public loading stays blocked. |
| 0.20-host-recovery.1 | 2026-12-22 | M2, B5, B13, N01–N02, A01–A02 [signed fixture loss and recovery](docs/progress.md#signed-fixture-loss-and-recovery). Test-only helper exits during replacement and idle. No change to normal navigation or gates. |
| 0.20 | 2026-12-22 | [Native delivery and relaunch](docs/progress.md#native-delivery-and-relaunch) in the signed profile harness. |
| 0.19-broker-review.1 | 2026-12-22 | M4, F03, S04 [trust and dependency review](docs/progress.md#broker-trust-review). Three compiled roots have dated distrust rules absent from the anchor data. Public use remains blocked. |
| 0.19-fixture-actions.1 | 2026-12-22 | M2, B11–B12, D01, S01 [offscreen action workflows](docs/progress.md#offscreen-action-workflows) use the offline Rust model in a separate Mac test executable. No change to product authority. |
| 0.19 and earlier | 2026-12-21 | [Revision history](docs/contracts/revisions.md) |

## Component guides

These linked contracts are part of this specification. Update them with
the matching requirement and record each revision above.

- [Shell, records and privacy](docs/contracts/shell.md)
- [Rendering and fixture formats](docs/contracts/rendering.md)
- [Renderer isolation and IPC](docs/contracts/isolation.md)
- [Static resource delivery](docs/contracts/transport.md)
- [Script experiments](docs/contracts/scripting.md)
- [Compatibility and performance](docs/contracts/evidence.md)
- [Revisions through 0.19](docs/contracts/revisions.md)
