# Browser Engine specification

**Revision 0.8 · 2026-12-21 · One Rust engine on Apple Silicon macOS**

[Milestones](#milestones) · [Design](#design) · [Rendering](#rendering) · [Networking](#networking) ·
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

M1 passed on the original development Mac. M2 and M3 are independent after M1.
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

**Order of work.** Preserve the M1 reader while building vertical M2/M3 slices.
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
  on Enter with an opted-in HTTPS provider. Preserve drafts during redirects.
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
Invalidate work on close. Treat an HTTP error separately from transport failure.

**N03–N05.** Only exact bundled destinations resolve before M4. Address
submission accepts a relative or absolute fixture reference up to 4,096 UTF-8
bytes. Trim outer spaces, reject control characters and never treat address
text as a command. Deny other
destinations locally and visibly. No automatic retries, engine switching or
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
- **R08–R09** Generate ordered rectangles, borders, images, glyphs and clips.
  Use a CPU painting path. Store the effective intersection of ancestor clips
  per display item. Hit test that same list in reverse, respecting both the
  viewport and the item clip.
  Reader zoom is 50–300% in 10 point steps. Store scroll in CSS pixels, reflow
  at logical width divided by zoom and transform pointer input once. macOS owns
  backing scale. Scroll without parsing. Compare recolor, text edit, resize and
  scale changes with full recomputation. Reject obsolete frames.

**CSS subset.** [Fixture styles](docs/decisions/009-styles.md) resolve
per element, with a 16 px serif initial font and normal line height of 1.2.
Linked sheets come from a static lookup. Ignore missing sheets, imports,
at-rules and unsupported selector lists. Support solid edges with one shared
border color. Percentages are resolved during layout. Metadata stays hidden
even with author display overrides.

**Fixture compositor.** [ADR 021](docs/decisions/021-cpu-paint.md) defines the
CPU frame. Pin eight Liberation Serif and Mono faces. Center ascent and descent
in each line. Replay items against their own document images, clipping at pixel
centers. Composite onto white. Return opaque top-down RGBA8. The painter's
text mask cache expires with the document.

**Frame transfer.** The offline bridge copies a versioned, owned metadata
snapshot and presents an opaque RGBA viewport produced in Rust. The native
view supplies physical dimensions and backing scale. Use the same bundled
face for prefix widths, wrapping and glyph masks. Refuse paint and measurement
requests for stale generations. This in-process ABI is limited to fixtures,
never public renderer IPC.

| 0.6-protocol.3 | 2026-12-21 | M4 A03, S01–S03 [fixture sandbox](docs/progress.md#fixture-sandbox). |
| 0.6-protocol.2 | 2026-12-21 | M4 A03, N01–N02, S01–S03 [fixture worker](docs/progress.md#fixture-worker). |
| 0.6-protocol.1 | 2026-12-21 | M4 A03, S01–S03 [fixture IPC v1](docs/progress.md#fixture-ipc-v1). |
| 0.6-broker.3 | 2026-12-21 | [Scheduled static loads](docs/progress.md#scheduled-static-loads) for F01–F04, N01–N05, A03 and S03. |
| 0.6-broker.2 | 2026-12-21 | [Document body accounting](docs/progress.md#document-body-accounting) for F03, S03 and N3. |
| 0.6-broker.1 | 2026-12-21 | [Static response policy](docs/progress.md#static-response-policy) for F02–F04, N02 and N2–N3. |
| 0.6-tls.4 | 2026-12-21 | F03 and S03 [intermediate path and negotiation checks](docs/progress.md#tls-path-evidence). |
| 0.6-tls.3 | 2026-12-21 | F03 and S03 [application records and closure](docs/progress.md#tls-application-records). |
| 0.6-tls.2 | 2026-12-21 | F03, S03 and S04 [authenticated TLS handshake](docs/progress.md#tls-handshake). |
| 0.6-tls.1 | 2026-12-21 | F03 and S03 [TLS framing](docs/progress.md#tls-framing). |
| 0.8 | 2026-12-21 | [Design workflow](docs/progress.md#design-workflow) and M7 acceptance. |
| 0.7a | 2026-12-21 | [Rust frame presentation](docs/progress.md#rust-frame-presentation) for A02, R07–R09. |
**Font subset.** [ADR 014](docs/decisions/014-fonts.md) defines the pinned
TrueType fixture. Support Unicode cmap 4/12, horizontal metrics, legacy kerning,
simple and compound outlines, Latin clusters, approximate combining marks
and unhinted 4×4 coverage. Never execute font bytecode. A cancelled operation
cannot publish a partial mask.

**Styled fixture.** `fixture://reader/color.html` adds a third document,
with one linked stylesheet and three compiled images. Each resource class
has its own exact allowlist. Prepare computed styles and decoded images
once per document and reuse them until replacement. A failed resource
cannot grant a new document destination.

**Styled flow.** Use the CSS viewport as the initial containing block.
Resolve percentage widths, margins and padding against the content width.
An indefinite containing height makes percentage height auto. Collapse only
adjacent vertical block margins. Inline content creates anonymous lines with
soft breaks at ASCII whitespace. Preformatted lines preserve explicit newlines.
No clipping at a fixed-height block unless a separate clip applies.

**R07 placement.** Keep images document-local. Resolve a declared size from
CSS before HTML attributes, compute the missing side from intrinsic ratio
and keep both intrinsic dimensions when neither side is supplied. Reflow
from the same DOM when an image becomes available. Missing images expose
alt text. Paint inline images as indivisible fragments with their own hit bounds.

**JPEG subset.** Decode one 8-bit baseline Huffman scan in grayscale or
YCbCr (4:4:4, 4:2:2 or 4:2:0). Check restart markers and require a complete
scan and end marker. See [ADR 015](docs/decisions/015-baseline-jpeg.md).

**GIF subset.** Decode the first GIF87a or GIF89a image with interlacing,
palette selection, offsets and transparency. Require exact LZW output and
a terminated stream. Later frames and animation remain unsupported.

**PNG subset.** The [document store](docs/decisions/010-image-decoding.md)
accepts noninterlaced 8-bit PNG with validated chunks, CRC, zlib and bounded
DEFLATE. Publish straight RGBA8 only after all checks. Limit axes to 16,384
pixels and stored images to 100,000 per document in addition to S03.

## Networking

- **F01** Implement URL parsing, canonical origins, reference resolution, request
  identity, policy and cancellation here. Strip fragments on the wire.
- **F02** Initially admit only deliberate public HTTPS GET documents and same-origin
  styles and images after M4 review. No credentials, cookies, client certificates,
  frames, scripts, uploads or downloads. Reject local, private, link-local and
  loopback addresses. Check all answers and pin the connection to a checked
  address. Recheck every redirect and reject origin changes.
- **F03** Implement the scheduler, HTTP framing, decompression and TLS 1.3 handshake
  and records here. Use audited libraries for **all cryptographic primitives and
  certificate validation**. Verify chain, hostname, time and protocol state.
  Fail closed. Prioritize documents, critical CSS then visible images. Bound
  concurrency, deadlines and bodies. Localize subresource failures.
- **F04** No persistent HTTP cache initially. Enforce applicable Fetch, CSP and
  mixed-content restrictions before loads. Block unsupported required policies.

**Controlled wire tests.** The [resource crate](docs/decisions/016-resource-boundary.md)
bounds canonical ASCII URLs at 8 KiB. Reader drafts retain their smaller limit.
Only a checked peer plan serializes an HTTP/1.1 GET. Accept identity responses
with a definite length, chunked or bodyless framing. Cap status, headers and
chunk syntax at 64 KiB combined and 100 header fields. Reject conflicting
framing, nonempty trailers, truncation and surplus bytes. No socket authority.

**Offline IPC v1.** [ADR 019](docs/decisions/019-fixture-ipc.md) scopes the
M4 process experiment to synthetic fixtures. Bind each pipe pair to one
shell-issued tab, document and request. Accept exactly one layout request and
one text geometry frame or typed failure, with no privileged variants. Reject
unexpected direction, version, identity, truncation and extra bytes. Never
publish partial output. This path confers no public content authority.
The fixture harness keeps one pending worker per tab, requires increasing
document and request IDs, and installs output only after clean exit. Stop,
replacement, timeout and closure retire that worker without retry. Preserve
the prior frame on failure.

Test the offline fixture worker under a distinct macOS App Sandbox identity
with no extra entitlements. Only the opt-in test build may probe synthetic
sentinels and a harness-owned loopback listener outside the IPC interface.
Require explicit permission denial after positive controls. This evidence
alone cannot qualify a public renderer or a broker.

**Controlled static responses.** After complete framing, admit only status
200 with a single explicit media type matching the request. Accept HTML
and CSS with optional UTF-8 charset, and PNG, GIF and JPEG images. Reject
unrecognized fields, unsupported policies and ambiguous metadata before
delivery or redirect. Follow only 301, 302, 303, 307 and 308 with one
nonempty same-origin Location. Preserve other statuses as typed failures.
See [ADR 022](docs/decisions/022-offline-broker.md).

**Controlled body accounting.** Count decoded HTTP payload bytes before
buffering, excluding framing. Share one cumulative allowance across the
document and all its resources, including partial, rejected and redirected
responses. Cancellation cannot refund work. For identity coding the
encoded ceiling binds first. Header receipt requires the complete validated
header block, independent of message completion.

**Offline scheduling.** The controlled [broker](docs/decisions/022-offline-broker.md)
accepts synthetic navigation only. Never trigger live requests, callbacks
or submissions. Each successful document unlocks same-origin CSS and
visible images relative to its final URL. Prefer documents, then CSS,
then images in FIFO order among eligible peers. Bound each broker at
64 open document contexts and 256 unfinished requests. Enforce the S03
concurrency ceilings plus eight active hops per origin across documents.
A trusted monotonic clock drives inclusive deadlines from initial enqueue
for total time and from each dispatch for headers, including peer selection.
Replace or close cancels the generation. Reject late events from an older
hop, request or document. Subresource failures stay local.

**Offline TLS profile (F03, S03).** A separate crate accepts bytes only.
Bound records from the five-byte header before buffering. Admit handshake
fragments up to 16,384 bytes, a one-byte compatibility change and protected
records of 17–16,401 bytes for AES-128-GCM. See [ADR 020](docs/decisions/020-tls.md).
Require TLS 1.3, P-256, HTTP/1.1 ALPN, verified DNS identity and server
certificate path at the current time against an explicit trusted anchor.
Authenticate CertificateVerify and Finished before returning client Finished.
Cap the inbound handshake at 256 records, 128 KiB of handshake messages
and eight certificates. Any failure consumes the exchange. No resumption,
early data, client authentication, retry, socket or change to F02.
After authentication, use distinct read and write keys for application
records. Cap each direction at 4,096 protected records including closure.
Require authenticated close_notify for clean EOF. Reject post-handshake
messages. HTTP policy and body limits remain separate broker obligations.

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
| Script | 64 MiB heap, 512 KiB stack, 100 ms per task including microtasks, 1,000 pending timers or jobs |

Measure aggregate CPU, IPC, allocation and peak memory on target hardware before
public use. **S04.** Track dependency provenance, licenses, updates and OS support.
Require signing, notarization, rollback and security reporting before distribution.

## Verification

**V01–V04.** Compare tokens, tree, computed style, geometry, display lists, pixels
and interactions separately. Pin standards tests and disclose denominators,
failures, timeouts, crashes and skips. Measure stage costs, memory, reflow and
input latency on paired builds. Crashes, leaks, policy bypasses, stale commits,
data loss or missing required evidence block the affected milestone.

**Offline baseline (G4, V03).** Measure the Rust pipeline on pinned local
documents and generated trees of exactly 1,000, 10,000 and 100,000 nodes
including the root. Keep first-frame timing separate from resize layout.
Verify output before accepting samples. Retain the environment, raw timings,
warm-up policy, medians, dispersion and process peak memory. This single-build
[baseline](benchmarks/README.md) is partial M6 evidence. Paired target builds
and end-to-end latency remain required.

## Development

Follow [AGENTS.md](AGENTS.md), [verification](docs/verification.md) and
[progress](docs/progress.md). Update the spec first and log every change set.
Confirm platform expansion, privacy changes, privileged capabilities and releases.

## Revision record

| Revision | Date | Change and evidence |
| --- | --- | --- |
| 0.6-safety.2 | 2026-12-21 | M6 G4, V03 [two Linux baseline runs](docs/progress.md#linux-rendering-baseline) at one revision. |
| 0.6-safety.1 | 2026-12-21 | M6 G4, V03 [offline benchmark](docs/progress.md#offline-benchmark). |
mod tests;
| 0.7 | 2026-12-21 | [Styled fixture](docs/progress.md#styled-fixture) for R05–R09 and N1. |
| 0.6d | 2026-12-21 | [Image placement](docs/progress.md#image-placement) for R07–R08. |
| 0.6c | 2026-12-21 | [Styled flow](docs/progress.md#styled-flow) for R06–R09. |
| 0.5-images.1 | 2026-12-21 | M3 R07 and S03 [fixture decoding](docs/progress.md#image-decoding) with document-local budgets. |
| 0.5-css.3 | 2026-12-21 | R05–R06 [box and color values](docs/progress.md#box-and-color-values) for layout. |
| 0.5-css.2 | 2026-12-21 | R05–R06 [computed typography](docs/progress.md#computed-typography) and relative units. |
| 0.5-css.1 | 2026-12-21 | R05 [fixture cascade](docs/progress.md#fixture-cascade) for display and colors. |
| 0.6-gif.1 | 2026-12-21 | M3 R07 and S03 [first GIF frame](docs/progress.md#first-gif-frame) in isolation. |
| 0.6-jpeg.1 | 2026-12-21 | [Baseline JPEG](docs/progress.md#baseline-jpeg) for R07 and S03. |
| 0.6-transport.3 | 2026-12-21 | [Incremental response framing](docs/progress.md#response-framing) for F01, F03 and S03. |
| 0.6-transport.2 | 2026-12-21 | [Checked GET plans and serialization](docs/progress.md#checked-get-plans) for F01–F03. |
| 0.6-transport.1 | 2026-12-21 | [Offline URL and origin subset](docs/progress.md#resource-addresses) for F01–F02. |
| 0.6-fonts.3 | 2026-12-21 | [Bounded run masks](docs/progress.md#font-masks). |
| 0.6-fonts.2 | 2026-12-21 | [TrueType control bounds](docs/progress.md#font-outlines). |
| 0.6-fonts.1 | 2026-12-21 | [Pinned face and Latin metrics](docs/progress.md#font-metrics). |
| 0.6-shell.3 | 2026-12-21 | [Reader text interaction](docs/progress.md#reader-text-interaction) and shortcut checks for B01–B05, B07 and P01. |
| 0.6-shell.2 | 2026-12-21 | [Address editing](docs/progress.md#address-editing) for B01–B04, B07 and N03. |
| 0.6-shell.1 | 2026-12-21 | [Fixture windows and tabs](docs/progress.md#fixture-windows-and-tabs) for B01–B05 and P01. |
| 0.6-paint.1 | 2026-12-21 | M3 R07–R09 and S03–S04 [CPU compositing](docs/progress.md#cpu-compositing). |
| 0.6b | 2026-12-21 | [Display list](docs/progress.md#display-list) for R08. |
| 0.6a | 2026-12-21 | [Local address submission](docs/progress.md#local-address-submission) for B06–B09. |
| 0.6 | 2026-12-21 | [Single engine and build policy](docs/progress.md#single-engine) replace the dual-engine plan. |
| 0.5a | 2026-12-21 | [Reader zoom](docs/progress.md#reader-zoom) and viewport input. |
| 0.5 | 2026-12-21 | [Restart baseline](docs/progress.md#restart-baseline) and original plan. |
| 0.1–0.4 | 2026-12-21 | [Prior specification](https://github.com/ayan-goel/browser-engine/blob/ff739d5/SPEC.md) and [reader results](docs/progress.md#offline-reader). |
