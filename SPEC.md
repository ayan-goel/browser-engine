# Browser Engine specification

**Revision 0.9a · 2026-12-21 · One Rust engine on Apple Silicon macOS**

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

M1 and the [M3 controlled subset](docs/progress.md#styled-document-acceptance)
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
The M2 [Library review](docs/progress.md#native-offline-library) compares
Chrome's local managers and AppKit controls with two fixture mockups.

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

**M2 offline actions (B12, N01–N02, S01–S03).** In a separate Rust model,
register up to 16 live bundled documents. The trusted shell supplies window
mode, exact committed address, foreground selection and direct user intent.
Deny unsolicited requests, pop-ups and unknown capabilities. Show the
committed origin, mode and capability in one pending prompt. Require explicit
one-use approval for a simulated handoff to a fixed mock viewer. Cancel
pending work on deselection, stop, navigation or closure. No IPC, persistence,
native launch or change in reader authority. See [ADR 033](docs/decisions/033-offline-actions.md).

**Synthetic transfers (B11–B12, P01–P04, S01–S03).** In the offline model,
require a separate one-use approval and explicit chooser or destination
decision. Expose only the selected compiled sample, once. Accept only
synthetic download chunks into one memory stage of up to 64 KiB. Require a
1–60 character ASCII stem starting with a letter or digit and continuing
with letters, digits, hyphens or underscores, followed by `.txt`. Compare
names and extensions without ASCII case distinctions. Refuse collisions.
Report byte progress. Discard partial data on cancellation, size mismatch
or revocation. Only exact completion publishes a quarantined entry. Reveal
metadata on user request without opening. Keep at most eight completed
entries per mode, clear transfers independently and discard private entries
on final private close. No host paths, OS quarantine claims or real transfers.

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

**M2 provisional reader (B2, B5, N01–N02).** Keep at most one pending
fixture destination per tab, separate from the committed snapshot. Admit a
single preparation per hop and up to five fixture redirects. Check the tab,
generation and hop before dispatch, redirect, failure, cancellation and
commit. Replacement, denied address entry, stop and tab teardown retire
queued work. Only a matching prepared result installs the final address,
document, scene and history together at the current viewport. Preserve
document identity on fragment moves and replace it on reload. Ignore input
from a retired document. A redirected traversal consumes its target once
without adding a copy of the current address. An idle renderer failure
requires manual recovery. The native entry point remains synchronous.
[ADR 046](docs/decisions/046-reader-navigation.md) covers this in-process boundary.

## Architecture

**A01–A03.** Swift owns native windows, controls, input and graphics presentation.
Rust owns navigation and document algorithms. One mutable document owner produces
immutable snapshots. Keep blocking I/O and expensive decoding off the UI thread.
Bound queues and coalesce obsolete resizes without reordering navigation or input.
Trusted bundled fixtures may run in process. Public documents require a fresh
sandboxed renderer per document and broker-only networking. Validate version,
sender, authority, IDs, sizes, offsets and variants before allocation or mutation.

**Renderer boundary.** Keep launch arguments, inherited pipe handles and
OS controls outside the renderer. The renderer receives one trusted mode,
one independently supplied operation, a reader and a writer. Process only
the corresponding wire version. This separation alone grants no additional
permission and does not isolate native code from storage.

**Import-free module.** Build the same stream renderer for
`wasm32-unknown-unknown` with no WASI, storage, network or host functions.
Only an exact locally built module may run in a test. Require no imports,
one request per instance, bounded memory and the same parent-side reply
validation. On 2026-12-21 at 21:09 ET Ayan approved [Wasmi](docs/decisions/039-wasmi.md)
solely for isolation inside the signed worker. No JIT, filesystem or
network APIs. Admit bytes through bounded memory and return only validated
results. No native fallback on failure. Require denial and exact parity
checks before any public access. This does not authorize public loading.

**Interpreted worker tests.** Pin Wasmi 2.0.6 with validation and extra
checks. Require the locally compiled module with no imports. Each invocation
gets one store, one non-shared memory capped at 192 MiB, one table of at
most 4,096 elements, a 1 MiB value stack and a 1,024-call depth ceiling.
Keep the 3 CPU second, 5 wall second and 256 MiB resident process boundaries.
Cut off each invocation at 500 million Wasmi fuel units. No native document decoder in
the interpreter executable. Copy only complete bounded messages.

**Test-only containment control.** The signed interpreter test host creates
a unique empty marker inside its own container and confirms native visibility.
A separate import-free probe build must reject opening or inspecting this
known file, creating a sibling, enumerating the directory, connecting, or
binding. It must do so across simultaneous and replacement instances.
Clean up only the test-owned marker. The normal module has no probe export.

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

**R05 escapes.** Recognize simple and hexadecimal CSS escapes in RGB and
RGBA function names, including a single optional whitespace terminator.
Continue to reject unsupported escaped selectors without broadening a match.

**CSS subset.** [Fixture styles](docs/decisions/009-styles.md) resolve
per element, with a 16 px serif initial font and normal line height of 1.2.
Linked sheets use a document-scoped lookup. Ignore missing sheets, imports,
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
Include horizontal inline margins, padding and borders when choosing breaks.
Keep the left edge on the first fragment and the right on the last. Paint
each fragment's background and solid borders before its contents. Vertical
padding and borders on text extend outside the centered line-height box
without changing the advance. Use the first rendered fragment for inline
IDs after wrapping, retaining the first matching ID in document order.

**R07 placement.** Keep images document-local. Resolve a declared size from
CSS before HTML attributes, compute the missing side from intrinsic ratio
and keep both intrinsic dimensions when neither side is supplied. Reflow
from the same DOM when an image becomes available. Missing images expose
alt text. Size a block image against its parent before resolving auto margins.
Its content box uses the resolved dimensions without an anonymous line.
Reserve declared block dimensions during fallback and lay out alt text inside.
Paint inline images as indivisible fragments with their own hit bounds.
Before decoding, reserve each specified dimension and use the alt text
to size any unknown side. Once available, the intrinsic ratio replaces
that estimate. With no declared dimensions or pixels, flow alt text normally.

**JPEG subset.** Decode one 8-bit baseline Huffman scan in grayscale or
YCbCr (4:4:4, 4:2:2 or 4:2:0). Check restart markers and require a complete
scan and end marker. See [ADR 015](docs/decisions/015-baseline-jpeg.md).

**GIF subset.** Decode the first GIF87a or GIF89a image with interlacing,
palette selection, offsets and transparency. Require exact LZW output and
a terminated stream. Later frames and animation remain unsupported.

**PNG subset.** The [document store](docs/decisions/010-image-decoding.md)
accepts noninterlaced 8-bit PNG with validated chunks, CRC, zlib and bounded
DEFLATE. Use one dependency-free Rust decoder with bounded history and a
fallible streaming sink. Require the exact filtered byte count for PNG.
Publish straight RGBA8 only after all checks. Limit axes to 16,384
pixels and stored images to 100,000 per document in addition to S03.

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
  loopback addresses. Check all answers and pin the connection to a checked
  address. Recheck every redirect and reject origin changes.
- **F03** Implement the scheduler, HTTP framing, decompression and TLS 1.3 handshake
  and records here. Use audited libraries for **all cryptographic primitives and
  certificate validation**. Verify chain, hostname, time and protocol state.
  Fail closed. Prioritize documents, critical CSS then visible images. Bound
  concurrency, deadlines and bodies. Localize subresource failures.
- **F04** No persistent HTTP cache initially. Enforce applicable Fetch, CSP and
  mixed-content restrictions before loads. Block unsupported required policies.

**Compression formats.** Recognize a single zlib stream without a preset
dictionary or a single gzip member. Validate DEFLATE and Adler-32 or
CRC-32 and uncompressed size. Validate the optional gzip header checksum
and skip optional fields without storing their contents. Reject trailing
bytes. The caller bounds input and output and discards unverified bytes.

**Controlled wire tests.** The [resource crate](docs/decisions/016-resource-boundary.md)
bounds canonical ASCII URLs at 8 KiB. Reader drafts retain their smaller limit.
Only a checked peer plan serializes an HTTP/1.1 GET. Keep advertising
identity. Accept definite length, chunked or bodyless framing. Cap status, headers and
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
and CSS with one optional UTF-8 charset, quoted or bare, and PNG, GIF
and JPEG images. Allow spaces and horizontal tabs around the text
parameter separators, never inside names or values. Reject
unrecognized fields, unsupported policies and ambiguous metadata before
delivery or redirect. Follow only 301, 302, 303, 307 and 308 with one
nonempty same-origin Location. Preserve other statuses as typed failures.
See [ADR 022](docs/decisions/022-offline-broker.md).

**Inert response metadata (F02–F04, S03).** Only on controlled 200
responses, accept the [ADR 041 subset](docs/decisions/041-inert-metadata.md)
of Date, Last-Modified, Expires, Age, ETag, Cache-Control, Vary, Server
and Referrer-Policy. Require one occurrence at most per name and 1–256
ASCII bytes per value after outer whitespace removal. Reject other forms,
including these fields on redirects. Discard the metadata after validation.
No cache, revalidation, clock adjustment, credential or referrer emission.
Keep all framing, destination, origin and public access gates.

**Controlled HTTP content coding.** Allow identity, gzip and zlib-wrapped
deflate in supplied responses. Reject unknown and stacked codings, raw
DEFLATE and incomplete or invalid wrappers. Keep wire headers in the
framing result and return only the decoded body. Bodyless statuses carry
no stream. Validate a coded body before reporting a complete boundary,
including on errors and redirects. Release it only on successful finish.
See [ADR 028](docs/decisions/028-content-coding.md).

**Controlled body accounting.** Limit encoded payload across all chunks,
including compression headers and checksums. Count decoded HTTP bytes before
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
certificate path at the current time. Select either a single trusted DER
anchor or the [pinned Mozilla set](docs/decisions/040-tls-interop.md)
from webpki-roots 1.0.12. Never combine sources, consult system trust or
fall back. The broker and fixture harness retain explicit DER trust.
Allow ECDSA P-256/SHA-256 and P-384/SHA-384 or RSA-PSS with RSAE keys
and SHA-256 or SHA-384. Permit RSA PKCS#1 v1.5 with those hashes on
certificate paths only. Require 2,048–8,192 bit RSA keys for verification.
Authenticate CertificateVerify and Finished before returning client Finished.
Cap the inbound handshake at 256 records, 128 KiB of handshake messages
and eight certificates. Any failure consumes the exchange. No resumption,
early data, client authentication, retry, socket or change to F02.
After authentication, use distinct read and write keys for application
records. Cap each direction at 4,096 protected records including closure.
Require authenticated close_notify for clean EOF. Advertise only the
PSK-DHE mode for ticket issuance, with no PSK identities or early data.
Validate and discard up to eight protected NewSessionTicket messages per
connection. Limit each to 16 KiB including its header and at most 16
extensions. Check the four-byte early_data hint without acting on it.
Ignore well-framed unknown extensions and reject known misplaced ones.
Accept split and coalesced tickets. Reject interleaving, lifetimes over
seven days, empty tickets, malformed or duplicate extensions and all other
post-handshake messages. Never retain completed tickets or derive resumption
keys. HTTP policy and body limits remain separate broker obligations.

**Controlled HTTPS exchange.** One broker ticket owns one authenticated
connection. Derive the peer and name from the pinned request, never from
transport metadata. Check ticket freshness before each incoming record.
Send one GET only after TLS authentication. Require authenticated closure,
clean EOF and HTTP policy acceptance before releasing bytes. No socket or
public load is enabled by this component. Accept arbitrary byte splits and
coalesced records with at most one partial TLS record buffered. A truncated
record at EOF retires the exchange even after otherwise complete HTTP data.

**Offline IPC v2.** [ADR 025](docs/decisions/025-raster-ipc.md) extends the
single-use fixture protocol with a separately selected raster exchange.
A trusted driver supplies synthetic HTML, a viewport and an optional map of
named sheet and image bytes. Treat all content as untrusted. Match exact
references by role, with no URL resolution or external lookup in the worker.
Require an opaque top-down RGBA8 reply matching the requested viewport at
scale one and scroll zero, or a typed failure. Only clipped pixel hit regions
with restricted local references or inert blockers may accompany the pixels.
They confer no navigation authority. Reject malformed, stale or trailing data.
Use the engine cascade, styled flow, document image store and CPU painter.
Charge each matched linked sheet on every occurrence. Exceeding 64 KiB of
linked CSS stops the render. Missing or malformed images retain alt text.
Apply the v1 generation checks, clean exit requirement, cancellation and
failure preservation to raster replacements. Retain v1 unchanged.
Neither version accepts public documents or grants access.

**M4 controlled integration.** Verify one HTML response, one linked
stylesheet and three image responses over independent in-memory TLS sessions
through the broker. Localize the missing image. Match the signed raster
worker's output against the in-process reference, including link geometry.
Discover references in isolated processes before scheduling resources.
The driver neither parses pages nor opens sockets.

**Offline discovery v3.** First request linked CSS through the stylesheet
pass. Then use the supplied sheets to find visible image references.
Accept at most 64 distinct local names of up to 256 bytes per reply. Reject
base changes, unsupported document policy directives, version mismatches
and cross-role replies. Use the v2 request budget and expansion checks.
The broker alone authorizes a subsequent request.

**Offline DNS messages (F02, S03).** For a planned HTTPS name, pair
one IN A and one IN AAAA question with distinct supplied IDs. Require two
complete, successful recursive replies with matching IDs and questions.
Accept only the requested addresses at the original name or at the end
of the same unambiguous CNAME chain in both replies. A direct empty
answer can complete one family. Reject alias-only answers, unrelated
records, extra sections and surplus bytes. Pass all addresses together
to the existing pin check, A first. Keep the original HTTPS identity.
[ADR 030](docs/decisions/030-offline-dns.md) limits this to supplied bytes.
A broker ticket holds the active pair. Cancellation, deadline and replacement
retire both questions. Accept only one resolution method per hop, and
authenticate TLS against the original hostname. The test harness supplies
DNS bytes and synthetic IDs. It issues no real lookup, retry or socket call.

**Controlled broker I/O (F01–F04, N02, S01–S03).** Drive one dispatched
named hop through in-memory peers in a separate package. Require an explicit
numeric resolver, distinct synthetic query IDs and a trusted DER anchor.
Exchange one UDP datagram per question and reply, A then AAAA. Reject
truncation, wrong endpoints and short sends. Connect TCP only to the exact
validated peer. Drain each outbound flight before reading again. Check
cancellation and advance broker time around each I/O call. Limit each
wait to one second, without retry or fallback. Discard partial work on
any failure. Return redirects to the scheduler for a fresh hop. No network
permissions, live loader, ambient trust or change to [ADR 036](docs/decisions/036-broker-authority.md).

**Socket boundary (F02–F03, S01–S03).** Type-check a private standard
library adapter only in broker unit-test builds. It must have no constructible
authority, runtime switch or executable. Never invoke it in controlled tests.
Use synthetic channels for all runtime evidence.

**Controlled broker IPC v2 (A03, B06–B09, F01–F04, N01–N02, S01–S03).** Bind a
private pipe pair to a trusted test executable, tab and document at launch.
Admit one synthetic HTTPS document on fixture.test at port 443, then only
same-origin sheets and images against its accepted final base. Use the
[controlled connector](docs/decisions/037-controlled-connector.md) with
compiled fixtures and in-memory peers only. Keep test trust outside normal
builds. Validate direction, version, role, exact next identity and limits
before payload allocation. Reject stale replies. Stop, replacement, timeout
and protocol failure retire the child and its state. Local resource failures
may leave the document usable. No grants, ambient lookup, public input or
OS isolation claim. Retain [v1 fixture evidence](docs/decisions/042-broker-ipc.md)
without version negotiation or fallback.

**Controlled receipts.** Both ends enforce the fixture origin. Before launch
or lookup the host validates each initial destination against its own state.
Keep fragments local and deny queries, including on redirected hops. Accept
only a canonical, undecorated final URL matching the expected origin together
with role-matched media and a complete body. Bind successes and failures to
the exact tab, document, sequence and role. Resolve subsequent references
against the accepted document only. Separate certificate, HTTP status,
transport, policy, timeout and protocol errors without peer diagnostics.
A local 404 permits another reference. Any transport, scheduler or control
deadline retires the generation. See [ADR 047](docs/decisions/047-broker-receipts.md).

**Separated delivery test.** Give the controlled broker and Wasmi renderer
different signed identities. The test driver passes only accepted bodies,
typed resource references and operation IDs across pipes. Deny a foreign
origin and an obsolete generation before retrieving a stylesheet. Require
an exact pixel and hit comparison after the same-origin redirect. No
public authority or external test harness in the app.

**Cross-document admission.** The trusted driver shares one coordinator
across tabs. Assign non-recycled tab IDs. Reserve an exchange slot before
dispatch, including before process launch. At most 16 exchanges total and
eight for the same canonical origin. Each controlled process exchanges one
request at a time. Hold the slot through dependent fetches, limiting idle child processes too.
Refuse excess work locally. Release before replacement or after termination,
including errors and cancellation. Never automatically retry.

**Resource admission.** In the process driver, allow one fetch per
unique discovered name, for only the phase and operation that returned it.
Count omissions against the shared 64-attempt ceiling. Reject a conflicting
role, wrong image signature, non-UTF-8 sheet or unrepresentable raster
packet. Charge names and headers against the same 1 MiB limit as the body
map. Do not let early or stale replies authorize a dependent load.

## Scripting

**J01–J03.** Embed QuickJS through rquickjs in an isolated offline process.
Own DOM bindings, node lifetimes, event capture/target/bubble, preventDefault,
task and promise ordering, timers, dirty rendering, text inputs, URL-encoded
forms and fixture fetch. Start with classic inline scripts, ID lookup, text
content, attributes, create, append and remove. No modules, privileged globals,
native filesystem, process or network APIs. Interrupt over-budget tasks, enforce
an independent watchdog and retire old callbacks and roots on navigation.

**M5 component experiment.** The [script worker](docs/decisions/023-script.md)
accepts only compiled synthetic case names. A separate test supervisor kills and
reaps stalled children. Test QuickJS limits and denial probes before interaction
fixtures. No reader linkage, runtime document input or public script mode.

**Fixture DOM edits.** Keep detached nodes addressable only by the original
document until teardown. Check cycles, subtree depth and arena budgets before
changing either parent. Bound cumulative new names, attribute values and
replacement text to 1 MiB of UTF-8 per document, including detached edits.
Signal dirty rendering on tree, attribute and text changes.

**Fixture interactions.** After parsing one compiled document, run classic
inline scripts in document order. Ignore external and module scripts.
Dispatch synthetic events over a fixed ancestor path. Drain promise jobs
before the next timer and re-render dirty content at task boundaries.
Replacing the test document retires its VM and callbacks before the next load.
For the mid-timer case only, permit a fixed one-byte signal from the running
callback. The supervisor must kill and reap its own worker before opening the
replacement, reject any other output and check fresh pixels and empty queues.
The signal carries no page data or authority.

**Fixture submissions.** In the compiled case only, support text input
values, cancelable requestSubmit and UTF-8 URL-encoded GET and POST to
`fixture://reader/submit`. Resolve GET fetch only to `fixture://reader/data`.
Drop fragments. Reject other paths, origins, options and methods locally.
Limit cumulative text input edits and each encoded form to 8 KiB,
with at most eight submissions per document. Keep request comparisons
inside the worker and discard all data on replacement. Even a mismatched
request must fail silently with a fixed status. Reopening the form fixture
requires a new explicit test action to submit.

**Fixture job accounting.** Keep the combined timer and reaction admission
check and per-checkpoint job limit. Also stop the fixture on more than 1,000
timers plus observed unfulfilled promises, including async functions.
Treat this as a conservative secondary limit. It cannot prevent every
VM-internal enqueue. Arbitrary script inputs remain disabled.

## Data

**P01–P04.** Separate normal local records from private in-memory state.
Opt-in lazy restoration, no remote suggestions or telemetry. Never persist
credentials, submissions, sensitive URLs, private activity or page bodies.
Strip queries and fragments from automatic visits. Omit sensitive titles and
redaction-dependent restores. Confirm exact bookmarks. Clear history, site
data, preferences and transfers independently, invalidate pending writes,
discard private state on final close, recover transactions and never overwrite
a damaged or newer profile. Do not migrate the retired host's data silently.

**M2 offline profile.** The isolated [profile policy](docs/decisions/024-offline-profile.md)
admits only committed, exact index, guide and color document keys from the
ordinary shell. Reject private access and all decorated addresses. History
recording and session saving start off independently. Keep one recent visit
and one confirmed bookmark per key. Only a deliberate rename supplies a
label (1–64 UTF-8 bytes of letters, numbers, spaces, hyphens or apostrophes).
Search locally with at most 128 UTF-8 bytes. Save at most 16 ordered tab keys
for lazy selection. Never open them automatically. Clearing preferences
disables capture and drops the session. Reject stale writes even after a clear of empty history.
The ordinary shell uses a [native Library](docs/decisions/044-native-library.md)
sheet. Keep the application profile out of self-tests and private windows.
Record eligible address changes after successful navigation when enabled.
Never use a draft, failed navigation, tab switch or reflow as a visit.
Opting into Saved Tabs allows an explicit save of the current window.
Review the ordered list in Library and open one selected address in a new tab.
Never replace the saved list on launch or exit. Clearing history removes
both visits and saved tabs without changing bookmarks or preferences.

**Fixture transactions.** In an existing private app directory use a dedicated
owner-only subdirectory and one versioned file of at most 256 bytes. Serialize
access. Read and validate the current revision before an edit. Sync the new
file, rename on the same volume, then sync the directory. Discard interrupted
staging data only after verifying the committed state. Report a failure to
confirm durability separately. Never repair or replace an unsupported file.

**Offline profile bridge.** Trusted native calls on a background worker
supply a version, window mode, private app directory, action, bounded UTF-8
arguments and observed revision for edits. Return owned results and typed
errors without record contents on failure. No renderer or page access.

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
This watchdog samples at nominal 5 ms intervals and cannot prevent brief
overshoots. Keep public input disabled. See [ADR 035](docs/decisions/035-worker-limits.md).

Measure aggregate CPU, IPC, allocation and peak memory on target hardware before
public use. **S04.** Track dependency provenance, licenses, updates and OS support.
Require signing, notarization, rollback and security reporting before distribution.

On macOS, require a zero hard file growth limit in the fixture worker
before any request or probe. Fail closed on setup error. In the test build
only, try a one-byte extension and check visibility of the empty marker
across two launches. Clean up only that synthetic marker. Shared metadata
or storage remains a blocker for public documents.

**Signed host checks.** Build a test-only host with the production sandbox
entitlements, identical reader and a distinct profile identity. Require a
successful in-container write and explicit denials of external reads, writes,
outbound connections and listening. Run a second process to verify normal
records and private exclusion after an unclean test exit. Only the harness
may supply synthetic probe paths. Never include probe code in the app.

**Host lifecycle experiment.** Execute the image request inside a new
Wasmi store with only the locally built renderer. Exclude the native document
engine from the XPC executable. Use an independently signed XPC service bundled
only in the signed test host. Run it without user data or network privileges.
A partial reply or a terminated renderer must never count as a committed
frame. For this fixed 320 × 240 fixture require exact parent agreement on
the complete v2 header, operation, shape, every opaque pixel, hit edges,
blockers and link bytes. Reject any surplus or missing data. Check native
responsiveness and recovery independently of the standalone supervisor.
Record actual inheritance restrictions before using this launch path for
untrusted documents.

Give each service process one connection and one request. Refuse a repeated
call or a second connection without painting. Exit after the reply is sent,
on loss of the caller or on an explicit stop. The caller must observe that
exit before it starts another request, and never retries automatically.
Every returned frame must carry a new process identity and the results of
four external file opens, one connection and one bind attempted by the same
process after painting. The caller requires a permission error for all six.
An unsandboxed control must succeed at the same six operations first.
This path stays test-only. macOS delays relaunch of an exited service by
about 10 s, which the 5 s worker deadline cannot absorb. A production launch
path needs a different design without giving up single use.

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

**Offline CSS color evidence (V02, X1).** Compare the [pinned WPT subset](tests/wpt/README.md)
against computed RGBA8 and invalid declaration fallback in Rust. Count every
selected vector once, including known gaps. Unexpected results in either
direction fail the run. This measures fixture styles only. No script execution,
CSSOM serialization, public access or M6 qualification.

## Development

Follow [AGENTS.md](AGENTS.md), [verification](docs/verification.md) and
[progress](docs/progress.md). Update the spec first and log every change set.
Confirm platform expansion, privacy changes, privileged capabilities and releases.

## Revision record

| Revision | Date | Change and evidence |
| --- | --- | --- |
| 0.6-shellrecords.1 | 2026-12-21 | B01–B03, B10, D01, P01–P04 [native offline Library](docs/progress.md#native-offline-library). |
| 0.6-nav.1 | 2026-12-21 | B2, B5, N01–N02 [provisional reader navigation](docs/progress.md#provisional-reader-navigation) on bundled fixtures. |
| 0.6-receipts.1 | 2026-12-21 | A03, B06–B09, F01–F04, N01–N02, S01–S03 [controlled broker receipts](docs/progress.md#controlled-broker-receipts). |
| 0.6-ipc-broker.1 | 2026-12-21 | A03, F01–F04, N01–N02, S01–S03 [controlled broker process](docs/progress.md#controlled-broker-process). |
| 0.6-trust.3 | 2026-12-21 | F03, S03 [discarded session tickets](docs/progress.md#discarded-session-tickets). |
| 0.6-trust.2 | 2026-12-21 | F03 [TLS signature choices](docs/progress.md#tls-signature-choices). |
| 0.6-trust.1 | 2026-12-21 | F03, S04 [offline root selection](docs/progress.md#offline-root-selection). |
| 0.6-controls.1 | 2026-12-21 | F02–F04, S03 [inert response metadata](docs/progress.md#inert-response-metadata) for controlled N2–N3. |
| 0.6-connector.2 | 2026-12-21 | F02–F03, S01–S03 [inactive socket adapter](docs/progress.md#inactive-socket-adapter). |
| 0.6-connector.1 | 2026-12-21 | F01–F04, N02, S01–S03 [controlled broker I/O](docs/progress.md#controlled-broker-io). |
| 0.6-containment.1 | 2026-12-21 | A03, S01–S04 [renderer storage assessment](docs/progress.md#renderer-storage-assessment). S1 remains blocked. |
| 0.6-interaction.4 | 2026-12-21 | J01–J02, S03 [time, heap and stack probes](docs/progress.md#script-budget-boundaries). No limit change. |
| 0.6-interaction.3 | 2026-12-21 | J01–J02, S03 [fixture job accounting](docs/progress.md#fixture-job-accounting). |
| 0.6-limits.3 | 2026-12-21 | S03, A03 [renderer process controls](docs/progress.md#renderer-process-controls). |
| 0.6-limits.2 | 2026-12-21 | S03, V03 [signed worker resource samples](docs/progress.md#signed-worker-resource-samples) at fixture maxima. |
| 0.6-limits.1 | 2026-12-21 | S01–S03 [worker storage probe](docs/progress.md#worker-storage-probe) and file growth restriction. |
| 0.6-authority.2 | 2026-12-21 | B11–B12, P01–P04, S01–S03 [synthetic transfers](docs/progress.md#synthetic-transfers). |
| 0.6-authority.1 | 2026-12-21 | B12, N01–N02, S01–S03 [offline decisions](docs/progress.md#foreground-decisions). |
| 0.6-interaction.2 | 2026-12-21 | J03, N04, P01–P04 [silent request comparisons and fixture reopens](docs/progress.md#silent-request-comparisons). |
| 0.6-interaction.1 | 2026-12-21 | J01–J03, N01–N02, S03 [navigation during a timer](docs/progress.md#navigation-during-a-timer). |
| 0.6-inline.3 | 2026-12-21 | R07–R08 [pending inline images](docs/progress.md#pending-inline-images). |
| 0.6-inline.2 | 2026-12-21 | R06–R08 [inline fragments](docs/progress.md#inline-fragments). |
| 0.6-inline.1 | 2026-12-21 | R06–R08 [block image placement](docs/progress.md#block-image-placement). |
| 0.6-dns.1 | 2026-12-21 | [Offline DNS messages](docs/progress.md#offline-dns-messages) for F02 and S03. |
| 0.6-audit.1 | 2026-12-21 | G1–G4, V01–V04 [M2–M5 evidence review](docs/progress.md#single-engine-gate-review) and [open checks](docs/gates.md). No contract change. |
| 0.6-profile.4 | 2026-12-21 | [Interrupted profile save](docs/progress.md#interrupted-profile-save) for P01–P04 and V01. |
| 0.6-profile.3 | 2026-12-21 | [Profile bridge](docs/progress.md#profile-bridge) for A01–A03, B10 and P01–P04. |
| 0.6-script.4 | 2026-12-21 | [Offline forms and fetch](docs/progress.md#offline-forms-and-fetch) for J03 and N04. |
| 0.6-script.3 | 2026-12-21 | [Event and render replay](docs/progress.md#event-and-render-replay) for J01–J02, R08–R09. |
| 0.6-worker.3 | 2026-12-21 | A03, R05–R09, S01–S03 [raster parity](docs/progress.md#raster-parity). |
| 0.6-wpt.1 | 2026-12-21 | [Offline CSS color vectors](docs/progress.md#offline-css-color-vectors) for R05, V02 and X1. |
| 0.6-worker.2 | 2026-12-21 | A03, N01–N02, R05–R09, S01–S03 [raster child](docs/progress.md#raster-child). |
| 0.6-worker.1 | 2026-12-21 | A03, R08–R09, S01–S03 [raster IPC v2](docs/progress.md#raster-ipc-v2). |
| 0.6-profile.2 | 2026-12-21 | [Fixture transactions](docs/progress.md#fixture-transactions) for P01–P04 and S03. |
| 0.6-profile.1 | 2026-12-21 | [Offline record policy](docs/progress.md#offline-record-policy) for B10 and P01–P04. |
| 0.6-script.2 | 2026-12-21 | [Bounded DOM edits](docs/progress.md#bounded-dom-edits) for J02, R03 and S03. |
| 0.6-script.1 | 2026-12-21 | [Script worker limits](docs/progress.md#script-worker-limits) for J01, S01–S04. |
| 0.6-safety.2 | 2026-12-21 | M6 G4, V03 [two Linux baseline runs](docs/progress.md#linux-rendering-baseline) at one revision. |
| 0.6-safety.1 | 2026-12-21 | M6 G4, V03 [offline benchmark](docs/progress.md#offline-benchmark). |
| 0.9c | 2026-12-21 | [Escaped color functions](docs/progress.md#escaped-color-functions) for R05, X1. |
| 0.9b | 2026-12-21 | [Stream assembly](docs/progress.md#stream-assembly) for F03 and S03. |
| 0.6-coding.3 | 2026-12-21 | [Controlled HTTP content coding](docs/progress.md#controlled-http-coding) for F01–F04 and S03. |
| 0.6-coding.2 | 2026-12-21 | [Gzip wrapper](docs/progress.md#gzip-wrapper) for F03, R07 and S03. |
| 0.6-coding.1 | 2026-12-21 | [Shared streaming zlib decoder](docs/progress.md#shared-zlib) for R07, F03 and S03. |
| 0.12b | 2026-12-21 | [Stream-only renderer](docs/progress.md#stream-only-renderer) for A03 and S02. |
| 0.6-readiness.1 | 2026-12-21 | A03, F01–F04, N01–N05, S01–S04 [offline M4 readiness review](docs/progress.md#network-readiness-review). Public loading remains blocked. |
| 0.6-check-m4.1 | 2026-12-21 | M4 · A03, F01–F04, N01–N02, S01–S04 [interpreted renderer and broker review](docs/progress.md#interpreted-renderer-readiness). Guest storage evidence only. Public gate unchanged. |
| 0.13f | 2026-12-21 | [Resource admission](docs/progress.md#resource-admission) for F02–F04, S02–S03. |
| 0.13e | 2026-12-21 | [Cross-tab admission](docs/progress.md#cross-tab-admission) for S03, N01 and F03. |
| 0.13d | 2026-12-21 | [Separate process delivery](docs/progress.md#separate-process-delivery) for A03, N02 and F02. |
| 0.6-signed-xpc.2 | 2026-12-21 | B5, A03, S01–S03 [one-shot signed renderer](docs/progress.md#one-shot-signed-renderer) with access denials in each painting process. |
| 0.6-signed-xpc.1 | 2026-12-21 | A03, R08–R09, S02–S03 [signed frame comparison](docs/progress.md#signed-frame-comparison). |
| 0.13c | 2026-12-21 | [Signed host isolation](docs/progress.md#signed-host-isolation) with Wasmi for B5 and S1. |
| 0.13b | 2026-12-21 | [Guest storage denial](docs/progress.md#guest-storage-denial) with positive native control. |
| 0.13a | 2026-12-21 | [Interpreted worker](docs/progress.md#interpreted-worker) for A03 and S01–S04. |
| 0.13 | 2026-12-21 | [Isolation runtime approval](docs/progress.md#isolation-runtime-approval) for S01–S04. |
| 0.12d | 2026-12-21 | [Signed child lifecycle](docs/progress.md#signed-child-lifecycle) for B5 and S1. |
| 0.12c | 2026-12-21 | [Import-free module](docs/progress.md#import-free-module) experiment for A03, S1–S3. |
| 0.12a | 2026-12-21 | [Signed host checks](docs/progress.md#signed-host-checks) for S1 host and P1–P2. |
| 0.12-network | 2026-12-21 | [Owner authorization](docs/progress.md#broker-authorization) limited to the isolated broker. |
| 0.12 | 2026-12-21 | [M3 acceptance](docs/progress.md#styled-document-acceptance) and [storage limitation](docs/progress.md#worker-storage-probe). |
| 0.11b | 2026-12-21 | [Broker DNS lifecycle](docs/progress.md#broker-dns-lifecycle) for F01–F03 and N02. |
| 0.11a | 2026-12-21 | [Reader acceptance replay](docs/progress.md#reader-acceptance-replay) at pinned widths for R4–R6 and N1. |
| 0.11 | 2026-12-21 | [Isolated discovery](docs/progress.md#isolated-discovery) for N03 and F01–F04. |
| 0.10 | 2026-12-21 | [HTTPS to pixels](docs/progress.md#https-to-pixels) for F01–F04, R07–R09 and A03. |
| 0.9a | 2026-12-21 | [Evidence index and structural checks](docs/progress.md#evidence-index). |
| 0.9 | 2026-12-21 | [Controlled HTTPS](docs/progress.md#controlled-https) across F01–F04. |
| 0.8 | 2026-12-21 | [Design workflow](docs/progress/2026-12-21-shell.md#design-workflow) and M7 acceptance. |
| 0.7a | 2026-12-21 | [Rust frame presentation](docs/progress/2026-12-21-rendering.md#rust-frame-presentation) for A02, R07–R09. |
| Earlier | 2026-12-21 | [Detailed revision history](docs/progress/2026-12-21.md) including parallel components. |
