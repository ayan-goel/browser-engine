# Browser Engine specification

**Revision 1.90 · 2026-12-31 · One Rust engine on Apple Silicon macOS**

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
passed on the development Mac. [M2 passed on fixtures](docs/gates.md#m2--shell-and-privacy)
with the owner's mixed-scale waiver. M2 and M3 are independent after M1.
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
| M6 Compatibility | M4, M5 | Standards corpus, performance baseline, optional in-house DNS, reviewed feature increments and everyday workflow | X1–X2, B6, regressions |
| M7 Browser design | M6 | Distinctive, polished chrome verified against reviewed mockups | D1, B1–B6 |

**Order of work.** Preserve the reader while completing the remaining shell checks.
Verify CSS values before flow, decoded pixels before image placement and glyph
bounds before rasterization. Exercise URL, HTTP and TLS against controlled
transports before connecting the broker. Join the shell, broker and renderer
in the order set by [ADR 092](docs/decisions/092-page-path.md). Verify sandbox restrictions before
enabling remote content or isolated script execution. The owner approved public scripting on 2026-12-26.
[Activation checks](docs/decisions/272-inline-script-policy.md) remain open. Distribution requires S04 and owner approval.

## Design

**D01.** The window, tabs, address bar, menus, settings, new-tab page and error
pages must look distinctive, beautiful and polished as one browser. Avoid generic
AI-default styling. Before UI work, read and apply `frontend-ui-engineering` and
use `blob:designs` for mockups. Study real browsers and design systems, mock
multiple options before building and compare the result with screenshots.
The owner chose [Galley](docs/decisions/246-galley.md) on 2026-12-24 from
[three directions](docs/design/directions/README.md). It replaces
[Field Notes](docs/decisions/234-field-notes-app.md).
For a [site search](docs/decisions/317-site-search.md), use a window sheet
with the full destination origin, a blank field, Cancel and Search.
Keep the page still while typing. Return confirms and Escape discards.
Each tab shows its own page in miniature, painted from the layout already on
screen and never from another load. Shorten the pictures, then fall back to
titles as tabs crowd the column, and keep the selected tab's picture and a
44 pt target throughout. Hide rulers and measurements until the person turns
them on. Never draw them over a page. Start new tabs and windows on the
bundled pages at full length, with an empty address, and leave only on a commit.
Keep native window buttons in a titled window, visible focus and Reduce Motion.
Below 640 pt, open the same tab column over the page. Keep one set of tabs, one
address field and one Library in every arrangement. A page supplies text, pixels
and geometry. Never let it style or resize the chrome, or let the chrome read
it beyond its own layout. Compare each implemented state with its mockup.
Full M7 acceptance still requires M6 and D1 evidence.
The M2 [Library review](docs/progress/2026-12-21-records.md#native-offline-library) compares
Chrome's local managers and AppKit controls with two fixture mockups.
See the [History row review](docs/progress.md#remove-one-history-entry) for individual deletion.
The [offscreen action review](docs/progress/2026-12-22-native.md#offscreen-action-workflows)
covers test-only approval, sample selection and transfer controls.
The [reader integration review](docs/progress.md#reader-action-controls)
checks them beside the address and document in a separate test build.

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
  shortcuts take priority. Clear matches on navigation. Retain find
  results during ordinary scroll and recompute the selected match by
  ordinal on resize or zoom. Double-click a word to select it
  without following a link on release. Use each painted item's effective
  scroll displacement and horizontal text scale for selection, find
  highlights and accessibility frames in the bundled reader. Expose
  one action for a visible linked image without text. Reject stale
  accessibility actions after navigation, reflow or tab detachment.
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
- **B10–B11** Search, rename and remove bookmarks. Search history, remove one confirmed
  fixture key by keyboard or pointer and retain a separate Clear History action.
  In the ordinary bundled reader, ⌘D reviews a new bookmark or edits an
  existing name. Use ⌘1, ⌘2 and ⌘3 inside Library to switch sections.
  Open a sole current bookmark result with ⌘Return in a new tab.
  Never open on plain Return or choose among multiple bookmarks.
  Retire detached rows and confirmation actions on edit or dismissal.
  File transfers remain gated until isolated. Require explicit chooser, intent,
  safe names, quarantine, collision refusal, progress, cancellation, partial cleanup
  and reveal without automatic opening. Exercise these on synthetic inputs first.
- **B12–B13** Deny unsupported, background and unsolicited requests. Attribute
  one-time grants to origin and capability. Revoke on navigation or closure.
  Cancel on stop. Isolate renderer failure to its tab, offer manual recovery,
  review after unclean exit and prevent crash loops.
  On returning to a failed tab, [settle its notice](docs/decisions/297-selection-notice.md)
  above the retained page. A hidden notice on the previous tab must
  not collapse the selected tab's error row. Preserve the original
  document, focus, scroll and history without resubmitting a request.
  In a dedicated [test shell](docs/decisions/075-actions-shell.md), bind the
  synthetic B11–B12 controls to the selected reader tab and its committed
  fixture. Require a fresh AppKit control dispatch for each request and
  decision. Revoke on backgrounding, navigation, closure and privacy switches.
  Keep test input and in-memory effects outside the app and signed host.
  Ayan approved one real grant on 2026-12-23, for a [local file](#local-file)
  he picks himself. Only the Open File menu action may show the chooser.
  No page, reply, address, shortcut from a page or restored state may
  show it, and one choice grants one read of one file.

## Navigation

**N01–N02.** Use stable, non-recycled tab, document and request identities.
Provisional loads retain the old commit. New generations retire pending work.
Check identity before accepting redirects, responses, titles, writes or frames.
Commit only a prepared replacement. Preserve the prior page on precommit failure.
Invalidate work on close, including a tab retained for reopening. Treat an
HTTP error separately from transport failure. Prepare native fixture replacements
off the main thread. Esc with page focus stops a pending replacement. Keep
same-document moves local and publish only a current result on the main thread.
For direct Back and Forward only, allow one [previous layout](docs/decisions/217-reader-restore.md)
per reader for the immutable bundled index, guide and color documents.
Keep the normal dispatch, fresh parse, document identity and delivery checks.
Reuse only matching assets and geometry at the current CSS width. Reflow
on width changes. Bypass reuse on reload. Discard obsolete branches
and keep this state out of profile records.
See the [shell contract](docs/contracts/shell.md) for queue limits.
For isolated pages, give a typed reason for each failure and offer one manual
retry only where [repeating may help](docs/decisions/095-page-session.md#failure).
Paint tall pages as bands and discard any that miss the current view or size.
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
sandboxed renderer per document and broker-only networking. A [local file](#local-file)
requires a fresh sandboxed script worker per run and no networking at all.
Validate version, sender, authority, IDs, sizes, offsets and variants before allocation or mutation.

One pure [session](docs/decisions/095-page-session.md) per tab decides the
order of broker and renderer work and performs no I/O. Issue document
numbers once per process. Take renderer operations from the launcher
connection's counter. Retire each opened document with exactly one cancel.
Fetch only names from that document's own scans. Use one launcher operation
for the manifest and its v4 scan. Require a [broker receipt](docs/decisions/101-session-v4.md)
with a two-bit style mask on HTML success and zero on all other outcomes.
Before reading from a [Swift broker pipe](docs/decisions/097-broker-service.md),
admit one reader per pending call. Recheck liveness on each pipe wait.
At [Rust receipt admission](docs/decisions/111-broker-freshness.md), check
for undrained effects first. Require the current document and outstanding
broker operation in its open or fetch phase before reading either buffer
or allocating. Recheck the ticket when applying the result.
At the [session boundary](docs/decisions/153-audit-pipeline.md), require
canonical fragment-free broker URLs, role-matched media and lengths, and
empty failure payloads with consistent status fields. Fail malformed current
receipts without scheduling dependent work. Apply the same queue and copy
lifetime to both services. A busy reply preserves the last effect. An
accepted stale reply ends its copy lifetime without reading reply bytes.
Keep the style mask through every scan, band and resize. Expose the trusted
request window on both scan and raster effects so the shell can bound
replies before reading them. Match each reply to
its operation and expected phase or exact window. Commit the validated
title with the first visible frame and keep it stable across reflows.
The offline reader does not link this component.

The [renderer contract](docs/contracts/isolation.md) requires fresh Wasmi
instances with zero imports for isolated rendering. Ayan approved Wasmi
only for that boundary. Native document processing stays restricted to
trusted bundled fixtures.

In a separate [XPC raster fixture](docs/decisions/169-xpc-raster.md),
link the isolator and import-free guest into the ad hoc signed service.
Accept one fixed synthetic v2 operation per activation with no page input
or nested tool. Before resuming either end of the XPC connection, require
the signed caller role and build UUID at the service and the exact service
role and sealed CDHash at the client. Check the full trusted reference and
an explicit empty refusal on repeat within the same activation. This fixture grants
no authority and cannot establish pre-entry selection, fresh worker
exit, cancellation or process resource enforcement.

In the separate [local development XPC test](docs/decisions/175-signed-xpc.md),
verify the sealed service on disk before connection. Require the same
role and CDHash for messages, a responsible app constraint with team
and identifier, and the signed caller leaf, team, role and build UUID.
Keep ad hoc and development runs explicit. The [managed service review](docs/decisions/184-service-contract.md)
leaves exact selection before entry, fresh execution and terminal
accounting open. No production switch.

In the opt-in [packaged renderer build](docs/decisions/083-packaged-renderer.md),
run only the sealed styled document through a signed launcher and the ordinary
interpreter binary. No test probe, network entitlement, external page input
or personal profile belongs on this path. Require fresh children, verified
peer and tool identities, exact replies and both live and final resource
checks. Exercise the same service off-main through a profile-free packaged
reader queue. Commit the trusted fixture metadata and verified pixels only
on the current ticket. Stop, closure or a refused frame may never install
the replacement. Share each absolute monotonic deadline with the signed
launcher. On active Stop, retire the job before signalling the child owner.
Require confirmed termination and reap with no frame before acknowledging
that stop. Only an explicit new read after confirmed raster cancellation
can start the second generation on the same service. Keep standard
reader navigation unchanged.

For the separate [v4 launcher](docs/decisions/099-page-launcher.md),
only the paired local fixture build may send page packets. Require a rising
operation per connection, a matching header, bounded pipes through EOF
and one deadline through Rust reply validation. Confirm child disposition
before reuse. A stop or late result never publishes a frame. Keep this
route separate from both sealed studies and the ordinary app.

On the ordinary [v4 Raster path](docs/decisions/151-raster-owner.md),
verify ordinary SIGCHLD handling before spawn and retain one wait owner.
Require a pending nonblocking wait before one forced stop. Allow 250 ms
for synchronous cleanup without extending publication. Retire admission
on uncertain ownership, late cleanup or invalid terminal usage. Only
a matching terminal wait with per-child CPU and peak within budget
may confirm Stop. In a separate signed fixture build, stop a resistant
worker during observed v4 paint, exercise loss of the sole lease writer
and require explicit recovery. Keep atomic launch adoption blocked.

For the opt-in [bound Raster service](docs/decisions/128-bound-raster.md)
on macOS 14.4+, apply the same sealed signing identifier and CodeDirectory
hash to strict offline preflight and Foundation launch. Never retry by
pathname. Give Foundation sole ownership through termination. Require
bounded child CPU and peak memory evidence and a matching termination
signal after caller loss before acknowledging Stop. Retire on uncertain
termination or identity. Keep the existing per-child wait owner in the
default fixture build pending equivalent accounting and forced termination.

For local sandboxed verification only, the owner authorized an existing
Apple Development identity on 2026-12-22 at 15:14 ET. No certificate
creation, account changes, enrollment, new grants, distribution or public
activation. Keep the opt-in [signer check](docs/decisions/100-local-identity.md)
separate from ad hoc tests. Absence or ambiguity must never silently
downgrade a requested signed run.

In the separate [launch binding check](docs/decisions/104-launch-binding.md)
on macOS 14.4 or later, require the OS to enforce the trusted parent's
identifier and CodeDirectory hash pins at launch after strict offline
validation. Check two synthetic arm64 helpers with the same identifier.
Each must run under its own pin and exit cleanly. Changing the executable
at the validated path before launch must yield no helper output and no
unconstrained retry. Keep the app, both services and their existing launch
and cleanup requirements unchanged.

In a separate [suspended child study](docs/decisions/133-owned-launch.md),
inspect only a fresh, unreaped, sandbox-inheriting synthetic child.
Require dynamic validity against both parent-sealed pins before the
owner resumes it or writes input. Reject changed identity with no
entry marker. Confirm terminal status and per-child usage under one
wait owner, including forced termination after ignored SIGTERM.
Do not treat suspension as an atomic launch constraint or replace
any existing launch or wait owner.

In the isolated [single-use owner study](docs/decisions/141-atomic-owner.md)
on macOS 14.4+, require the OS to bind the sandbox-inheriting owner
to the same identifier and CodeDirectory hash as strict offline preflight.
Allow one fork of that image for fixed synthetic work, with no second
executable and only async-signal-safe calls in the child. Require the
owner alone to confirm terminal status and usage for that child, including
forced Stop after ignored SIGTERM. Foundation alone waits for the owner.
Do not rely on this arrangement for either service or public input.

In the separate [cooperative release study](docs/decisions/142-release-handshake.md),
start only a sandbox-inheriting synthetic helper with no work or page
input. Check the live child against both sealed pins before assigning
an operation. Require a fresh one-use grant for that child and operation
and a current final approval before any page read. Withhold the payload
until approval is acknowledged. Measure zero early page reads, reject
invalid or expired grants and honor revocation. Require one exclusive
wait owner and per-child terminal usage. This cannot enforce identity
before entry or replace launch binding in either service.

Both services start workers under the [worker contract](docs/decisions/236-worker-contract.md)
that Ayan accepted on 2026-12-23 for offline use. It replaces selection
of the image by the system before entry.

- Start each worker suspended, with two private pipes, null stderr, no
  environment and only its operation numbers and role as arguments.
- Watch it for exec, fork and exit. Then check the running image against
  its sealed identifier, exact code hash and, in a developer build, signing
  team. Send a page, address or request only after that check passes.
- Allow one operation, which for the broker is one document. Stop a worker
  with SIGKILL. Return its slot only on that worker's own final status and
  usage within the S03 ceilings.
- Refuse on any failure. Never retry it or use another launch. A refused
  image, an uncertain end or missing usage closes admission in that service.
- A worker must end when its parent does, including while it is held.
  Its status and usage are lost in that case.

Another process of the same user can wake a held worker early. An
unapproved image could then run briefly in the service's sandbox without
any page data. Ayan accepted this for both roles. Public loading and
every permission stay as they were. The unshipped network child installs the
same limits before it opens evidence, claims sockets or reads a request.

The [reusable Mac browser](docs/decisions/311-reusable-https.md) accepts
ordinary public HTTPS addresses in the address bar. Test public sites without
per-site approval. The one-page trial is complete. Until the reusable path is
connected, the bundled reader and Open File package stay offline.

- Send only a public HTTPS address to the session. Leave all other text to
  the bundled reader. Keep the committed page, address, title and history
  until the replacement commits.
- Stop, Close and a new address retire a load at once. No later answer may
  change the tab. Require the broker child's confirmed end before any pixel.
  Bind that result to the tab and document through repaint. A negative
  or missing result must not send a raster request or replace the page.
- Draw pages at the window's [real density](docs/decisions/249-crisp-pages.md),
  counted in frame pixels under the same ceilings. Lower it for a window that
  one frame cannot hold, and once for a page whose dense frame fails. Say so
  in the window. Never raise a ceiling for sharpness.
- Scroll wide web pages horizontally at the current zoom. Keep the CSS
  viewport, media selection, fixed elements and original frame limits.
  A pan changes only the visible columns. Move pixels, clips and links
  together, clamp to visible content and ignore results for older positions.
- Never record, save, bookmark or reopen a web page, with or without consent.
- Only the signed sandboxed broker may have the outbound grant. Retain
  signature, child identity, permission and resource checks. Use a reusable
  signed app without a terminal confirmation or single-load limit. Stop
  and alert Ayan immediately on suspicious behavior. Resolve ordinary test
  failures without weakening protections. Run focused checks as work proceeds
  and the full suites before merging to main.

For the separate [offline launch study](docs/contracts/isolation.md#renderer-isolation-and-ipc),
require both XPC directions to enforce the local build's signing identities
before processing messages. Verify the nested raster executable against
its signed parent’s pin before every spawn. Reject mismatches without a
frame. Ad hoc checks assume a trusted, unchanged test bundle and confer
no distribution or public loading authority.
For rows 28–30 only, forward the signed client's bounded discovery and
raster packets after exact comparison with the launcher's signed fixtures.
Refuse wrong roles, sequence, sizes or bytes before spawning. Foundation
decodes control metadata before these checks, so keep both peers test-only.
Keep pre-input cancellation. In a separate fixed first-tab job, require
[observable paint progress](docs/decisions/071-paint-checkpoint.md)
before stopping the disposable child. Require a confirmed reap under the
same limits, no frame bytes and exact recovery only on an explicit new
request to the same launcher. Keep these controls outside page accounting.

In the signed page study only, bind [fixture reloads](docs/decisions/074-tab-recovery.md)
to the real reader's pending ticket and fresh isolated color rasters.
Require a confirmed premature child exit and an idle interruption of
the launcher that supplied the displayed frame. Preserve pixels, scene
and history, reject a stopped success after a newer reload and keep
sibling input responsive.
Recover only on explicit Reload with a new child. Use a separately pinned
test launcher after interruption. No additional grants or live loading.

Launch the controlled broker with an empty environment, working directory
`/`, private stdin and stdout pipes and write-only null stderr. Exclude
all other inherited descriptors at spawn or refuse the launch. Keep
the existing [child arguments](docs/decisions/082-broker-stdio.md).
In the [offline Rust broker](docs/decisions/087-broker-stop.md), use one
monotonic exchange deadline through admission, launch and reply acceptance.
Stop or expiry during either pipe direction retires the generation. Drop
both pipe ends and confirm terminal child status before releasing capacity.
Report cleanup failure separately from the triggering operation. Keep
unconfirmed children out of circulation without blocking on a pipe or
an unlimited wait. For each ordinary Rust child on Linux and macOS,
obtain terminal status, CPU microseconds and peak resident bytes from
[one matching wait](docs/decisions/134-broker-reap.md). Keep the evidence
local to the owning tab and document. Fail checked cleanup on invalid
usage even when a terminal wait releases the slot. Keep immediate SIGKILL
and the 250 ms polling allowance, including for a child ignoring SIGTERM.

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
the service and bridge tab before startup succeeds.
Share the [caller's absolute deadline](docs/decisions/090-broker-lease.md)
through service validation, Rust transfer and client acceptance. Admit
only a bounded future deadline and a read-only cancellation pipe.
On active Stop during a partial synthetic reply require confirmed Rust
cleanup, an empty acknowledgement and rejection of the retired generation.
Recover only by explicit newer navigation on the same signed service.
Require checked cleanup before a successful close or page usage report.
No browser integration, live resource loads or extra privileges.

In the [packaged broker](docs/decisions/097-broker-service.md#packaged-service)
use one pinned XPC connection for concurrent documents. Verify the pinned
synthetic child before launch. Bind operations to the tab and document,
bound both directions and use one monotonic deadline and caller lease.
Require checked cleanup on release, expiry or caller loss. Retire a failed
owner before another load. If cleanup fails during an exchange, close
service admission before sending that reply, even if the caller never
requests release. Keep release available. Grant no network access and
keep probes separate. The [signed Rust owner check](docs/verification/network.md#signed-rust-broker-owner)
exercises forced Stop, lease loss, recovery and that refusal.

In the separate [broker owner study](docs/decisions/131-bound-broker.md)
on macOS 14.4+, launch only the pinned synthetic tool under the same
preflight and OS requirement. Limit the signed service to fixed wire 3
fixtures. Check stream inheritance, exact delivery, terminal status,
partial Stop and explicit recovery. A tool ignoring SIGTERM must fail
checked release even if it exits later. Never signal a numeric PID or
share Foundation's wait rights. Keep the packaged Rust owner unchanged.

The [signed composition](docs/decisions/096-signed-pages.md) connects
the Rust coordinator to both XPC services in a profile-free offline
build. Resolve only compiled test responses. Release the document broker
before the first raster and commit only checked replies to the current
session. Never load the socket child or grant network access in this build.

Judge its concurrent load in a second signed copy whose launch owners count
the workers they started, confirmed gone and held at once. Require exact
numbers. A process listing may only add a failure. Ordinary builds contain
neither the counters nor a way to read them.

In the opt-in [service signing study](docs/decisions/161-service-seal.md),
package both ordinary services together under fresh ad hoc test identities.
Check a responsible app signing identifier on each XPC service and a
parent service signing identifier on each tool. Preserve both XPC peer
requirements, signed build pairing, exact nested hashes and sandbox grants.
Report signature evidence separately from successful fixture delivery.
Neither establishes launch refusal, exclusive caller identity, atomic
worker binding or terminal accounting. Leave all ordinary builds unchanged.
For the [development variant](docs/decisions/168-team-seal.md) only,
use the previously approved local identity, require both signing and
team identifiers in each launch rule and preserve signed caller and
nested checks. No new credentials, grants or distribution.

In a separate [access test](docs/decisions/129-composition-access.md),
require all five signed roles in one offline composition to refuse read
and write opens on two external synthetic files, IPv4 loopback connect
and bind. Require working unsandboxed controls, an unchanged fixture and
no unexpected connection. In the composition study require the listener
to remain quiet for 50 ms per check so a pending loopback handshake has
time to reach the accept queue. Exercise both pinned service connections with
rejected calls and a successful page on the same driver. Keep test entry
points out of the default builds. This evidence applies only to the
instrumented roles and grants no authority. The separately selected
development-signed variant must also use the sealed launch requirement
for Raster, with no linked pathname fallback. Keep the broker's launch
owner and the ordinary service builds separate.

## Rendering

- **R01–R03** Decode UTF-8 incrementally with BOM, replacement and newline
  normalization. Reject unsupported encodings. Separate tokenizer and tree builder.
  Handle attributes, references, comments, doctype, raw text, void tags, implied
  structure, paragraph closure and malformed input with bounded progress.
  Build the tree as the HTML Standard's [insertion modes](docs/decisions/248-html-tree.md)
  do, for elements the engine can render. Supply omitted end tags and table
  parts, respect scopes, reopen formatting across blocks, split misnested
  elements and move stray table content ahead of the table. Refuse a page
  that exceeds the depth, step or copy limit. Join text around ignored tags.
  Read SVG and MathML by the [foreign content rules](docs/decisions/250-foreign-content.md).
  No element inside them may act as the HTML element of the same name.
  Treat `iframe`, `noembed`, `noframes`, `xmp` and `plaintext` content as text
  and never load anything for a frame. Select a quirks mode from the document
  type and follow only the quirks named in that decision.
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
  Match `:link` and `:any-link` on anchors and areas with href. Parse
  `:visited` without consulting history and never match it. Each carries
  class specificity. No selector grants permission to follow a link.
  In horizontal LTR offline documents, [width-aware styling](docs/decisions/201-media-width.md)
  accepts a finite nonnegative viewport width in CSS pixels. Evaluate
  sheet-level `@media` blocks in place, including up to four nested
  levels. Match `screen`, `all` or an omitted type with one or more
  width features. Allow a type alone. Compare `min-width`, `max-width`
  inclusively and `width` exactly. Use nonnegative px, em or rem
  lengths at the initial font size, or unitless zero. Reject lists over
  16 comma choices. A malformed or unsupported choice, more than eight
  features joined by `and`, or a feature body over 256 UTF-8 bytes
  makes that choice false. Ignore deeper blocks. Signal possible
  width dependence even on a miss. Without a valid width, ignore all
  media blocks. Preserve stylesheet eligibility, inline policy, lookup
  and cascade order. No imports, device or preference queries.
  In [HTML fixtures](docs/decisions/187-attributes.md), match unqualified
  attribute presence, equality, whitespace tokens, dash prefixes and
  nonempty prefixes and suffixes. Use HTML name and value casing with
  explicit ASCII `i` and exact `s` overrides. Count each test like a
  class. Reject unsupported syntax and bracket bodies over 512 UTF-8
  bytes under the list recovery rules below. Reject the entire list for
  more than 16 attribute tests in one outer arm. Read DOM strings only.
  Preserve inline style restrictions and never use selector text as a
  resource reference.
  In [structural selectors](docs/decisions/192-structural.md), count
  element siblings in current DOM order starting at one, including hidden
  elements. Support `:first-child`, `:last-child`, `:only-child` and
  `:nth-child()` with odd, even, integers and signed An+B for nonnegative
  n. Each contributes one class. Reject unsupported syntax, arguments
  over 64 UTF-8 bytes and coefficient magnitudes above 1,000,000 under
  the list recovery rules below. Reject the entire list for more than
  16 such tests per outer arm. Recompute positions
  after edits without repeated sibling scans or retained style fields.
  For [functional selector lists](docs/decisions/197-selector-lists.md),
  admit compound arguments only. Match any arm for `:is()` and `:where()`
  and require every arm to miss for `:not()`. Use the greatest valid
  argument specificity even on a nonmatching arm, except that `:where()`
  always adds zero.
  Inside positive `:is()` and `:where()` only, discard invalid arms
  including unsupported attribute or child syntax. No surviving arms
  means no match. Reject invalid arguments anywhere under negation
  to avoid widening it. Keep the outer selector list strict.
  Limit each function body to 2,048 UTF-8 bytes and nesting to four
  levels. Share 32 argument slots and the existing attribute and child
  test counts across one outer arm. Exhaustion rejects the entire rule.
  Reuse existing sibling positions without expanding alternatives.
  For [width-aware fixture packets](docs/decisions/203-width-packets.md),
  use the request width in CSS pixels on layout, discovery and paint.
  Do not infer it from band height or offset. Keep every style restriction,
  stylesheet admission rule, input ceiling and resource map intact.
  A changed width needs a fresh scan to identify newly visible resources.
  A raster request may only consume the resources it already carries.
  For [normal flow](docs/decisions/118-display-flow.md), compute `display:flow`
  as `block`. Combine `flow` with either `block` or `inline` in either order
  to select that existing display mode. Reject the whole declaration for
  unsupported combinations. Accept [`contents`](docs/decisions/137-display-contents.md)
  alone. Compute it to block on the document element and none on the
  listed exceptional elements, including images and line breaks.
  Preserve hidden and metadata suppression.
  Accept [list-item](docs/decisions/145-list-flow.md) alone or with
  one `block`, one `flow` or both in any order. Compute a distinct
  block-flow list item. Accept [inline list items](docs/decisions/164-inline-list.md)
  with one `inline`, one `list-item` and optional `flow` in any order.
  Keep this distinct inline mode through explicit inheritance. Blockify
  it on the document element, preserving the marker. Inherit `list-style-type` independently of
  display. Support disc, circle, square, decimal, alphabetic and roman
  types, both positions and the shorthand, and make `li` a
  [list item by default](docs/decisions/252-list-inline.md). Refuse marker
  images. Keep markers out of search, copying and link names.
  Accept [flow-root](docs/decisions/155-flow-root.md) alone or with
  one `block`, one `list-item` or both in any order. Preserve the
  independent inner mode and optional marker through explicit inheritance.
  Accept [run-in](docs/decisions/166-run-in.md) alone or with one
  `flow`, one `list-item` or both in any order. Blockify a run-in at
  the document root. Inside a plain flow run-in, use the corresponding inline
  role, retaining any list marker. Accept [atomic flow roots](docs/decisions/171-atomic-flow.md)
  as `inline-block` alone or `flow-root` with one of `inline` and
  `run-in` and an optional `list-item` in any order. Reject competing
  modes as a unit. Blockify these on the document root to ordinary
  block flow with the same marker flag. Inlinify block children of
  plain run-ins as independent inline flow roots. Stop this adjustment
  at independent contexts.
  In [offline tables](docs/decisions/172-table-flow.md), accept `table`
  alone or with one `block`, `inline` or `run-in` in either order.
  Accept [`inline-table`](docs/decisions/178-table-roles.md) alone as
  `inline table`. Blockify inline and run-in tables to `table` at the
  root and on grid or flex items. Inlinify table wrappers inside plain run-ins. Accept
  `table-column`, `table-column-group`, `table-caption`, `table-row`,
  `table-cell`, `table-row-group`, `table-header-group` and
  `table-footer-group` individually. Preserve distinct computed roles
  through inheritance and blockify internal roles on the document root.
  Keep the reader unchanged. In styled fixtures give HTML table elements
  these roles as [UA defaults](docs/decisions/247-html-defaults.md) below
  every author rule. Add the HTML edges and text styles listed there for
  definition lists, figures, rules, field sets and small inline elements.
  Map the legacy table attributes to hints that any author rule overrides.
  Drop the margins of lists inside lists and never display a `form` that
  stands directly between table parts.
  Lay out `svg` as one empty replaced box sized by its attributes, rules and
  `viewBox`, 300×150 by default, whatever it contains. Offer its first `title`
  as its label. Drawing shapes needs a separate decision. Lay out `iframe`
  as an empty box.
  Keep `li` a plain block as described in [list items](docs/decisions/145-list-flow.md).
  Accept [ruby](docs/decisions/174-ruby-flow.md) alone or with one
  inline, block or run-in outer role in either order. Default to inline.
  Keep standalone ruby-base and ruby-text distinct through inheritance.
  Blockify root ruby containers and convert root internal roles to block.
  Reject unsupported combinations as a unit. Keep HTML defaults unchanged.
  For [implicit grids](docs/decisions/177-grid-flow.md), accept `grid`
  alone or with one block, inline or run-in keyword in either order.
  Accept `inline-grid` alone. Default to block. Preserve the inner
  mode at the root and through inheritance. Blockify grid items through
  boxless wrappers. Leave HTML defaults and the reader unchanged.
  Accept [flex](docs/decisions/176-flex-flow.md) alone or with one
  block, inline or run-in outer role in either order. Accept standalone
  inline-flex. Compute inline and run-in flex at the document root
  as block flex. Apply CSS Display blockification to each flex
  item, including through contents wrappers.
  Reject competing roles as a unit. Keep HTML defaults unchanged.
  For [flex alignment](docs/decisions/232-flex-layout.md), cascade
  non-inherited `gap`, `row-gap`, `column-gap`, `justify-content`,
  `align-items` and `align-self`. Accept nonnegative px, em, rem or
  percentage gaps. Allow custom properties in each. Reject safe and
  unsafe modifiers, last baseline and other unsupported values as a unit.
  Accept nonnegative `flex-grow` and `flex-shrink` numbers, `flex-basis`
  as auto, content or a gap-style length, and the `flex` shorthand.
  Accept all four `flex-direction` keywords, `flex-wrap`, the
  `flex-flow` shorthand and `align-content`.
  For [grid tracks](docs/decisions/243-grid-tracks.md), cascade non-inherited
  `grid-template-columns` and `grid-template-rows` with lengths, percentages,
  calc, fr, auto, min-content, max-content, minmax and repeat, including
  auto-fill and auto-fit. Accept `grid-auto-columns`, `grid-auto-rows`,
  `grid-auto-flow` as row or column, `grid-column`, `grid-row` and their
  start and end longhands with numbers and spans, `justify-items` and
  `justify-self`. Reject names, areas, dense packing, subgrid and lists
  above 1,000 tracks as a unit.
  In offline fixtures accept [position](docs/decisions/182-position-flow.md)
  as static (initial), relative, absolute, fixed or [sticky](docs/decisions/214-sticky-flow.md).
  Cascade the four physical insets and `inset` as auto, zero, signed
  lengths, percentages or additive calculations. Sticky top uses
  only supported lengths. For positioned siblings support auto or a nonnegative integral
  z-index in the signed 32-bit range. Resolve position before display
  adjustment. Blockify absolute and fixed boxes before run-in adjustment and
  preserve box suppression, contents and independent inner roles.
  In [horizontal fixtures](docs/decisions/183-float-flow.md), cascade
  non-inherited `float` as none, left or right. Blockify a floated
  outer display after inheritance. Keep list markers, flex, grid and
  table containers, boxless contents and suppression. Internal table
  and ruby roles become blocks. Keep the root and grid and flex items
  in their existing layout contexts. Absolute and fixed elements
  compute float to none, independent of declaration order.
  In offline styled fixtures, cascade [box-sizing](docs/decisions/188-box-sizing.md)
  as content-box (initial) or border-box. Keep it non-inherited unless
  explicitly inherited. Reject malformed declarations as a unit.
  Cascade non-inherited [box limits](docs/decisions/230-box-limits.md)
  through min-width, max-width, min-height and max-height. Accept auto for
  a minimum, none for a maximum, or a nonnegative length, percentage,
  additive calc or [size comparison](docs/decisions/271-responsive-limits.md).
  Support CSS-wide inherit, initial and unset and custom
  properties. Reject anything else as a unit. Treat image width and
  height attributes as hints that any author declaration overrides.
  In styled fixtures, [font](docs/decisions/198-font-shorthand.md)
  sets size, family, weight, style and line height together at its own
  cascade priority. Accept optional style and weight in either order,
  then a required size, optional slash and line height, and a required
  family list using the existing faces. Reset omitted fields to normal.
  Support standalone inherit, unset, initial, revert and revert-layer.
  Reject unsupported combinations or unavailable query widths as a unit.
  Resolve sans-serif, ui-sans-serif, system-ui, Arial, Helvetica,
  Verdana, Geneva and Liberation Sans to a pinned Liberation Sans face.
  Verify the four [sans-serif files](tests/fixtures/SANS-SHA256SUMS)
  independently. Preserve the original benchmark manifest byte for byte.
  Use the same four genuine weight and slant variants for measuring
  and painting. Preserve the serif default and monospace sizing.
  In eligible offline sheets, [bundled faces](docs/decisions/221-bundled-faces.md)
  bind a family alias to one pinned Liberation Serif or Mono face per
  weight and style slot. Require an exact `url(bundled/fonts/FILE.ttf)`
  from the eight embedded files. Allow quotes and an optional TrueType
  format hint. Never resolve a path, consult host fonts, discover or
  fetch a resource. Ignore unsupported or malformed rules. Limit each
  body to 1,024 UTF-8 bytes, each alias to 128 and each style pass to
  64 distinct aliases. Later valid definitions win a slot. Match style
  before weight using the existing upright/italic and regular/bold
  choices. Resolve the first available family in longhand or shorthand
  lists, preserving the request for inheritance. Use the actual selected
  file for Latin measurement and ink. Keep all style masks and budgets.
  In horizontal LTR fixtures, cascade [logical edges](docs/decisions/199-logical-edges.md)
  for `margin-inline`, `padding-inline`, `margin-block`, `padding-block`
  and each `-start` and `-end` longhand. Inline maps to left then right,
  block to top then bottom. Apply one value to both ends or two in order.
  Reject invalid lists as a unit. Share physical side priority, CSS-wide
  resets and used lengths. Keep RTL and vertical writing out of scope.
  Map [logical sizes and insets](docs/decisions/268-logical-sizing.md)
  in the same horizontal LTR flow. Share width and height slots with
  `inline-size` and `block-size`, including min and max limits. Use
  the corresponding physical grammars. Apply `inset-inline` and
  `inset-block` as one or two offsets, and each start or end longhand
  as one. Preserve priority across physical and logical spellings.
  Inherit [text-align](docs/decisions/189-text-align.md) in styled fixtures.
  Retain start (initial), left, center, right and end as distinct values
  through `Computed::text_align()`. Ignore unsupported declarations as a unit.
  For [ordinary block overflow](docs/decisions/212-overflow.md), cascade
  one non-inherited `overflow` keyword for both axes. Accept visible
  (initial), hidden, clip, auto and scroll. Ignore unsupported values
  as a unit. Keep computed overflow separate from wrapping.
  Inherit [overflow-wrap](docs/decisions/194-overflow-wrap.md) as normal
  (initial), anywhere or break-word. Cascade word-wrap as the same property.
  Reject unsupported values as a unit. Expose `Computed::overflow_wrap()`.
  Inherit [text spacing and case](docs/decisions/231-text-spacing.md).
  Accept normal or signed px, em and rem for `letter-spacing` and
  `word-spacing`, one signed length or percentage for `text-indent` and
  none, uppercase, lowercase or capitalize for `text-transform`. Reject
  other values as a unit. Reset all four on form controls by default.
  Map case through standard scalar mappings, at most three scalars for
  each source scalar, and keep the source for every text consumer.
  In styled fixtures accept [`::before` and `::after`](docs/decisions/242-generated-content.md)
  after a selector's subject. Cascade `content` as none, normal or up to
  16 strings, `attr(name)` and `counter(name)` pieces, and `clear` for [either side or both](docs/decisions/255-beside-floats.md). Reject
  other values as a unit. Resolve `counter-reset`, `counter-increment` and
  decimal `counter(name)` in document order with at most 64 active
  counters. Limit a document to 8,192 generated boxes and
  256 KiB of generated text and omit later boxes. Keep generated nodes
  out of the document, scripts and resource discovery.
  Inherit `visibility` as visible (initial) or hidden and reject collapse.
  Cascade non-inherited `opacity` as a number or percentage clamped to 0–1.
  Cascade non-inherited `box-shadow` as none or up to eight outer layers
  with a blur of at most 128 px. Reject inset layers as a unit.
  For [white-space](docs/decisions/123-space-flow.md),
  accept collapse and wrap alone or together as normal, and preserve
  together with nowrap as pre. Accept [nowrap](docs/decisions/124-nowrap.md)
  alone or with collapse. Accept [pre-line](docs/decisions/130-text-breaks.md)
  and its aliases `preserve-breaks`, `preserve-breaks wrap` and
  `wrap preserve-breaks`. Accept [pre-wrap](docs/decisions/147-preserve-wrap.md)
  and `preserve` alone or paired with `wrap`. Accept
  [break-spaces](docs/decisions/163-space-finish.md) alone or paired
  with `wrap`, and `preserve-breaks` paired with `nowrap`. Either order
  is valid for each pair. Inherit the mode. Support [white-space-trim](docs/decisions/156-space-trim.md)
  as a non-inherited longhand and one contiguous shorthand component.
  Accept none or any nonempty subset of discard-before, discard-after
  and discard-inner, in any order and without repeats. Reset omitted
  components to their initial values. Keep normal, pre, pre-line and
  pre-wrap standalone. Reject unsupported combinations as a unit.
  Read the computed mode and flags through `white_space()` and
  `white_space_trim()` respectively.
  In [offline block transforms](docs/decisions/213-basic-transforms.md),
  cascade non-inherited `transform` as none or up to 16 ordered functions.
  Accept translate, translateX and translateY in px, percent or bare zero
  and scale, scaleX and scaleY with positive unitless factors. Limit
  each function body to 256 UTF-8 bytes and each cumulative axis scale
  to 1/16 through 16. Reject an invalid list as a unit. Resolve percentages
  and the default center origin against the final border box.
  In ordinary in-flow blocks, move and scale completed paint, clips,
  text, link hits and fragment targets together. Retain layout slots and
  allow painted overflow to extend document height. Keep existing font,
  geometry and frame limits. Defer other transform functions, custom
  origins, stacking contexts and positioned descendants.
  Paint [physical border colors and rounded corners](docs/decisions/215-rounded-borders.md)
  on fixture boxes. Resolve a single nonnegative radius or an
  elliptical pair separated by a slash. Normalize overlapping corners
  against the used border box. Use the same curves for background
  layers, uniform solid rings and pointer hits. Preserve rectangular
  layout space and the existing hit limits.
  In [offline backgrounds](docs/decisions/211-gradients.md), support
  a single two-color linear gradient along a cardinal axis. Keep the
  base color independent from background-image. A background shorthand
  resets both. Sample at pixel centers in original box coordinates
  with premultiplied sRGB and composite onto the base. Keep ordinary
  computed styles inline. Use owned optional data for decorated boxes.
  For [solid sRGB](docs/decisions/125-modern-rgb.md), accept three
  space-separated numeric or percentage channels in any combination
  in `rgb()` and `rgba()`, with optional slash alpha. Keep legacy comma
  channels uniform. Limit either argument list to 1,024 bytes. Accept
  [bounded calculations](docs/decisions/146-rgb-calc.md) for each channel
  and alpha. Keep numbers and percentages distinct. Resolve font lengths
  inside `sign()` with the winning font sizes. Map final NaN to zero,
  clamp infinities and finite values, then round once to RGBA8.
  Reject missing components and unsupported expressions as a unit.
  Accept [HSL literals](docs/decisions/193-hsl.md) with either `hsl()`
  or `hsla()` under the same 1,024-byte argument limit. Wrap finite
  numeric degrees and deg, grad, rad or turn angles. Clamp saturation
  and lightness to 0–100. Require percentages in comma lists and allow
  numbers or percentages independently in space lists. Accept optional
  numeric or percentage alpha after a comma or slash respectively.
  Convert once to straight sRGB bytes. Reject missing channels, relative
  colors and HSL math. Apply the same variable and invalidation rules.
  Match `:root` on the document element. Cascade case-sensitive
  [custom properties](docs/decisions/154-variable-color.md) and inherit
  their computed tokens. Substitute `var()` in solid foreground, background
  and border colors, including RGB math and HSL literals, without joining
  tokens. In [box declarations](docs/decisions/207-variable-edges.md),
  accept substitution for width, height, box-sizing, margin, padding,
  logical edges and supported border widths and styles. Preserve the
  existing additive edge math, unit restrictions and side ordering.
  Invalid computed shorthands unset every covered side at their own
  priority. Malformed references leave the preceding choice intact.
  Count fallback references in cycles. Missing or invalid variables
  may use a fallback. A winning declaration invalid after substitution
  computes as unset, including all affected border shorthand fields.
  Bound names, dependencies, nesting and expansion independently of the
  color function byte cap.
- **R06** Normal block, inline, hidden and anonymous line boxes. Content width,
  auto sizing, explicit height, margins, borders, padding, background, color,
  family, size, weight, line height, decoration and whitespace. Resolve px, em,
  rem and percentage widths. For margin, padding and line height, support
  [bounded additive calculations](docs/contracts/rendering.md#calculated-edges).
  For [calculated dimensions](docs/decisions/269-calculated-dimensions.md),
  apply the flat additive edge grammar to width and height, including
  logical aliases. Resolve font terms before inheritance. Retain any
  dependence on a percentage basis, even when its coefficient cancels.
  Resolve against the current containing axis before applying the zero
  floor, box sizing and limits. Leave height automatic if its percentage
  basis remains indefinite.
  Accept [size comparisons](docs/decisions/270-size-comparisons.md)
  in physical and logical dimensions and their limits. For `min()` and `max()`, allow
  one or more additive arguments with at most one percentage-dependent
  argument. For `clamp()`, allow two fixed bounds around a fixed sum
  or single percentage. The lower bound wins if the bounds conflict.
  Share the 32-term and 1,024-byte budgets across the entire function.
  Expose dimensions and edges as owned lengths through computed style accessors.
  For border-box, subtract used padding and solid borders from each
  definite dimension after resolving percentages, flooring the content at
  zero. Margins stay outside. Preserve computed lengths, auto sizing and
  intrinsic content dimensions. Use the resulting content sizes for child
  layout, image ratios, intrinsic contributions and known query widths.
  Clamp used content sizes to the [box limits](docs/decisions/230-box-limits.md),
  with the minimum winning. Cover blocks, floats, atomic and positioned
  boxes, images, controls, flex and grid items and containers, and table
  widths above their content floor. Drop percentage heights without a
  definite containing height. Ignore cyclic percentage widths while
  measuring and let fluid images compress to their minimum. Scale images
  with two auto sides by ratio. Place links and hits on the used boxes.
  Apply [preferred aspect ratios](docs/decisions/263-aspect-ratio.md)
  in horizontal block flow and to pictures, including reserved space
  before decoding. Derive an auto side from a definite side, using the
  selected sizing box. Preserve two definite dimensions. An `auto` ratio
  paired with a number uses the intrinsic ratio when available. Keep
  the bitmap's natural proportions separate from its layout ratio.
  In [offline styled forms](docs/decisions/210-form-paint.md), paint
  single-line text and password inputs, checkbox and radio states,
  submit and button inputs and simple button labels as inert content.
  Paint [closed choices, lists and multiline fields](docs/decisions/259-form-boxes.md)
  from markup. Size a choice to the widest option and show the last selected
  option or the first enabled one when closed. Limit list size to 256 rows.
  Wrap textarea text with preserved lines and clip it to its content box.
  Show hints on empty text fields only. Never expose an unsupported input
  value or password hint. Keep labels in normal flow. Apply author styles over
  [browser default sizes and margins](docs/decisions/257-page-details.md),
  reserve intrinsic dimensions, suppress hidden controls and clip text
  and link hits to the visible box. Mask password values before measurement
  and scene construction. Never emit those values in output or diagnostics.
  Read only static markup, with no activation, live editing, submission,
  native widgets or changes to script or network authority.
  Resolve [calculated line height](docs/decisions/110-line-calc.md) with the
  element’s computed font size as the percentage basis. Support bounded
  [line-height arithmetic](docs/decisions/115-line-sign.md) with groups,
  multiplication and `sign()` inside `calc()`. Use `cqw` only with a known
  content width on the nearest horizontal inline-size block container,
  including an atomic block container. Treat a percentage width that
  depends on a run-in destination as unresolved during the cascade.
  Preserve the prior cascade choice when that context is unavailable.
  Clamp the final result at zero. Preserve the [computed line height](docs/decisions/180-line-normal.md)
  as the initial keyword `normal`, a unitless factor or a pixel length.
  Inherit the computed value unchanged. For layout, take `normal` from the
  [font's ascent, descent and gap](docs/decisions/257-page-details.md), each
  rounded, and scale factors by the current font size. Keep
  length-percentage results fixed in pixels. For edges, resolve font units during
  style computation and percentage terms against
  the containing width on each layout. Clamp calculated padding to zero
  only after resolving the sum. Collapse ordinary sibling margins. Verify empty
  blocks, overflow, long words and fragmented inlines. A block flow
  root contains its children's margins, including the last margin in
  auto height. Collapse its outer margins with adjoining siblings,
  never through the root itself. Allow margins to collapse through
  empty ordinary blocks without a separating edge, height or line, and
  [between a parent and its first and last child](docs/decisions/254-joined-margins.md).
  Start a box that clears floats below them or at its margin, never both.
  Place tables, block pictures and independent boxes [beside floats](docs/decisions/255-beside-floats.md)
  where they fit, and never over them.
  Keep the entire principal box of a linked flow root hittable.
  In horizontal LTR flow align each finished line within the block's
  content interval after float exclusions. Leave start and left at the
  leading edge. Shift center by half the positive spare width and right
  and end by all of it. Move inline decoration, images and hits together.
  Keep outside markers and intrinsic widths independent. Resolve tabs
  before shifting. Exclude hanging pre-wrap spaces and tabs at soft
  breaks from alignment but retain their painted and linked advances.
  Count fitting whitespace on forced and final lines and keep overflowing
  lines at the leading edge. Defer justification and other directions.
  Add [letter spacing](docs/decisions/231-text-spacing.md) after every
  Latin cluster and word spacing after each space or no-break space.
  Retain kerning. Measure, wrap, paint, underline and hit-test the
  rendered characters. Search, copy and expose the source characters,
  mapping each source prefix to its rendered advance. Never divide one
  source letter's expansion. Indent only the first formatted line of a
  block container and count that advance in fitting, alignment and
  intrinsic widths. Count rendered scalars against the 4,096 run limit.
  Draw solid [underlines, overlines and lines through text](docs/decisions/252-list-inline.md)
  in the color of the box that declares them. Refuse other line styles.
  In styled horizontal lines, keep ordinary break opportunities first.
  With anywhere or break-word, split a still overflowing identifier or link
  between complete Latin clusters on a fresh line. Preserve combining marks,
  inline edges, decoration and hits. Suppress emergency breaks when white-space
  forbids wrapping. Only anywhere reduces minimum intrinsic width. Keep
  preferred widths and validate whole runs before fitting any prefix.
  Collapse whitespace as in normal flow for nowrap, but allow overflow
  instead of soft wrapping.
  Preserve forced breaks and preformatted newlines. In pre-line, wrap as
  in normal flow but force a break at each normalized newline. Discard
  adjacent collapsible spaces and tabs across inline boundaries. Respect
  the space owner and the common ancestor at image boundaries.
  In pre-wrap, preserve spaces and tabs, force normalized newlines and allow
  a soft break after each maximal sequence of spaces and tabs. Exclude
  trailing pre-wrap whitespace from fit while retaining its full advance
  for paint and link hits. In break-spaces, preserve newlines and count
  every space and tab toward fit, including trailing ones. Allow a break
  after each, even between adjacent separators. Align preserved tabs
  to eight-space stops from the block content edge on each line.
  In preserve-breaks nowrap apply pre-line collapse and forced breaks
  without soft wrapping. Preserve decoration and link hits on overflow.
  Before collapse and line fitting, discard adjacent collapsible whitespace
  outside the requested edges. For inner trimming, remove leading and
  trailing document whitespace inside inlines. In blocks trim through the
  last leading newline and from the first trailing newline, retaining
  indentation on content lines. Keep explicit breaks and image boundaries.
  In styled normal flow, `display:contents` contributes no box, anchor
  coordinate, decoration or hit area of its own. Lay out text and child
  boxes in place. Preserve DOM relationships, inheritance, link ownership
  and descendant targets. Place one outside marker for each styled
  block list item with a visible marker type. Preserve the block width,
  line breaks, first-line alignment and link ownership. For inline
  list items, include the visible marker and its preserved space in
  the first fragment's line fitting, painting, focus and hits. Keep
  it with an immediately following word. Share numbering across
  inline and block items without repeating a marker on wrap. Count items
  even with marker type none. Scope numbering to boxed lists and
  restore outer numbering on exit. For inline-content run-ins, collect
  sibling sequences through boxless wrappers and intervening whitespace.
  Prefix the deepest following ordinary block after its outside marker.
  Otherwise start a separate group with following inline content. Keep
  source inheritance, targets, link order and numbering. Place a run-in
  list marker inside its inline box. Fit an inline or run-in
  flow root as one indivisible margin box. Resolve percentages at its
  destination, use zero auto margins and shrink auto width to fit
  between the minimum and preferred widths. Contain child margins,
  indentation, wrapping and optional inside marker in a fresh context.
  Align the last in-flow line baseline, using the bottom margin edge
  for an empty context. Translate decoration, images, linked areas,
  descendant targets and overflow together. Keep traversal iterative
  and all measurements local to one layout.
  In styled horizontal block flow, place leading floats against the
  chosen side in source order. Shrink auto widths between intrinsic
  bounds. Exclude their margin boxes from following lines, moving
  below obstructions when necessary. Restore line width as floats end.
  Share exclusions through ordinary blocks and contain them in auto
  height flow roots. Carry image sizes, targets, decoration and links
  through placement. Keep the [fixture limits](docs/decisions/183-float-flow.md)
  for later floats and clearance. Count each pinned float or position call
  once after all its computed assertions and reset checks. The
  [MDN tile control](docs/decisions/084-mdn-delegation.md#horizontal-floats)
  now expects four 76 px tiles per row at 320 px. Keep the same frame
  and event requirements.
  In horizontal styled flow, pair adjacent text-only ruby-base and
  ruby-text siblings, including anonymous containers and a single text
  base inside ruby. Center Latin runs in the wider column, place the
  annotation above its base, hide identical annotations and add only the
  needed top space to the line. Preserve source styles, targets and link
  hits. Wrap at ordinary separators between columns, never inside a pair.
  Use the same columns inside block ruby and moved run-ins. Leave complex
  structures to ordinary flow as described in ADR 174.
  In styled fixtures, lay out horizontal tables with separate
  cell borders and zero initial spacing. Repair missing tables, rows and cells
  without mutating the DOM. Share content-sized columns, reflow cells
  at used widths and place each row below the tallest preceding cell.
  Move the first header and footer groups to their visual positions
  while retaining source link order. Preserve suppression, discovery,
  anchors, background layers and link hits. Bound work on nested tables
  with iterative traversal and reusable intrinsic sizes.
  For [table spans](docs/decisions/233-table-spans.md) read `colspan`
  and `rowspan` on `td` and `th`, clamped to 1–1,000 and 0–65,534, where
  zero rows means the rest of the row group. Charge each extra slot to
  one document budget of 65,536 before use and treat a cell that does
  not fit as 1 × 1. Share width between columns by [percentage, declared
  width and content](docs/decisions/256-table-widths.md), and height deficits
  equally among rows without a definite height. Keep links,
  targets and row-major reading order.
  Follow the [page details](docs/decisions/257-page-details.md) for breaks inside
  words, pictures and controls on the baseline, second passes over stretched items,
  legends, sections and named characters. Bound nested second passes.
  Accept `vertical-align` of top, middle, bottom or baseline on cells.
  On inline boxes also accept sub, super, text-top, text-bottom, lengths
  and percentages, [moving the box](docs/decisions/252-list-inline.md) from
  its line's center. Inline top and bottom stay centered.
  Align baseline cells by their first line across the row where they
  start. Undeclared HTML cells take the value of their row, which is middle
  by default. Other cells start at the CSS initial value of baseline.
  In [automatic layout](docs/decisions/261-automatic-spans.md), let a spanning cell's longest word widen any
  covered column. When its text can wrap, do not enlarge a declared
  length just to keep the whole line together. A length declared on
  the spanning cell still contributes to the preferred width. In
  automatic layout reserve tracks where cells begin or where columns
  have positive widths. When dropping other tracks, preserve the column
  backgrounds, anchors and border ownership of the remaining grid.
  Resolve equal spans from left to right. Resolve percentage shares
  against each span's requested width before testing for a shortage.
  Keep a zero percentage share distinct from an unconstrained column
  when distributing surplus width in automatic layout. For a wrapping
  span without a declared length, measure preferred content before
  resolving percentage columns against the final table width.
  Cascade non-inherited `table-layout` as auto or fixed. For
  [fixed tables](docs/decisions/260-fixed-tables.md) with a declared width,
  honor column declarations first, then first-row cells. Share remaining
  space between unspecified tracks and retain empty tracks under spans.
  Later text may overflow without widening columns. Use automatic layout
  when width is auto. Keep the same slot and border budgets.
  An empty column group supplies one column with its own width. When
  columns are present, only automatic layout uses the group length as
  a fallback for an auto-width column. Never copy group percentages to
  individual child columns.
  Inherit `border-spacing` of one or two nonnegative lengths. Show only
  the table background in the gaps and let spanning cells cross them.
  Inherit `border-collapse`. Resolve solid and absent borders by width,
  then cell, row, row group, column, column group and table, then the
  upper or left box. Charge rows × columns to the slot budget and keep
  separate borders when it does not fit.
  Apply non-spanning column and group width constraints and paint their
  backgrounds behind row groups. Ignore column children and non-column
  boxes inside column groups. Stack top captions outside the grid border,
  include their minimum width and wrap them at the used wrapper width.
  Fit inline and moved run-in tables as indivisible margin boxes using
  the first row baseline. Repair orphan roles inside inlines with an
  inline table. Preserve image reflow, suppression and source link order.
  In horizontal styled fixtures apply [item order](docs/decisions/264-item-order.md)
  to in-flow flex and grid items before wrapping or automatic placement.
  Default to zero, use ascending integer values with source order for
  ties, and give anonymous text items zero. Paint in that order while
  keeping text runs, link indices and duplicate target ownership in
  document order. The bundled reader projects text in run order for
  search and selection. Resolve overlapping text gestures in reverse
  paint order. Changing visual order must not change the DOM.
  Place implicit grid items in that visual order,
  one auto row per box or contiguous run of rendered text. Omit
  collapsed whitespace. Keep margins separate. Stretch the single
  auto column to at least its intrinsic minimum and share positive
  surplus height equally among rows. Stretch ordinary auto items,
  preserve definite and intrinsic image sizes and carry linked areas,
  decoration and targets with each row. Fit inline and run-in grids as
  atomic boxes at their destination. Reuse iterative measurements.
  In styled fixtures, lay out flex items along the chosen direction.
  Wrap rows into lines by hypothetical size and distribute the lines
  across a definite height. Keep columns on one line. Resolve flexible
  lengths under [box limits](docs/decisions/230-box-limits.md) and bound
  stretched sizes, line breaking and automatic container heights by them.
  Reversal moves boxes only. It does not reverse paint or reading
  order. Size column widths before formatting and settle heights
  from the measured content. Format items that ignore their contents last,
  with their flexed height definite. For rows, keep the following rules.
  Group contiguous text into anonymous items and omit whitespace-only
  groups. Measure preferred and minimum widths, shrink proportionally
  down to content floors and allow overflow. Stretch automatic heights
  to the line and keep fixed heights. Preserve independent child flow,
  image discovery, targets and hit areas. Place inline and run-in flex
  containers as atomic boxes with a first-item baseline.
  Apply [gaps and alignment](docs/decisions/232-flex-layout.md) after
  sizing the line. Resolve grow and shrink factors against the space left
  by gaps and edges, freezing items at their content minimum. Give positive free
  space to automatic margins before justify-content. Align items at
  the start, center, end or first shared baseline, or stretch automatic
  heights. Apply
  the row gap between implicit grid rows.
  For grids with [explicit tracks, placement or alignment](docs/decisions/243-grid-tracks.md),
  place items by line and span and the rest sparsely in visual order.
  Size columns from both intrinsic contributions, format each item once
  at its final width and then size rows. Distribute tracks and align items
  on both axes. Give items a definite height only in rows that cannot
  depend on contents. Charge explicit tracks, extra cells and skipped
  tracks to the slot budget and fall back to implicit placement beyond it.
  Preserve visual paint order even when an item must be formatted last.
  Lay out [generated boxes](docs/decisions/242-generated-content.md) as the
  first and last children of their owner. Paint, wrap and hit test their
  text. Keep it out of find, selection, copying and link names and expose
  it to accessibility as static text. Start a block with `clear: both`
  below every earlier float of its formatting context. Keep the layout of
  hidden boxes without their paint, text runs, links or hits. Composite an
  element with opacity below 1 as one group with at most 16 open groups,
  128 MiB of copies and 16 frames of mixed pixels. Refuse a frame past any
  limit before doing the work. Paint outer shadows beneath and outside
  their border box. Charge each visible layer to a fixed frame budget
  before painting it.
  Support [relative placement](docs/decisions/265-relative-blocks.md) on
  ordinary in-flow blocks. Preserve the original slot and move the
  completed paint, text, clips, hit regions and owned fragment targets
  together. Resolve horizontal percentages against the containing width
  and vertical percentages against definite height only. Prefer left and
  top on overconstrained axes in horizontal LTR flow. Place eligible
  relative layers above static siblings in stack order.
  For [relative flex and grid items](docs/decisions/267-relative-items.md),
  shift the completed item after ordering, wrapping and alignment.
  Use the flex container or final grid area for percentage offsets.
  Resolve absolute descendants from the shifted padding box without
  changing sibling slots, line baselines or logical reading order.
  Resolve [absolute insets](docs/decisions/266-absolute-insets.md) from
  the nearest supported relative or positioned padding box. Resolve
  fixed offsets from the viewport. The renderer receives viewport width
  only, so treat viewport bottom and vertical percentages as auto.
  Stretch automatic block dimensions between definite opposing insets,
  subject to min and max limits. Share spare space between automatic
  margins when both offsets resolve. Retain positioned children above a
  raised relative owner's paint. Preserve the original static coordinate
  on an axis with no resolved inset. Exclude them from sibling and intrinsic flow.
  Fit auto widths between intrinsic bounds. Paint positioned subtrees
  above ordinary flow in ascending stack level, breaking ties in source
  order. Include absolute overflow in scrollable height and exclude
  viewport-fixed overflow.
  Keep ordinary sticky blocks in horizontal LTR flow. Move the border
  box and its in-flow contents down only as far as the containing
  block's content bottom allows. With auto top, keep the flow position.
  Defer column element spans, caption-side, general
  table sizing, other collapsed border styles, general float placement,
  viewport-height insets, relative inline movement, nested sticky contexts,
  complex collapse, multi-line flex columns, named Grid lines and areas,
  dense packing, subgrid and vertical writing.
- **R07** Parse TrueType/OpenType and rasterize glyph outlines here. Start with
  Latin shaping and measured fractional advances. Pin fonts, preserve clusters
  and test fallback. Only complex shaping may use a library such as rustybuzz.
  For a [bounded offline shaping comparison](docs/decisions/229-pinned-shaper.md)
  use HarfBuzz OpenType positioning on synthetic unidirectional Hebrew
  text in a pinned bundled face. Check the selected CSS face and scale
  before accepting a glyph sequence. Keep outlines and pixel masks in Rust.
  No native font lookup, mixed-direction layout or runtime font loading.
  For [offline positioned glyphs](docs/decisions/227-positioned-glyphs.md),
  accept one horizontal RTL run from a trusted shaper for the same face.
  Require nonempty source and output, nonzero in-face IDs and non-increasing
  UTF-8 byte offsets at scalar starts. Preserve repeated mark clusters.
  Apply signed horizontal advances and both offsets in design units.
  Keep fractional placement, outline decoding, sample union and cancellation
  in Rust. Leave Latin shaping, page layout, worker input and dependencies
  unchanged.
  Delay the printable ASCII advance and kerning table for each face
  until that face is measured. Keep font file validation eager and
  share only the derived glyph data within that face.
  For repeated normal-flow measurements, allow a [layout callback](docs/decisions/165-line-speed.md)
  from `Painter::line_measure()` to initialize on demand and retain one
  exact prefix of at most 4,096 bytes for that operation. Match the same
  face and bytes, preserve pair kerning and scale once. Keep whole-run
  scalar checks. For [short lines and positioned text](docs/decisions/173-metrics-speed.md),
  apply the full positioning rules to composition and fallback in the
  extension. Restart from the beginning if a mark could change the join.
  Implement PNG, GIF and JPEG decoding here. WebP and AVIF may use libraries.
  For [offline GIF selection](docs/decisions/222-gif-frames.md) only,
  return one composited screen at a zero-based frame or an explicit
  elapsed centisecond. Validate all frames and the trailer. Bound the
  sequence to 256 frames and 16 million cumulative rectangle pixels
  before expansion. Apply offsets, interlace, local or global palettes,
  transparency, disposal and finite or infinite repeats without a clock.
  Keep the reader, image store and guest on first-frame decoding and
  first-frame work estimates. No playback or scheduling.
  In a separate [offline Apple Silicon decoder](docs/decisions/225-local-codecs.md)
  use the pinned local WebP and AVIF libraries only on bounded synthetic
  stills. Accept only exact dimensions, a checked RGBA8 payload and EOF.
  Use the regular Rust store and painter. Keep native libraries outside
  the app, broker, script worker and interpreted renderer.
  For [noninterlaced PNG](docs/decisions/216-packed-png.md), accept
  1-, 2- and 4-bit grayscale and indexed samples alongside the 8-bit
  formats. Reverse filters on packed bytes before expanding each row
  to exactly its declared width. Charge complete pixels independently
  of the exact filtered stream length. Reject invalid palettes and
  transparency keys before publishing any frame.
  For [progressive JPEG](docs/decisions/220-progressive-jpeg.md) in offline
  fixtures, accept complete 8-bit Huffman grayscale and YCbCr 4:4:4 or
  4:2:0 scans. Require all components together for DC and one per AC
  band, refining each coefficient through bit zero. Refuse restarts.
  Limit SOF2 to 16 scans, 131,072 padded blocks and 1,048,576 cumulative
  scan block visits. Fit coefficient storage and RGBA together in remaining
  document bytes. Charge padded output blocks plus every scan visit before
  expansion. Preserve baseline scan, restart and admission behavior.
  For decoded images, [fit and position](docs/decisions/262-image-fitting.md)
  the bitmap inside the used content box. Cascade `object-fit` as fill
  (initial), contain, cover, none or scale-down and `object-position` as
  centered by default. Support one or two keywords or length-percentage
  components and two edge-offset pairs. Resolve percentages against the
  space left on each axis, including negative space. Crop at the content
  edge. Preserve layout, clickable area, focus, missing-image fallback
  and resource admission. Never allocate a scaled intermediate bitmap.
  Keep the 112-byte display-item ceiling on 64-bit hosts. Store local
  bitmap offsets and sizes at single precision without narrowing the
  content box, clip or hit geometry.
  Respect image budgets, reserve declared space, derive missing dimensions from
  intrinsic ratio, reflow on discovery and expose alt text on failure.
  In the controlled interpreted v2 renderer only, [preflight image work](docs/decisions/068-image-admission.md)
  and cumulative pixels before expansion. On refusal use the missing-image
  path and continue layout. Preserve native decoding and all S03 ceilings.
- **R08–R09** Generate ordered rectangles, borders, images, glyphs and clips.
  Use a CPU painting path. Store the effective intersection of ancestor clips
  per display item. Hit test that same list in reverse, respecting both the
  viewport and the item clip.
  In horizontal LTR ordinary blocks, visible keeps existing flow.
  Otherwise intersect child paint and hits with the padding box, leaving
  the owner's border, background and link surface stationary. Keep
  clipped overflow out of document height. The offline Rust entry point
  `styled::with_scroll_offsets` accepts per-node CSS pixel offsets for
  hidden, auto and scroll. Clamp each axis to the laid-out content.
  Use zero for missing, negative or nonfinite requests and for clip.
  Finish descendant scrolling before transforming the owner. Keep a
  sticky child in ordinary flow inside a clipped or transformed ancestor.
  A transformed sticky box also retains its ordinary flow position
  before its transform. No scrollbars, script access, input routing
  or packet changes.
  Subtract the same effective scroll for clips, ink, focus paint and
  reverse hits. Exempt fixed ranges and hold a sticky header at its top
  inset until the containing block pushes it offscreen. Keep document raster
  windows as slices of one unscrolled painting.
  A v4 page may carry a bounded HTTPS or local query hyperlink in
  a hit region. These targets are inert until a deliberate activation.
  Reparse against the displayed document and apply normal public URL,
  port and DNS checks. Do not broaden subresource or redirect origins.
  On a live page, route a single click through the text overlay even
  when the isolated renderer did not supply selectable text. Require the
  same document, frame and pixel at press and release. Cancel on drag,
  double-click, replacement or detachment. Keep bundled selection separate.
  Reader zoom is 50–300% in 10 point steps. Store scroll in CSS pixels, reflow
  at logical width divided by zoom and transform pointer input once. macOS owns
  backing scale. Scroll without parsing. Compare recolor, text edit, resize and
  scale changes with full recomputation. Reject obsolete frames.
  Use that same CSS width for [offline reader media rules](docs/decisions/202-reader-width.md)
  at preparation, delivery and reflow. Recompute width-dependent styles
  on width changes even when the initial query missed. Reuse decoded
  fixture images and width-independent styles. Keep hidden content out
  of the scene and clear focus when the ordered link targets change.

## Networking

**Owner authorization · 2026-12-21, 20:50 ET.** Only a separately
sandboxed broker may receive outbound access. Limit use to DNS and deliberate
user-initiated public HTTPS GET documents with same-origin CSS and images.
Keep the shell, renderer and script worker offline. Exclude logins,
downloads and submissions outside the limited site search below. Script fetches follow [the same-site rule](docs/decisions/328-page-scripts.md). The first static load
still excludes script execution. [ADR 036](docs/decisions/036-broker-authority.md)
requires verified isolation, including removal of cross-document storage,
before public loading. This approval does not open the gate.

**Owner authorization · 2026-12-29.** Allow deliberate site searches and simple
forms on public HTTPS pages. Start with [one search field](docs/decisions/317-site-search.md)
and a GET. Keep input in the trusted shell, show the destination before typing
and require an explicit submission. Never send default or hidden values, logins,
passwords, payment fields or saved credentials. No page-triggered submission,
history, retry or reload of a submitted value. Keep address classification
separate. A v4 page may report an inert GET field suggestion on a visible
text or search control or its submit button. Only the public HTML broker
receipt conveys permission, separately from renderer geometry. Neither
a suggestion nor permission alone starts a navigation. On explicit submit,
check the same visible frame and destination again and discard the plan
on failure. Keep the result out of Reload, Retry and both history stacks
even if a redirect removes its query.

- **F01** Implement URL parsing, canonical origins, reference resolution, request
  identity, policy and cancellation here. Strip fragments on the wire.
- **F02** Initially admit only deliberate public HTTPS GET documents and same-origin
  styles and images after M4 review. No credentials, cookies, client certificates,
  frames, scripts, uploads or downloads. Reject local, private, link-local and
  loopback addresses. Deny every [reviewed IANA special-purpose prefix](docs/decisions/052-special-addresses.md)
  for both URL literals and DNS answers, including globally reachable entries.
  Check all answers and pin the connection to a checked address.
  Recheck every redirect and reject origin changes.
  In the [unshipped network child](docs/decisions/093-live-broker.md), resolve
  names through the macOS system service for M4. Require an explicit
  [address or negative response](docs/decisions/308-dns-completion.md)
  for each family. Silence or timeout aborts the entire lookup.
  After live static
  browsing works, add an [optional in-house resolver](docs/decisions/093-live-broker.md#resolver-roadmap)
  under M6. Keep system DNS available for VPN and encrypted DNS users.
  Refuse numeric hosts. Admit
  queries on documents and same-origin resources, and keep them out of
  history, logs and errors. Keep the active address for display and
  Reload. Skip a query-bearing URL entirely when leaving it, including
  in Back and Forward. Never request a redacted substitute. Only that
  broker child may contain socket code. The app, study and test builds
  must fail if they link it.
- **F03** Implement the scheduler, HTTP framing, decompression and TLS 1.3 handshake
  and records here. Use audited libraries for **all cryptographic primitives and
  certificate validation**. Verify chain, hostname, time and protocol state.
  Fail closed. For ordinary offline broker tests, use only the
  [reviewed Mozilla subset](docs/decisions/056-trust-filter.md)
  and reject a changed trust set before ClientHello.
  Reject a changed [offline exclusion list](docs/decisions/103-certificate-status.md)
  before ClientHello. The [December 28 comparison](docs/decisions/303-ccadb-december.md)
  retains all 3,138 earlier certificate denials and adds three revoked
  intermediates. Keep the five key exclusions unchanged.
  On each candidate path reject listed CCADB certificate
  fingerprints and excluded public keys in the leaf or any intermediate.
  A match can only deny trust. A miss does not establish fresh revocation
  status or certificate transparency.
  For the [signed HTTPS app](docs/decisions/315-macos-trust.md), require
  both webpki and macOS server trust on every hop, including the exact
  DNS name and the same chain to a reviewed public root. Check webpki
  first. Require a successful system evaluation, no explicit exception
  and positive Apple Certificate Transparency qualification. Disable
  issuer downloads and revocation network access before evaluation.
  macOS applies its local revocation policy and cached responses. A
  fresh positive CRL for every issuer is no longer required in this app.
  Never fall back to path validation alone. Only the verified broker
  worker may evaluate public connections. No publisher requests, new
  network entitlements, account access or changes to system trust.
  The following evidence profiles remain separate offline checks.
  In the [synthetic issuer check](docs/decisions/112-issuer-status.md)
  only, require one reviewed, signed full CRL for each of two distinct
  issuers. Reject substitutions, clock rollback, unknown or revoked status
  and any list outside its issue, age or expiry window. Bind that
  [fixture review](docs/decisions/143-status-bundle.md) to the exact
  leaf, intermediate and root, even on reissuance with the same key.
  Keep these inputs outside the handshake. No issuer or status requests.
  In [CT tests only](docs/decisions/113-ct-model.md), model Apple's embedded
  timestamp counts, log eligibility, operator diversity and a separate
  freshness cutoff. Neither metadata nor a hypothetical count establishes
  a signature or permits a request.
  Keep the [Linux CT reference](docs/decisions/121-ct-reference.md)
  separate from the browser. Check only pinned historical fixtures
  offline under explicit trust. No result supplies broker evidence.
  In the [offline SCT verifier](docs/decisions/239-sct-verifier.md), rebuild
  the precertificate from the leaf that webpki accepted, bind it to the
  issuer key of the same path and verify each embedded timestamp with ring.
  Accept only P-256 ECDSA or RSA PKCS#1 with SHA-256. Bound the leaf to
  65,535 bytes, the list to 16 entries and the log set to 512 logs. Refuse
  malformed structures. Give no credit to repeated, future, unknown or
  ineligible entries. It may only veto. Require a log set marked as
  verified and less than seven days from its fetch. Webpki keeps the trust
  decision. The offline list profile may share immutable issuer status and a pinned log
  snapshot across addresses. Check the requested DNS name, verified path,
  status of every non-anchor, log receipts and clock on every handshake.
  Missing coverage refuses the connection. A page cannot supply the snapshot.
  For compact revocation data, require the production security collection
  signer under the pinned Mozilla content root, independently of TLS.
  Use webpki for the signing chain and ring for P-384 content signatures.
  A signature alone never proves complete coverage or admits a page.
  Read a complete security-state/cert-revocations response. Require a
  supported signature with an independently supplied signer chain.
  Metadata alone cannot direct a network request or choose a trust root.
  Signatures cover the complete canonical security collection. Require
  one default full filter with an unbroken, chronological chain of updates.
  Refuse duplicate record IDs, missing parents, rollback, conflicting
  versions and any missing or changed attachment before querying status.
  Bind each filter query to the selected issuer’s SPKI hash and the raw
  leaf serial. Count only distinct, eligible log timestamps authenticated
  for that leaf and issuer after the full transparency policy passes.
  Bootstrap from an owner-private, verified snapshot sealed with the broker
  child. Include the original fetch times, list numbers and digests, never a
  page address. Refuse invalid or stale data before DNS on every hop.
  Package the reusable app with a separate signed identity. Leave offline
  builds without network access. Limit the local bootstrap to private use.
  The browser verifies signed CRLs with the same algorithm set as certificate
  paths. Require identical inner and outer signature identifiers, including
  parameters. Keep the retired trial restricted to P-256 with SHA-256.
  In the legacy list profile, bind a named Amazon ECDSA 256 list to the
  exact M01, M02, M03 or M04 issuer certificate and its own signed point.
  Require the same single point on the leaf. No root or indirect issuer
  can use a named list. No URL from the peer selects a download.
  The following single-use rules describe only the retired trial.
  The [trial evidence bundle](docs/decisions/240-trial-evidence.md) may add
  one more mark behind a feature and a compiler flag selected together
  only by the locked trial recipe.
  Compile in the page, the exact digests, the fetch second and the lowest
  accepted versions and list numbers. Parse the CT list with a closed set
  of fields and refuse the whole list on any defect. Require the [exact
  reviewed schema identifier](docs/decisions/304-ct-state-revisions.md)
  without fetching it, a positive second asset counter and a canonical
  positive decimal string for the list version at which each log entered
  its state. Reject a state newer than the enclosing list, even for
  ineligible logs. Refuse to open a bundle
  for any issuer pair except Root CA 3 and one pinned M01, M03 or M04
  under [ADR 258](docs/decisions/258-first-load-answers.md).
  For the [M01 trial scope](docs/decisions/302-m01-scope.md) only,
  admit a critical issuing distribution point only on the direct M01
  list with one exact reviewed full-name URI. Require all reasons and
  end-entity coverage. Check the pinned preflight leaf and the actual
  TLS leaf for a matching direct distribution point with no issuer or
  reason override. Reject ambiguous, unsupported or incomplete scope.
  Keep webpki path, role and revocation checks mandatory.
  [Recheck the private evidence lifetime](docs/decisions/280-trial-lifetime.md)
  at build and before the manual launch. Apply the runbook's 15-minute
  minimum again after confirmation. Before each lookup and
  again on each certificate, recheck every digest, version, signature,
  number, age and issuer against a new clock reading. Refuse a clock that
  moves back. Admit one exact page and its same-origin CSS and images and
  refuse every other address before DNS. No runtime refresh or storage.
  The reviewed bundle is absent, so even that build refuses.
  For the [isolated Mac test](docs/decisions/150-mac-crypto.md) only,
  use the installed Homebrew OpenSSL 3.6.2 libcrypto to verify historical
  embedded SCT signatures and signed synthetic CRL dates after mandatory
  webpki checks. Pin every fixture. No installs, new permissions, browser
  linkage, public requests, keychain use or change to production trust.
  Check the [signed application and composition roles](docs/decisions/158-link-audit.md)
  for unexpected direct certificate libraries and test verifier symbols.
  Require the same checks to identify each corresponding positive test
  executable. This is build evidence only.
  For manual pre-trial maintenance on the Mac, allow a separate
  [offline CRL check](docs/decisions/159-issuer-check.md) with the
  installed Homebrew OpenSSL 3.6.2 command. Accept one complete DER list
  under 4 MiB for the pinned Amazon Root CA 3, ECDSA 256 M01, M03 or M04 issuer.
  Verify CA and CRL signing usage, issuer, signature, unrestricted scope,
  number and signed times. Reject future issues, expiry at equality and
  unsupported structures. Return staging metadata
  only. No fetching, persistence, system trust, browser linkage or change
  to mandatory per-path webpki, revocation and CT checks.
  Keep the earlier offline, test-only Security.framework evaluation
  as an additional status and CT veto on synthetic or historical public
  certificates. Disable fetching before evaluation. No keychain changes,
  public connections or integration of that study.
  In the legacy list profile only, the broker can refresh security data independently of
  page requests. Do not send browsing history or fetch peer-selected URLs.
  Preserve the publisher limits, rollback checks and signed expiry below.
  Reserve each refresh durably before contacting a publisher. An interruption
  consumes the interval. Keep issuer identities bound to the installed set.
  A replacement must cover every issuer and pass the same checks as startup.
  At the next due renewal this profile expands the original Amazon
  Root CA 3 and M01 pair with the installed M02, M03 and M04 certificates.
  Accept all additions together, preserve existing rollback floors and
  record all new floors before use. Never refresh early to add coverage.
  Reject earlier issue times, lower numbers, and different signed bytes under
  a repeated number. Expired history can reject a replacement but cannot
  authenticate a site. Never send the address being viewed to a publisher.
  Keep the attempt time and latest verified data together outside profiles,
  in the broker service's private directory. Lock through publication and
  sync replacements before use. Reject missing or damaged state on restart
  instead of resetting the attempt time.
  For security files only, use a fixed publisher and path for each type.
  Intersect the Mac's system anchors with the reviewed root set. Require
  TLS 1.3, the publisher's name, the ordinary exclusions, an unambiguous
  HTTP 200 body no larger than 4 MiB and the independent file checks.
  Follow no redirect and decode no compression. This connection cannot
  serve a document or return a session to the page driver. Each file gets
  a separate verified worker with a 10-second transfer deadline and the
  existing worker limits. Permit one file identifier and a bounded reply
  on private pipes only. Require confirmed exit before accepting bytes.
  Before admitting a document, the signed broker checks its current data.
  If renewal is due, use the fixed publisher batch only. Keep the document
  address out of it. Send the resulting record to a confirmed page worker
  before sending the URL. Verify again against the signed bootstrap and
  within the original request deadline. No fallback to stale or test data.
  The private build may retain the original verified issuer history after
  expiry for rollback checks. Preserve every recorded timestamp. An expired
  installation must complete renewal before resolving any page.
  For the retired trial, the [manual pre-trial tool](docs/decisions/160-trial-maintenance.md)
  may refresh issuer-signed Amazon Trust Services CRLs for Root CA 3
  and [one pinned sister issuer](docs/decisions/258-first-load-answers.md#sister-issuers) of ECDSA 256 M01 to M04, and Apple's
  CT log list and verification materials. The retired tool still refuses M02. Before a trial read only certificates and
  headers of the candidate site, and only from the Mac. Fetch no page
  contents in the maintenance tool. The [trial runbook](docs/trial-day.md) is historical.
  At most one refresh in 24 hours, with [one owner-approved retry](docs/decisions/302-m01-scope.md)
  of the failed M01 attempt at 2026-12-28 04:04:18 UTC after review,
  verification and merge. Consume the exception before any download.
  The manual tool has no background mode. For both paths exclude OCSP,
  per-site status requests, browsing data and uploads. Check authenticity, reuse terms and rollback.
  Reject a list at its [signed expiry or 24 hours after our own fetch](docs/decisions/258-first-load-answers.md),
  whichever comes first. Accept a CT list only from our own verified fetch of the fixed
  Apple URL less than seven days ago. No publication statement is needed.
  Keep only current and previous verified snapshots and a
  rollback record in a private owner-only Mac directory outside profiles.
  [Separate signature and freshness evidence](docs/decisions/167-crl-time.md)
  in the maintenance receipt. Recheck dates immediately before publishing
  a snapshot. A verified date alone never establishes scope or coverage.
  Fail closed on gaps. Offline tests only. No browser grants or linkage.
  Under the [CT list check rule](docs/decisions/238-ct-freshness.md), one
  direct HTTPS attempt must verify the chain against the Mac's own root
  bundle and the exact host name, follow no redirect or proxy setting
  and receive a complete, framed body. Record the URL, SHA-256, both list
  versions and the second before the request began. Refuse a lower list
  version or assetVersion, different bytes under the same version, clock
  regression and any use at or after seven days. Check again on staging,
  restart and return. A stale list served by Apple or by whoever can speak
  for its host passes if its versions are not lower.
  Recheck every retained set against a unique local review of the list,
  schema and Apple's policy and against both issuer signatures. Use expired
  history only to reject rollback. The [first review](docs/decisions/258-first-load-answers.md)
  covers private use of the pinned set. A fresh matching batch is required.
  This replaces the publication intervals of ADRs [162](docs/decisions/162-ct-age.md)
  and [170](docs/decisions/170-ct-window.md). The [statement search](docs/decisions/237-ct-statement.md)
  explains why. Read Apple's CT policy from its [policy repository](https://github.com/apple/apple-root-program/blob/main/ct/ct-policy.md).
  Recheck the [complete evidence window](docs/decisions/170-ct-window.md)
  when returning offline snapshot bytes after issuer verification. Refuse
  clock regression or expiry during verification without falling back.
  For a public load, require a wall clock within 90 days after the recorded
  root review. Refuse before any lookup outside that window.
  Keep the [positive status requirement](docs/decisions/135-status-veto.md)
  on the separate signed-list and trial paths. Missing evidence on those
  paths must end the handshake without a session or GET. Preserve
  the separate controlled Mozilla and explicit fixture policies.
  Each document stays on one origin in its own network worker. Open a
  redirect to another origin as a fresh worker, at most six times. Sheets and
  images may name other public HTTPS hosts under the page's policy and the
  same checks on every hop. Upgrade `http` references and never send in the
  clear. Accept a message at its own HTTP boundary inside authenticated
  records. Convert declared UTF-16 and Windows-1252 text to UTF-8 in the
  worker. See [ordinary sites](docs/decisions/318-ordinary-sites.md).
  The public page broker may discard up to four HTTP 103 Early Hints
  blocks. They never cause a lookup or fetch.
  Charge all blocks and the final response against the same field, byte
  and time limits. Require a complete final response before delivery.
  Keep informational responses disabled for security files and fixtures.
  Prioritize documents, critical CSS then visible images. Bound
  concurrency, deadlines and bodies. Localize subresource failures.
  In controlled broker IPC, distinguish an exhausted HTTP budget from
  malformed HTTP framing. Retire the generation on either failure.
  In the isolated fixture driver, omit a failed sheet or image only after
  a matched HTTP, policy, certificate or transport failure. Never reuse
  refused content or retry automatically.
- **F04** No persistent HTTP cache initially. Enforce applicable Fetch, CSP and
  mixed-content restrictions before loads. Reject Fetch bad ports before DNS.
  Block unsupported required policies. Omit linked sheets whose integrity
  metadata cannot be verified.
  Preserve bounded cache-busting queries on path-relative and root-relative
  stylesheets and images from discovery through the final raster. Limit a public
  reference to 2,048 bytes and a fixture's to 256. Never resolve a query as a
  filename. Strip queries from omission messages.
  On wire 3, enforce [document CSP](docs/decisions/097-broker-service.md#static-response-policy)
  before scheduling each resource. Carry the document's two inline style
  restrictions in every v4 scan and raster. Reject unknown bits. Block
  unverified nonce and hash exceptions. Apply a policy in a meta tag in the
  renderer, where it can only remove loads and styles. No other pragma has an
  effect. Keep script input rules separate. Discard cookies, preload hints,
  reporting and [unknown fields](docs/decisions/318-ordinary-sites.md) in
  public responses without side effects. Do not use their values to route,
  store or initiate requests. Refuse attachments.
  In [controlled responses](docs/contracts/transport.md), validate any redirect
  media declaration before the next hop. Reject HTML and CSS with a UTF-16
  byte order mark before releasing text to the UTF-8-only path.

## Scripting

**Public script authority · 2026-12-26.** Public JavaScript may run
only in an isolated, disposable script worker with no file or network
access. Keep it disabled pending verified confinement, policy enforcement,
document binding, resource limits and review of the exact launch path.
This approval grants no public load, extra network destination, storage,
submission or distribution. The first load remains static. Any change
requires the reviewed script gates and explicit inclusion in the final
request for approval of the exact page and build.

**Public page scripts · 2026-12-31.** [ADR 328](docs/decisions/328-page-scripts.md)
enables them in the local HTTPS browser. The worker stays offline. The broker
fetches the script files that a page names and, at a script's request, data
and code from the same site only: HTTPS, GET, no credentials or cookies.
Anything broader needs the owner's yes. Scripts finish before the first
frame, and a page whose scripts fail shows as its server sent it. A
[press](docs/decisions/330-presses.md) repeats the run offline, without new files. The rules
below still govern the fixture workers and the static trial.

For [classic inline scripts](docs/decisions/272-inline-script-policy.md),
classify only the current, accepted public HTML response. Intersect
enforced policies, applying script-src-elem, script-src and default-src
in order. Reject unsupported restrictions and unverified exceptions.
A candidate result only clears the response header check. Never infer
script permission from style bits or supply script input to the static
renderer. Exclude external scripts, handlers, modules and dynamic
sources from the initial subset. Keep the static trial protocol unchanged.

For the [offline document check](docs/decisions/273-script-document.md),
require a candidate response and a known inline style mask. Accept up
to 64 KiB of strict UTF-8 HTML without NUL. Require explicit closing
tags and match original classic inline script text to the parsed tree
in order. Limit the snapshot to 16 elements, 16 KiB each and 32 KiB in
total. Reject unsupported contexts, policy metadata or encoding claims
for the whole document before exposing any source. Preserve both style
restrictions through later restyles. No worker launch in this check.

In the [offline script handoff](docs/decisions/274-script-handoff.md),
bind the original request to a nonzero tab and document generation.
Take only its accepted final public HTML directly from the broker.
Keep the body private until the current document, style restrictions
and independent readiness record agree. Carry the exact generation,
operation, view and policy on a separate one-shot pipe. Refuse stale
results, malformed headers, wrong versions, unsupported masks, short
or surplus input. Recheck the whole document on receipt. A readiness
message alone does not prove confinement. Keep this exchange out of
the static broker and picked-file protocols.

For [document delegation](docs/decisions/285-document-delegation.md)
include the one-shot document in capture and bubbling only for a target
connected at dispatch start. Snapshot actual parents before the first
listener. Keep that path through removal and reparenting, recomputing
it for nested events. Keep detached dispatch local. Preserve existing
event flags, listener cancellation and task limits.

In the [inline document bindings](docs/decisions/283-document-roots.md),
read documentElement, head and body from the live tree. Return the
same wrapper as a selector for the same node. Exclude detached nodes
and nested lookalikes, and return null when the target is absent.
Keep these properties read-only. Newly attached styles obey the
original restrictions and inserted script elements never add tasks.

For the [one-shot script worker](docs/decisions/275-inline-worker.md),
use only the reserved VM and the original source snapshot. Check
confinement before announcing readiness or reading input. Give the
page no network, profile, file, submission or input capability. Run
classic scripts in order, draining microtasks after each. Stop on
exceptions, unhandled rejections or resource refusal. Render once
with both inline style restrictions. During the original scripts,
report loading through a read-only document.readyState. After the
last script, [dispatch readiness](docs/decisions/282-document-ready.md)
in order. Report interactive with readystatechange, then send
DOMContentLoaded once, then report complete with readystatechange.
Drain microtasks after each dispatch. Use the same listener identity,
removal, once and cancellation rules as element events. Then run only [timer turns due at virtual time zero](docs/decisions/281-inline-startup-timers.md).
Drain microtasks between callbacks, count every firing under the same
1,000-turn limit and refuse a failed batch before painting. Discard
later deadlines on teardown. No linked assets or real-time wakeups.
Return only one exact RGBA frame. Require the matching generation,
EOF and successful child exit before release. Keep the worker outside
all browser builds pending signed launch and confinement verification.

In a [signed Mac study](docs/decisions/276-signed-inline-study.md),
verify the exact reserved worker with the existing script sandbox identity
and no additional entitlements. Supply only synthetic documents after
matching readiness. Require complete frames, silent refusals, bounded
termination and fresh state across children. The standalone study cannot
authorize browser integration or public execution.

In the [offline pipeline](docs/decisions/277-inline-pipeline.md),
derive the binding from one synthetic broker response. Require a
matching worker announcement before sending HTML and the same live
generation after reaping. Test cancellation at both boundaries, header
denial before launch and exact style-dependent frames. Use a five-second
owner deadline around the worker's independent two-second limit. No
live requests or external document input to the driver.

In both Mac script studies, check the [live worker identity](docs/decisions/286-inline-identity.md)
against the fixed role and the code hash sealed after grant verification.
Keep the child unreaped during the check. Require both live identity
and exact readiness before any synthetic opening. Refuse a missing
or late result. This observation after launch cannot establish system
enforcement before entry or authorize a production launcher.

The Rust [inline process owner](docs/decisions/287-inline-usage.md)
must obtain terminal status, CPU time and peak resident bytes from
the same wait for its child. Reject missing, late or excessive usage
before releasing a frame. A consumed wait or lost wait rights must
disarm the child number even on a rejected measurement.

In the Rust [opening cancellation study](docs/decisions/288-inline-stop.md),
check cancellation before each header or body write of at most 4 KiB,
before flushing and before accepting a reply obligation. Never resume
a failed transfer. On a partial stop, retire the document and require
forced termination, measured exit and no reply before testing recovery.

In the Rust [reply cancellation study](docs/decisions/289-frame-stop.md),
check cancellation before allocating pixels, before every read of at
most 64 KiB and after EOF. Discard partial pixels. Stop a signed
worker during a large frame with its reply pipe still open. Require
measured termination before testing a new document.

Keep a [single-use view destination](docs/decisions/290-inline-destination.md)
in the offline host for each opening. Retire it on replacement,
resize or closure. Require the original live destination during
transfer and consume it on release. Reusing the same tab, generation
or geometry cannot reinstate a retired destination.

For the Rust [study launcher](docs/decisions/291-inline-pipes.md),
pass only three dedicated standard pipes and an empty environment
to the worker and its separate verifier. Close every unlisted descriptor
at launch even if inheritable. Refuse unsupported launch controls,
standard stream collisions or missing exclusive wait rights.

Before readiness the one-shot worker must [inspect its standard streams](docs/decisions/292-inline-streams.md).
Require three blocking FIFO endpoints with read-only input and
write-only reply and diagnostics. Refuse missing evidence or a mismatch
without reading the opening or starting the VM. These checks cannot
establish the identity of the other endpoints.

Keep the [static trial separate from script studies](docs/decisions/293-static-script-guard.md).
Check the reserved worker target, dependencies and grants independently.
Require recognizable DOM binding code in the study executable and reject
it in any of the five signed static roles. These regression checks do
not grant authority to launch either path.

The [one-shot worker watchdog](docs/decisions/294-inline-owner.md)
must also stop on a changed or unavailable parent or loss of the
reply reader. Keep the independent wall limit and the normal request
EOF. Continuity checks cannot authenticate a sender.

In a separate [parent-constrained study](docs/decisions/295-inline-parent.md)
bind a signed copy of the worker to the exact Rust test owner and role.
Require the embedded parent rule and both image checks before accepting
a synthetic result. Keep the independent worker checks. Refuse missing
evidence without fallback. No production sender is authorized by this
experiment.

For [attribute presence](docs/decisions/296-attribute-presence.md),
expose removeAttribute and toggleAttribute on supported HTML elements.
Use the checked attribute store. Preserve an existing value on forced
presence. A no-op must leave the edit budget and dirty state unchanged.
Apply the original style policy after changes, including to hidden
elements revealed during initialization.

Reflect [id and hidden](docs/decisions/298-reflected-attributes.md)
through the same live HTML attributes used by selectors and painting.
An empty ID never resolves through getElementById. Preserve the
until-found keyword without adding a search or automatic reveal path.
Keep current style, edit and script admission limits.

For [tree membership](docs/decisions/299-tree-membership.md),
expose contains, isConnected and ownerDocument on supported elements
and their document. Resolve membership from current native parents
even during dispatch. Detaching a subtree keeps its document owner
and internal relationships without keeping it connected.

On each [live class list](docs/decisions/300-class-replacement.md),
read the distinct token count and indexed items in first-occurrence
order. Reflect the raw class string through value and string conversion.
Replace one token atomically with a validated token. Preserve the
earlier position on collisions and the original bytes on a miss.

**J01–J03.** Embed QuickJS through rquickjs in an isolated offline process.
Own DOM bindings, node lifetimes, event capture/target/bubble, preventDefault,
task and promise ordering, timers, dirty rendering, text inputs, URL-encoded
forms and fixture fetch. Start with classic inline scripts, ID lookup, text
content, attributes, create, append and remove. No modules, privileged globals,
native filesystem, process or network APIs. Give pages no way to compile a
string, no shared memory and no engine object outside a pinned list. Keep the
engine at or above the floor of every [known advisory](docs/decisions/253-script-engine.md).
Interrupt over-budget tasks, enforce
an independent watchdog and retire old callbacks and roots on navigation.

For J1 only, compile the reviewed MDN [form](docs/decisions/080-offline-page.md)
and [event delegation](docs/decisions/084-mdn-delegation.md) examples unchanged
alongside the authored cases. Permit first and last element child lookup
and a single inline RGB background color. Check submit cancellation,
delegated clicks, propagation stops independent of default prevention,
text and exact pixels, including replacement with a fresh copy. Accept
no runtime page input.

In the [compiled DOM subset](docs/decisions/208-dom-lists.md), support
querySelector and querySelectorAll on documents and elements. Accept one
ASCII tag, ID or class, or one HTML attribute test within a total of
514 UTF-8 bytes. Reject unsupported selectors in full with SyntaxError.
Match only descendants in tree order, including within detached elements.
Return the first wrapper or null and a static indexed list respectively.
Reuse wrappers across moves. For [matches and closest](docs/decisions/284-element-ancestors.md),
use the same simple selector grammar and size limit. Test the element
itself for matches. For closest, start there and climb the current
element parents to the nearest match, returning null on a miss.
Respect moves and detached roots. Neither lookup changes the DOM.
Reflect dataset reads, writes and deletion
through checked `data-*` attributes.
Keep createElement, appendChild, element-only append and remove within the
same document. Preflight the entire batch before moving any child.
Use the VM's built-in Proxy only inside the dataset binding.
Retire wrappers and callbacks on replacement. Accept no source or session
input for the new case.

In [compiled DOM actions](docs/decisions/204-dom-actions.md), match listeners
by element, type, callback and capture. Honor removal within a dispatch,
remove one-shot listeners before calling them and stop remaining listeners
on an immediate stop. Reject redispatch of an active event. Clear dispatch
and stop state even on throw. Reflect className, hasAttribute and live
classList membership and edits through the same checked attribute path.
Validate every token before mutation. Repaint changed classes after the
input and timer tasks, and discard pending edits with the old document.
A [test session](docs/decisions/098-script-session.md) sends one compiled input
or one timer turn and paints after each task. Only the current document and
operation may publish a frame.

In [compiled timer cases](docs/decisions/205-timer-turns.md), pass trailing
arguments to function callbacks for both setTimeout and setInterval. Use one
virtual queue and handle space. Either clear function cancels either kind,
including a running interval. Keep intervals charged until cleared. Reinsert
after the callback behind equal deadlines, then drain jobs before another
turn. Require safe integer delays and deadlines, clamp negative delays to
zero and count every firing toward the existing 1,000 turns per VM.
No real-time scheduling or runtime input.

For [synthetic editing](docs/decisions/209-key-events.md) in the compiled
worker, derive KeyboardEvent and InputEvent from UIEvent and Event.
Keep events untrusted. Preserve key, code, location, modifier, repeat,
composition, input type and nullable data through dispatch. The fixture
checks cancellation of keydown and beforeinput before writing value
through the existing bounded setter and dispatching input. Dispatch
alone never edits, submits or requests data. Check keyup and job order
across nested virtual timeouts and discard pending work on replacement.
No native input, session action or reader integration.

In a compiled [reading queue](docs/progress.md#reading-queue-controls)
compare every event and interval frame with an independent static
page. Include cancellation, retirement and a fresh copy. The worker
reports only status. Keep these inputs outside the reader and session wire.

For the [compiled catalog](docs/decisions/218-script-catalog.md), reuse the
fixed session actions and 320×100 frame. Evaluate screen styles at the
worker's fixed width. Each input clicks the next saved title. Replace the
detail, cancel any pending update and publish the selected reading time
on one virtual turn. Compare each frame with an independent native
reference. Reject retired actions and frames after replacement. Require
zero reads and submissions and no transfers beyond the session replies.
Keep source, titles and action targets compiled. No reader integration.

Only in a second disposable [VM reservation study](docs/decisions/228-offline-document.md),
accept one synthetic HTML document from the test supervisor on a private
pipe. Check version, current document, operation one, exact length,
strict UTF-8 and EOF before execution. Limit HTML to 16 KiB and admit
only the study's paragraph and classic inline script subset. Refuse
unsupported input, external or module scripts and I/O. Run in document
order with job checkpoints, then drain bounded virtual turns. Require
one complete, opaque 320×100 RGBA frame after success and clean exit
under one independent two-second deadline. Reject stale or excess
output and kill and reap stalled children before replacement. Keep
the ordinary builds, permissions and gates unchanged. No reader entry,
paths, URLs, navigation, external handles or arbitrary page input.

### Local file

On 2026-12-23 Ayan approved a read-only grant for one local HTML file
that he picks, so its scripts can run. Nothing else on disk. This is the
whole authority. [ADR 235](docs/decisions/235-local-file.md) reviews the
threats. Anything beyond it needs a new decision from him.

- **Choice.** Only File, Open File shows an open panel for one regular
  `.html` or `.htm` file. The host alone holds
  `com.apple.security.files.user-selected.read-only`. Services, workers,
  studies and the ordinary reader package never hold it.
- **Read.** Open the chosen path once without following links. Check the
  descriptor, read at most 256 KiB, require strict UTF-8 and close it.
  Create no bookmark. Never reopen, list a directory or resolve a
  sibling, relative or remote reference. Keep the text only in memory
  while its window is open. Never record the path, name or text in
  history, preferences, logs, saved tabs or diagnostics. Refuse the open
  panel's own folder records before they reach the preferences service,
  since a later removal can leave them on disk for seconds.
- **Run.** Send the text over a private pipe to a disposable worker in a
  sandbox of its own, with no file or network grant and no path. The
  worker must prove file and socket denial before it accepts any text.
  Build it only against the [reserved VM](docs/decisions/224-vm-queue.md).
  Without the signed service, the matching worker and that proof, the
  menu item is disabled or the open fails before delivery.
- **Subset.** Run classic inline scripts in document order over the DOM
  queries, edits and events already offered by the script crate. Deliver
  clicks, typed text and timers. Report ordinary script errors and carry
  on. Images, linked styles, external and module scripts, fetch,
  submission, navigation and storage stay absent. Links do nothing.
- **Control.** Label the page as an untrusted `file://` origin outside its
  own pixels. Use the [Field Notes](docs/decisions/234-field-notes-app.md)
  colors, type, header, notice and buttons in both appearances. Always
  show the file name, whether scripts run and that the page is offline. Stop kills and reaps the worker. Exceeding a limit ends the
  run with a visible reason. Recovery is manual, uses a fresh worker and
  the text already in memory, and never repeats by itself.

## Data

**P01–P04.** Separate normal local records from private in-memory state.
Opt-in lazy restoration, no remote suggestions or telemetry. Never persist
credentials, submissions, sensitive URLs, private activity or page bodies.
Strip queries and fragments from automatic visits. Omit sensitive titles and
redaction-dependent restores. Confirm exact bookmarks. Clear history, site
data, preferences and transfers independently. A history clear revokes
saved tabs and recently closed entries in every window sharing that profile.
Individual removal requires a current visit. Remove every matching saved
tab and retire each closed tab containing that key in its current, Back or
Forward entries. Keep open tabs, unrelated records, bookmarks, preferences
and other profiles intact.
Beside a recorded visit, keep [one reading position](docs/decisions/246-galley.md#reading-position),
in thousandths of the page height. Write it only while history recording is
on and remove it with its visit or with the history. Private windows neither
keep positions nor make page pictures. Invalidate pending writes,
discard private state on final close, recover transactions and never overwrite
a damaged or newer profile. Do not migrate the retired host's data silently.

## Security

**S01–S02.** Treat bytes, titles, filenames, records and IPC as untrusted.
Only trusted shell actions confer authority. Test denial of file, profile and
network access on the target OS. Process separation alone is insufficient.
Disabled capabilities stay disabled if isolation cannot be demonstrated.
For a [local file](#local-file), test that another file, a sibling, the
profile, loopback sockets and a second read are refused, and that hostile
scripts and malformed messages end in a killed or exited, reaped worker.

**S03.** Fail visibly at limits. Test below, at and above each boundary.

| Resource | Initial ceiling |
| --- | --- |
| Fetch | 5 redirects, 10 s to headers, 30 s total, 8 concurrent per document, 16 overall |
| Bodies | 8 MiB encoded, 16 MiB decoded per resource, 64 MiB decoded per document |
| Images | 16 million pixels each, 128 MiB live decoded buffers per document |
| HTML | 100,000 nodes, depth 256, 256 attributes per tag, 1 MiB per token, 16,777,216 tree steps and 4 MiB of copied attributes per document |
| Font | 8 MiB per face, 4,096 Unicode scalars per run, 0 < size ≤ 512 px |
| Supplied RTL positions | 4,096 glyphs per run, each offset and advance within ±4 em, pen and displaced origin within ±4,096 em |
| Outlines | 12 glyph levels, 16,384 glyph visits and 262,144 points per run |
| Fixture paint | 33,554,432 pixels per frame, 512 cached runs and 16 MiB of text and coverage per painter |
| Font raster | 4,194,304 pixels, 262,144 segments, 1,048,576 crossings (65,536 per glyph) and 67,108,864 sample writes per run |
| Fixture IPC v1 | 32-byte header, 16 KiB HTML plus 1–4,096 CSS px width, 64 KiB reply payload, absolute geometry up to 1,048,576 CSS px, 5 s worker runtime |
| Fixture IPC v2 | 32-byte header, 1 MiB request payload including 16 KiB HTML and up to 64 named resources, 256-byte names and link targets, 1–2,048 px per axis, 16 MiB RGBA plus dimensions and 64 KiB for up to 1,024 hit regions, 5 s worker runtime |
| Page IPC v4 | 32-byte header, 14 MiB request payload including 2 MiB HTML and 2 MiB CSS, the first 128 parts of a page with 2,048-byte names, 1–2,048 px per axis, offset and content height up to 1,048,576 px, 512-byte title, 16 MiB RGBA plus 512 KiB for up to 4,096 hit regions, with surplus regions left out, 6 billion fuel units |
| Offline DNS | 4,096 bytes and 64 answers per message, 8 CNAME links per chain, 16 compression jumps and 255 expanded wire bytes per name, 63 bytes per label |
| macOS fixture worker (v1–v4) | 3 CPU seconds per process, 256 MiB sampled resident memory, 5 s wall deadline |
| macOS broker child | 3 CPU seconds and 256 MiB resident memory per document, no file growth |
| Controlled broker IPC v2 | 32-byte header, 8 KiB each for initial and final URLs, 256-byte references, one active exchange and 64 subresource attempts per child, 16 KiB HTML, 64 KiB CSS per reply, 1 MiB total delivered bodies, 5 s per exchange |
| Public broker IPC v3 | As v2, with up to 5 later parts named in a request and at most 6 transfers at once, 35 s per navigation, any named HTTPS origin and queries, 2,048-byte references and 128 attempts. 2 MiB HTML, 2 MiB CSS per reply and 12 MiB total delivered bodies. Omit one part above its ceiling |
| Inline script opening study | readiness, opening and frame headers of 40 bytes each, 1–65,536 HTML bytes, 1–2,048 device px per axis and integral scale 1–3, 16 MiB RGBA, 2 s wall, 60 CPU s and 256 MiB peak resident memory per run, one document per pipe |
| Local file | one file of 1–262,144 UTF-8 bytes, 1–2,048 device px per axis and 16 MiB RGBA per frame, offset and content height up to 1,048,576 px, 64 bytes of typed text per event, 2 s wall per operation, 60 CPU s and 256 MiB peak resident memory per run, one run at a time, plus the script row |
| Script | 64 MiB heap, 512 KiB stack, 100 ms per task including microtasks, 1,000 pending timers or jobs |
| Public page scripts | as the script row, but one task may use the whole 1.5 s script budget of a run (Ayan, 2026-12-31), 2 s wall, 60 CPU s and 256 MiB peak per run, 5 runs, 48 script files and answers of 4 MiB each, 6 MiB together, 24 sheets, 32 presses repeated per page |

In a disposable [VM queue study](docs/decisions/224-vm-queue.md)
enforce one 1,000-slot bound before native job insertion and host
timer registration. Refuse the first excess before allocation, keep
refusal terminal and verify the native list independently. Interrupt
the running script at its next poll after a refusal. Treat a job lost
to a failed allocation as a terminal heap refusal. Compare the
same reviewed scripts and signed worker controls. The ordinary build
keeps its pinned dependencies and accepts no additional input.

Check the script deadline on return from the callback and each job.
After a terminal error, native heap diagnostics may classify it only.
No script, job or frame may run from that failure. The two-second
process watchdog includes classification and teardown.

Reserve 16 KiB of the script stack ceiling for native callbacks below
QuickJS's entry check. Require the measured callback depth to fit within
512 KiB. See the [stack check](docs/verification/script.md#script-limits-in-bytes-and-time).

The [v4 cost study](benchmarks/page-cost.md) qualifies the 64 KiB renderer
input only for controlled documents. Broker wire 3 uses the same limit. Fuel,
memory, CPU and wall checks still apply independently to every frame.
Keep per-painter glyph geometry separate from run text and masks. Cache
at most 4,096 shapes and 131,072 spans and charge all run budgets on hits.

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
existing process, message and deadline limits. In a separate
[paired study](docs/decisions/077-page-pressure.md), require two signed
clients with distinct services and admitted document workers at a bounded
barrier. Check both complete pages and a cancelled read beside a completing
peer. Apply the same ceilings independently, including to the stopped path,
then report sums. Post-run accounting establishes no live aggregate limit.

Measure aggregate CPU, IPC, allocation and peak memory on target hardware before
public use. **S04.** Track dependency provenance, licenses, updates and OS support.
For this personal browser, Ayan chose a thorough [self-audit](docs/decisions/149-personal-audit.md)
for M4 because he expects to be its only user. This replaces the independent
review requirement for personal use. No outside engagement, source sharing
or paid audit. Review the exact candidate, dependency sources, integrations,
signed code and target controls against [the checklist](docs/gates.md#personal-self-audit).
Resolve and retest findings before relying on the affected path. F03 still
requires audited libraries. Require signing, notarization, rollback and
security reporting before distribution.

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
| 1.94 | 2027-01-01 | [Described files](docs/progress.md#described-files) style and run a page only if they match its `integrity` digests (M4, R02, R05, F03, J01, S01–S02). |
| 1.93 | 2027-01-01 | [Presses on pages](docs/progress.md#presses-on-pages) open menus, tabs and sections that scripts control (M4, M5, B06–B09, J01–J03, S01–S04). |
| 1.92 | 2027-01-01 | [Parts side by side](docs/progress.md#parts-side-by-side) load six files of a page at once (M4, N01–N05, F01–F03, S01–S04). |
| 1.91 | 2026-12-31 | [Scripts on public pages](docs/progress.md#scripts-on-public-pages) run in their own sealed worker before a page is drawn (M4, M5, F01–F04, J01–J03, S01–S04, V01–V04). |
| 1.90 | 2026-12-31 | [News fronts](docs/progress.md#news-fronts) show headlines over photos, and the Guardian opens (M4, R02–R09, F03, S03). |
| 1.89 | 2026-12-31 | [Imported sheets](docs/progress.md#imported-sheets) give pages the rules behind `@import` (M4, R02, R05, B06, S03). |
| 1.88 | 2026-12-31 | [Whole sheets and floats](docs/progress.md#whole-sheets-and-floats) complete the front pages of GitHub, ESPN and Amazon (M4, R02, R05–R06, S03). |
| 1.87 | 2026-12-31 | [Renderer cost](docs/progress.md#renderer-cost) lets large news pages open within the same ceilings (M4, R02–R09, F03, S03). |
| 1.86 | 2026-12-31 | [Kept connections](docs/progress.md#kept-connections) carry the parts of a page to one site (M4, N01–N05, F01, S01–S04). |
| 1.85 | 2026-12-31 | [Picture-heavy pages](docs/progress.md#picture-heavy-pages) open in the app, and a load no longer waits for the page it replaces (M4, B06–B09, F02, R08–R09). |
| 1.84 | 2026-12-31 | [Floats in relative boxes](docs/progress.md#floats-in-relative-boxes) move and paint with their ancestor (M4, R05–R07). |
| 1.83 | 2026-12-31 | [Demo page](docs/progress.md#demo-page) shows the signed app on live sites, with captures in the README (M4). |
| 1.82 | 2026-12-31 | [Shrinking pictures](docs/progress.md#shrinking-pictures) with a percentage width no longer widen a flex box, and large test replies cost no browser time (M4, R05–R07, N03). |
| 1.81 | 2026-12-31 | [Search results](docs/progress.md#search-results) open their own destination, and a page without a title goes by its site (M4, B06–B09, F01–F02, P01). |
| 1.80 | 2026-12-31 | [Mac check repairs](docs/progress.md#mac-check-repairs) keep interpreter steps off the native stack in development builds (M4, R08–R09, S03). |
| 1.79 | 2026-12-31 | [Page sections](docs/progress.md#page-sections) open and close on a press without a request (M4, R02, B06–B09, S03). |
| 1.78 | 2026-12-31 | [Back and search](docs/progress.md#back-and-search) keep pages with a query in history, search from the address field and offer more site searches (M4, D01, B06–B09, F01–F02, P01). |
| 1.77 | 2026-12-30 | [Recent pages](docs/progress.md#recent-pages) let Back and Forward draw from memory without a request (M4, B06–B09, F02). |
| 1.76 | 2026-12-30 | [Page appearance](docs/progress.md#page-appearance) covers modern CSS, vector drawings, layered backgrounds and WebP in the sealed renderer (M4, B06–B09, R02–R09, S03). |
| 1.75 | 2026-12-30 | [Ordinary sites](docs/progress.md#ordinary-sites) load across hosts, encodings and unknown metadata under larger page limits (M4, F01–F04, R01, S03). |
| 1.74 | 2026-12-29 | [Site search sheet](docs/progress.md#site-search-sheet) presents the destination in trusted chrome before input (M4, D01, B06–B09, P01, F02). |
| 1.73.3 | 2026-12-29 | [Font setup cost](docs/progress.md#font-setup-cost) defers unused face tables under the same renderer ceiling (R07–R09, S03). |
| 1.73.2 | 2026-12-29 | [Search intent](docs/progress.md#search-intent) checks visible gestures and prevents replay in the session (M4, F02, P01, B06–B09). |
| 1.73.1 | 2026-12-29 | [Search fields](docs/progress.md#search-fields) bind one proposal to clipped page hits and keep policy with the trusted session (M4, R09, B06–B09, F02). |
| 1.73 | 2026-12-29 | [Search policy](docs/progress.md#search-policy) checks document restrictions and single-field GET encoding offline (M4, F01–F02, P01, B06–B09). |
| 1.72.2 | 2026-12-29 | [Offline refusal reasons](docs/progress.md#offline-refusal-reasons) admit two observed diagnostic combinations for the same three Mac refusals (M4, F03, S04, V01). |
| 1.72.1 | 2026-12-29 | [Font checksums](docs/progress.md#font-checksums) preserve the historical benchmark inputs and check all four new files (R07, V01–V03). |
| 1.72 | 2026-12-29 | [Page hyperlinks](docs/progress.md#page-hyperlinks) support explicit HTTPS and local query links (M4, B01, F01–F02, R09). |
| 1.71 | 2026-12-29 | [Link styles and sans-serif text](docs/progress.md#link-styles-and-sans-serif-text) add private link matching and pinned sans-serif faces (R05, R07–R09). |
| 1.70 | 2026-12-29 | [Versioned resources](docs/progress.md#versioned-resources) preserve local CSS and image queries (M4, F01–F04). |
| 1.69.2 | 2026-12-29 | [Live link clicks](docs/progress.md#live-link-clicks) route native pointer events to the displayed frame (M4, B01, R09). |
| 1.69.1 | 2026-12-29 | [Cache diagnostics](docs/progress.md#cache-diagnostics) let public pages carry inert CDN fields without creating requests or storage (M4, F02–F04). |
| 1.69 | 2026-12-28 | [System trust](docs/progress.md#system-trust) checks public paths in the Mac broker without per-issuer downloads (M4, F03, S01–S04). |
| 1.68.1 | 2026-12-28 | [Fourth Amazon issuer](docs/progress.md#fourth-amazon-issuer) completes the M01–M04 renewal set (M4, F03, S03–S04). |
| 1.68 | 2026-12-28 | [Early Hints](docs/progress.md#early-hints) skip inert Link hints without speculative loads or deadline changes (M4, F02–F04). |
| 1.67.1 | 2026-12-28 | [Issuer renewal](docs/progress.md#issuer-renewal) grows coverage at the next regular update (M4, F03, S03–S04). |
| 1.67 | 2026-12-28 | [Issuer scope](docs/progress.md#issuer-scope) binds the browser’s three named lists to their own issuer and leaf (M4, F03, S03–S04). |
| 1.66.3 | 2026-12-28 | [Signed responses](docs/progress.md#signed-responses) bind the complete response to its specific collection and signer (M4, F03, S03–S04). |
| 1.66.2 | 2026-12-28 | [Verified timestamps](docs/progress.md#verified-timestamps) bind filter input to the verified certificate path (M4, F03, S03–S04). |
| 1.66.1 | 2026-12-28 | [Complete filter sets](docs/progress.md#complete-filter-sets) check signed metadata, attachment identities and update order (M4, F03, S03–S04). |
| 1.66 | 2026-12-28 | [Compact revocation data](docs/progress.md#compact-revocation-data) checks publisher signatures independently of the page trust store (M4, F03, S03–S04). |
| 1.65.1 | 2026-12-28 | [Rebuilding after expiry](docs/progress.md#rebuilding-after-expiry) preserves signed history without extending its lifetime (M4, F03, S03–S04). |
| 1.65 | 2026-12-28 | [Automatic security data](docs/progress.md#automatic-security-data) checks and renews issuer status before the signed broker admits a new document (M4, F02–F03, S01–S04). |
| 1.64.1 | 2026-12-28 | [Maintenance workers](docs/progress.md#maintenance-workers) isolate fixed-file retrieval from page requests (M4, F02–F03, S01–S04). |
| 1.64 | 2026-12-28 | [Publisher connections](docs/progress.md#publisher-connections) restrict security updates to fixed HTTPS requests, shared system roots and bounded files (M4, F02–F03, S03–S04). |
| 1.63.1 | 2026-12-28 | [Refresh persistence](docs/progress.md#refresh-persistence) keeps the refresh attempt and verified issuer data together across restarts (M4, F03, S03–S04). |
| 1.63 | 2026-12-28 | [Issuer refresh](docs/progress.md#issuer-refresh) preserves the spacing and rollback history for a complete update (M4, F03, S03–S04). |
| 1.62.1 | 2026-12-28 | [Wide-page paint observations](docs/progress.md#wide-page-paint-observations) remeasure both cancellation checkpoints for the changed guest (M4, R08–R09, S03, V01). |
| 1.62 | 2026-12-28 | [Wide pages](docs/progress.md#wide-pages) add bounded horizontal painting and link coordinates (M4, R03–R05, B01, S02–S03). |
| 1.61.2 | 2026-12-28 | [Issuer signature coverage](docs/progress.md#issuer-signature-coverage) uses the existing path algorithms for browser revocation lists (M4, F03, S03). |
| 1.61.1 | 2026-12-28 | [Broker startup data](docs/progress.md#broker-startup-data) binds the existing verified snapshot to the network child independently of navigation (M4, F03, A03, S01–S04). |
| 1.61 | 2026-12-28 | [Reusable HTTPS](docs/progress.md#reusable-https) separates site identity from issuer status after the first live page (M4, A03, F03, S01–S04). |
| 1.60.1 | 2026-12-28 | [Tab switch scroll stability](docs/progress.md#tab-switch-scroll-stability) preserves the reading position across an outgoing notice layout (M2, B01–B03, B5, B13, D01, V01). |
| 1.60 | 2026-12-28 | [Trial DNS and single submission](docs/progress.md#trial-dns-and-single-submission) requires explicit negative DNS answers and limits the reviewed trial to one document across all windows (M4, F02–F03, A03, S01–S04, V01–V04). |
| 1.59 | 2026-12-28 | [Trust fixture layout](docs/progress.md#trust-fixture-layout) keeps the pinned historical root at its repository path in both temporary TLS workspaces (M4, F03, S04, V01–V04). |
| 1.58 | 2026-12-28 | [Signed restart checks](docs/progress.md#signed-restart-checks) exercise manual recovery and unclean exit on the same offline app and service identities (M2, M4, B5, B13, A01–A03, S02–S03, V01). |
| 1.57 | 2026-12-28 | [Confirmed broker release](docs/progress.md#confirmed-broker-release) requires a successful cleanup result for the same document before requesting its first or later pixels (M4, A03, S02–S03, N01–N02, V01). |
| 1.56 | 2026-12-28 | [CT schema identity and state revisions](docs/progress.md#ct-schema-identity-and-state-revisions) bind the list to the reviewed schema and reject impossible transition versions (M4, F03, S04, V01–V04). |
| 1.55.1 | 2026-12-28 | [Offline trial review](docs/progress.md#offline-trial-review) confirms the new exclusions on both platforms and records the CT reader refusal before preparation (M4, F03, S04, V01–V04). |
| 1.55 | 2026-12-28 | [Certificate exclusion refresh](docs/progress.md#certificate-exclusion-refresh) adds three revoked intermediates and verifies every previous denial remains (M4, F03, S04, V01–V04). |
| 1.54 | 2026-12-27 | [M01 list scope](docs/progress.md#m01-list-scope) checks the signed distribution point against the approved leaf and restricts one retry to the refused batch (M4, F03, S01–S04, V01–V04). |
| 1.53 | 2026-12-27 | [Trial signing consent](docs/progress.md#trial-signing-consent) separates conditional permission to prepare and sign the one-page build from final permission to open it (M4, A03, F03, S01–S04, V01–V04). |
| 1.52.1 | 2026-12-27 | [Class replacement results](docs/progress.md#class-replacement-results) verify replacement order, argument conversion and policy-dependent colors (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.52 | 2026-12-27 | [Live class replacement](docs/progress.md#live-class-replacement) adds ordered replacement, item access and raw reflection to classList (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.51.1 | 2026-12-27 | [Tree membership results](docs/progress.md#tree-membership-results) verify live parentage and stable event paths after removal (M5, J01–J03, R03, S03, V01–V04). |
| 1.51 | 2026-12-27 | [Tree membership](docs/progress.md#tree-membership) distinguishes current ancestry, connection and ownership during DOM changes (M5, J01–J03, R03, S03, V01–V04). |
| 1.50.1 | 2026-12-27 | [Reflected attribute results](docs/progress.md#reflected-attribute-results) verify duplicate ID order, visibility changes and pixels under the original style restrictions (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.50 | 2026-12-27 | [Reflected ID and visibility](docs/progress.md#reflected-id-and-visibility) connects element properties to lookup, visibility and restyling (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.49.1 | 2026-12-27 | [Recovery notice captures](docs/progress.md#recovery-notice-captures) record both compact failure states and 96 signed recovery sequences (M2, D01, B5, B13, N01–N02, S02, V01). |
| 1.49 | 2026-12-27 | [Selected tab notice](docs/progress.md#selected-tab-notice) restores the failure row after a background worker exits (M2, D01, B5, B13, N01–N02, S02, V01). |
| 1.48.1 | 2026-12-27 | [Attribute presence results](docs/progress.md#attribute-presence-results) compare live edits, policy-dependent pixels and slot recovery in the reserved VM (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.48 | 2026-12-27 | [Attribute presence](docs/progress.md#attribute-presence) adds removal and optional forced toggles under existing edit and style restrictions (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.47 | 2026-12-27 | [Inline worker parent rule](docs/progress.md#inline-worker-parent-rule) pairs a private signed worker copy with the exact test owner for synthetic inputs (M5, J01–J03, S01–S04, V01–V04). |
| 1.46 | 2026-12-27 | [Inline worker owner loss](docs/progress.md#inline-worker-owner-loss) stops the standalone worker on parent change or a lost reply reader (M5, J01–J03, S01–S03, V01–V04). |
| 1.45 | 2026-12-27 | [Static trial script exclusion](docs/progress.md#static-trial-script-exclusion) checks the study target, grant and compiled bindings against the five static roles (M4, M5, J01–J03, S01–S04, V01–V04). |
| 1.44 | 2026-12-27 | [Inline stream checks](docs/progress.md#inline-stream-checks) reject invalid standard stream types, access modes and nonblocking endpoints before worker readiness (M5, J01–J03, S01–S03, V01–V04). |
| 1.43 | 2026-12-27 | [Inline pipe inheritance](docs/progress.md#inline-pipe-inheritance) limits each study child to its three dedicated streams at launch (M5, J01–J03, S01–S03, V01–V04). |
| 1.42 | 2026-12-27 | [Inline frame destination](docs/progress.md#inline-frame-destination) rejects stale view transfers and cross-view release even when all numeric fields match (M5, J01–J03, S02–S03, V01–V04). |
| 1.41 | 2026-12-27 | [Stopping an inline reply](docs/progress.md#stopping-an-inline-reply) checks cancellation throughout frame receipt and tests forced termination during delivery (M5, J01–J03, S02–S03, V01–V04). |
| 1.40 | 2026-12-27 | [Stopping an inline opening](docs/progress.md#stopping-an-inline-opening) bounds delivery between cancellation checks and tests a measured stop inside a signed transfer (M5, J01–J03, S02–S03, V01–V04). |
| 1.39 | 2026-12-27 | [Inline worker accounting](docs/progress.md#inline-worker-accounting) requires measured terminal usage before a synthetic frame can leave the Rust owner (M5, J01–J03, S02–S03, V01–V04). |
| 1.38 | 2026-12-27 | [Inline worker identity](docs/progress.md#inline-worker-identity) checks the live signed child before synthetic delivery in both Mac drivers (M5, J01–J03, S01–S04, V01–V04). |
| 1.37.1 | 2026-12-27 | [Document dispatch results](docs/progress.md#document-dispatch-results) verify capture and bubble order, detached roots and nested events (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.37 | 2026-12-27 | [Document delegation](docs/progress.md#document-delegation) routes connected element events through the document on the original ancestor path (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.36.1 | 2026-12-27 | [Ancestor lookup results](docs/progress.md#ancestor-lookup-results) verify live membership and fixed event paths in both worker builds (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.36 | 2026-12-27 | [Element matching and closest](docs/progress.md#element-matching-and-closest) find live ancestors for delegated DOM actions (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.35.1 | 2026-12-27 | [Document root results](docs/progress.md#document-root-results) verify live wrappers, style restrictions and inert inserted scripts (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.35 | 2026-12-27 | [Live document roots](docs/progress.md#live-document-roots) expose the current HTML, head and body wrappers during offline initialization (M5, J01–J03, R03, R05, S03, V01–V04). |
| 1.34.2 | 2026-12-27 | [Readiness event results](docs/progress.md#readiness-event-results) verify document step order and refusal behavior in the reserved VM (M5, J01–J03, R03, S03, V01–V04). |
| 1.34.1 | 2026-12-27 | [Readiness context ownership](docs/progress.md#readiness-context-ownership) retains one VM context through DOM and listener setup (M5, J01–J03, R03, S03, V01). |
| 1.34 | 2026-12-27 | [Inline document readiness](docs/progress.md#inline-document-readiness) dispatches document readiness events before startup timers (M5, J01–J03, R03, R08–R09, S01–S04, V01–V04). |
| 1.33.1 | 2026-12-27 | [Startup timer results](docs/progress.md#startup-timer-results) compare the earlier and updated reserved worker at the firing limit (M5, J01–J03, S03, V01–V04). |
| 1.33 | 2026-12-27 | [Inline startup timers](docs/progress.md#inline-startup-timers) run tasks due at virtual time zero before the one-shot frame (M5, J01–J03, R03, R08–R09, S01–S04, V01–V04). |
| 1.32 | 2026-12-27 | [Trial evidence lifetime](docs/progress.md#trial-evidence-lifetime) checks the remaining signed lifetime at build and manual confirmation (M4, F03, S03–S04, V01–V04). |
| 1.31 | 2026-12-27 | [Signed network build inventory](docs/progress.md#signed-network-build-inventory) checks the five signed files and embedded renderer on the offline sockets variant (M4, A03, S01–S04, V01–V04). |
| 1.30 | 2026-12-27 | [Trial signing identity](docs/progress.md#trial-signing-identity) distinguishes the full signed CodeDirectory digest from the short pin (M4, A03, S01–S04, V01–V04). |
| 1.29.1 | 2026-12-27 | [Inline pipeline results](docs/progress.md#inline-pipeline-results) record synthetic HTTP frames and executable refusal on Linux (M5, F02, J01–J03, S01–S04, V01–V04). |
| 1.29 | 2026-12-27 | [Inline script pipeline](docs/progress.md#inline-script-pipeline) tests generation-bound delivery from supplied HTTP responses through the reserved worker (M5, F02, J01–J03, S01–S04, V01–V04). |
| 1.28 | 2026-12-27 | [Signed inline worker study](docs/progress.md#signed-inline-worker-study) exercises a disposable Mac worker on synthetic pages only (M5, J01–J03, S01–S04, R08–R09, V01–V04). |
| 1.27.1 | 2026-12-27 | [Reserved worker checks](docs/progress.md#reserved-worker-checks) record first-frame comparisons and the Linux refusal before readiness (M5, J01–J03, S01–S04, V01–V04). |
| 1.27 | 2026-12-27 | [One-shot script worker](docs/progress.md#one-shot-script-worker) tests bounded inline execution and frame replies offline (M5, J01–J03, R03, R08–R09, S01–S04, V01–V04). |
| 1.26.1 | 2026-12-27 | [Recovery check diagnostics](docs/progress.md#recovery-check-diagnostics) distinguish signed recovery failures by source line without printing page data (B5, B13, N01–N02, S02, V01). |
| 1.26 | 2026-12-27 | [Inline script handoff](docs/progress.md#inline-script-handoff) binds the final response, generation and view in an offline one-shot exchange (M5, J01–J03, F02, S01–S04, V01–V04). |
| 1.25.1 | 2026-12-27 | [Document check paint observations](docs/progress.md#document-check-paint-observations) remeasure the static module after the HTML changes (M4, M5, R01–R03, R08–R09, S03, V01). |
| 1.25 | 2026-12-27 | [Inline script document checks](docs/progress.md#inline-script-document-checks) bind a bounded source snapshot to the parsed tree on offline inputs (M5, J01–J03, R01–R03, S01–S04, V01–V04). |
| 1.24.1 | 2026-12-27 | [Legacy header check](docs/progress.md#legacy-header-check) verifies the static renderer guard and legacy CSP refusal together (M4, M5, F02, J01, S01, V01). |
| 1.24 | 2026-12-26 | [Inline script policy](docs/progress.md#inline-script-policy) records public script approval and tests response restrictions offline (M4, M5, F01–F04, J01–J03, S01–S04, V01–V04). |
| 1.23.1 | 2026-12-26 | [Responsive limit paint checks](docs/progress.md#responsive-limit-paint-checks) verify both cancellation points after sharing the limit parser (M4, M6, R08–R09, S03, V01). |
| 1.23 | 2026-12-26 | [Responsive box limits](docs/progress.md#responsive-box-limits) apply size comparisons to minimums and maximums (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 1.22.1 | 2026-12-26 | [Responsive size paint checks](docs/progress.md#responsive-size-paint-checks) place both test pauses inside their measured fills (M4, M6, R08–R09, S03, V01). |
| 1.22 | 2026-12-26 | [Responsive size comparisons](docs/progress.md#responsive-size-comparisons) evaluate min, max and clamp for declared dimensions on reflow (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 1.21.1 | 2026-12-26 | [Calculated dimension paint checks](docs/progress.md#calculated-dimension-paint-checks) verify both partial paint observations after changing axis storage (M4, M6, R08–R09, S03, V01). |
| 1.21 | 2026-12-26 | [Calculated dimensions](docs/progress.md#calculated-dimensions) resize panels and images with additive width and height rules (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 1.20.1 | 2026-12-26 | [Logical sizing paint checks](docs/progress.md#logical-sizing-paint-checks) locate both partial fills after adding logical size and inset rules (M4, M6, R08–R09, S03, V01). |
| 1.20 | 2026-12-26 | [Logical sizes and insets](docs/progress.md#logical-sizes-and-insets) size and position horizontal LTR boxes through their physical cascade slots (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 1.19.1 | 2026-12-26 | [Relative item paint checks](docs/progress.md#relative-item-paint-checks) measure both cancellation points after final card placement (M4, M6, R08–R09, S03, V01). |
| 1.19 | 2026-12-26 | [Relative items](docs/progress.md#relative-items) keep badges and links on flex and grid cards after alignment (M6, R05–R06, R08–R09, X1, S03, V01–V04). |
| 1.18.1 | 2026-12-26 | [Absolute inset paint checks](docs/progress.md#absolute-inset-paint-checks) measure both cancellation points for independent job placement (M4, M6, R08–R09, S03, V01). |
| 1.18 | 2026-12-26 | [Absolute insets](docs/progress.md#absolute-insets) place badges, overlays and fixed links against their containing boxes (M6, R05–R06, R08–R09, X1, S03, V01–V04). |
| 1.17.2 | 2026-12-26 | [Layout integration](docs/progress.md#layout-integration) records both image fitting suites and combines the layout series with the corrected browser guide (M4, M6, R05–R09, B04–B05, S03, V01–V04). |
| 1.17.1 | 2026-12-26 | [Relative block paint checks](docs/progress.md#relative-block-paint-checks) measure both cancellation points on the updated guest (M4, M6, R08–R09, S03, V01). |
| 1.17 | 2026-12-26 | [Relative blocks](docs/progress.md#relative-blocks) offset in-flow paint and link targets without moving later siblings (M6, R05–R06, R08–R09, X1, S03, V01–V04). |
| 1.16.1 | 2026-12-26 | [Item order paint observations](docs/progress.md#item-order-paint-observations) measure both stops inside the updated guest fill (M4, M6, R08–R09, S03, V01). |
| 1.16 | 2026-12-26 | [Item order](docs/progress.md#item-order) places and paints flex and grid items independently of reading order (M6, R05–R06, R08–R09, B04–B05, X1, S03, V01–V04). |
| 1.15.1 | 2026-12-26 | [Ratio paint observations](docs/progress.md#ratio-paint-observations) locate the two growing fills for the updated renderer (M4, M6, R08–R09, S03, V01). |
| 1.15 | 2026-12-26 | [Preferred aspect ratios](docs/progress.md#preferred-aspect-ratios) reserve space on cards and pictures before and after decoding (M6, R05–R09, X1, S03, V01–V04). |
| 1.14.2 | 2026-12-26 | [Compact image paint checks](docs/progress.md#compact-image-paint-checks) remeasure both cancellation observations after restoring the display item budget (M4, M6, R08–R09, S03, V01). |
| 1.14.1 | 2026-12-26 | [Compact image destinations](docs/progress.md#compact-image-destinations) restore the display item budget and reject invalid image indices (M4, M6, R05–R09, S03, V01–V04). |
| 1.14 | 2026-12-26 | [Image fitting](docs/progress.md#image-fitting) preserves proportions and positions decoded pictures inside their boxes, with updated paint observations (M4, M6, R05–R09, X1, S03, V01–V04). |
| 1.13.1 | 2026-12-26 | [Automatic span verification](docs/progress.md#automatic-span-verification) records the matching Linux and Mac suites, including the signed host and both paint observations (M4, M6, S03, V01–V04). |
| 1.13 | 2026-12-26 | [Automatic spanning cells](docs/progress.md#automatic-spanning-cells) preserve column lengths under wrapping text and remeasure both offline paint pauses (M4, M6, R05–R06, R08–R09, X1, S03, V01–V04). |
| 1.12.5 | 2026-12-26 | [Forms and tables verification](docs/progress.md#forms-and-tables-verification) records full Linux and Mac results on the same tree, including the disk interruption (M4, M6, S03, V01–V04). |
| 1.12.4 | 2026-12-26 | [Signed host diagnostics](docs/progress.md#signed-host-diagnostics) identify failed assertions by test source location without forwarding runtime text (M2, M4, P01–P04, S01, V01). |
| 1.12.3 | 2026-12-26 | [Composition listener timing](docs/progress.md#composition-listener-timing) requires a quiet interval for each loopback check (M4, A03, S01–S02, V01). |
| 1.12.2 | 2026-12-26 | [Form and table paint observations](docs/progress.md#form-and-table-paint-observations) recalibrate the two offline first pauses for the changed guest with the same pixel checks and resource ceilings (M4, M6, A03, B13, R08–R09, S03, V01). |
| 1.12.1 | 2026-12-26 | [Column groups](docs/progress.md#column-groups) distinguish an implicit column from explicit children in fixed and automatic layout (M6, R05–R06, R08–R09, X1, V01). |
| 1.12 | 2026-12-26 | [Fixed tables](docs/progress.md#fixed-tables) use columns and the first row for tables with a declared width (M6, R05–R06, R08–R09, X1, S03, V01–V04). |
| 1.11 | 2026-12-26 | [Static form boxes](docs/progress.md#static-form-boxes) lay out choices and multiline fields in offline fixtures (M6, R05–R06, R08–R09, X1, S03, V01–V04). |
| 1.10-trial.1 | 2026-12-26 | [First-load answers](docs/progress.md#first-load-answers) count a revocation list until its own expiry for a day after our fetch, approve Amazon's sister issuers, drop its policy page and keep Apple's policy privately (M4, F03, S03–S04). Public loading stays off. |
| 1.10 | 2026-12-26 | [Page details](docs/progress.md#page-details) takes line heights and baselines from fonts, breaks words after hyphens, spreads stretched cards, gives controls and form groups browser defaults and reads every named character (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 1.09 | 2026-12-26 | [Table widths](docs/progress.md#table-widths) shares a table's width as browsers do, with percentages, declared widths that may shrink and surplus for flexible columns (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 1.08-floats.1 | 2026-12-26 | [Boxes beside floats](docs/progress.md#boxes-beside-floats) places tables, pictures and independent boxes next to floats, clears one side, and leaves out pictures past the 64th instead of refusing the page (M4, M6, X1, N03, R05–R06, R08–R09, S03, V01–V04). |
| 1.07 | 2026-12-26 | [Refusals, limits and a second audit pass](docs/progress.md#refusals-limits-and-a-second-audit-pass) shows malformed requests refused and page limits held on the signed offline path, and keeps Rust 1.88.0 (M4, N02–N03, S01–S04, V01–V04). |
| 1.06-margins.1 | 2026-12-26 | [Joined margins](docs/progress.md#joined-margins) lets parents share margins with their first and last child, as browsers do, and corrects boxes that clear floats (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 1.05 | 2026-12-25 | [Lists and a safer script engine](docs/progress.md#lists-and-a-safer-script-engine) registers 1,412 local observations and joins the engine advisory fix (M5, M6, J01–J03, X1, R05–R09, S01–S04). |
| 1.05-vm.1 | 2026-12-25 | [Script engine memory safety](docs/progress.md#script-engine-memory-safety) fixes RUSTSEC-2026-0709, adds four later fixes and removes unneeded engine objects (M5, J01–J03, S01–S04). |
| 1.05-lists.1 | 2026-12-25 | [Lists and inline text](docs/progress.md#lists-and-inline-text) gives every list its markers, draws lines along text, moves superscripts and subscripts, and aligns boxes as legacy HTML asks (M6, X1, R05–R09, S03, V01–V04). |
| 1.04 | 2026-12-25 | [HTML tree, foreign content and sharp pages](docs/progress.md#html-tree-foreign-content-and-sharp-pages) registers 1,322 local observations. Development builds [optimize the interpreter](docs/decisions/161-service-seal.md#processor-limit-in-debug-builds) under an unchanged limit (M4, M6, X1, R01–R09, S03, V01). |
| 1.03-crisp.1 | 2026-12-25 | [Sharp web pages](docs/progress.md#sharp-web-pages) draws page frames at the display's density inside unchanged ceilings and spreads the root or body background over the whole canvas (M4, M5, M7, D01, B01–B05, R03–R05, S02–S03, V01). |
| 1.03-tree.2 | 2026-12-25 | [Foreign content and quirks](docs/progress.md#foreign-content-and-quirks) keeps a drawing as one empty box, reads text-only elements as text and follows eight named quirks (M6, R01–R05, R07–R09, X1, S01, S03, V01–V04). |
| 1.03-tree.1 | 2026-12-25 | [HTML tree construction](docs/progress.md#html-tree-construction) supplies omitted tags, splits misnested formatting, moves stray table content and corrects seven defaults against the Standard (M6, R01–R05, R08–R09, X1, S03, V01–V04). |
| 1.02-galley.4 | 2026-12-25 | [Galley review](docs/progress.md#galley-review) corrects titles, crowding, Find, Library and alignment after a full-size review (M7, D01, B01–B05, B10). |
| 1.02-galley.3 | 2026-12-25 | [Galley in the trial app](docs/progress.md#galley-in-the-trial-app) joins the new window with the offline page session and pictures live pages from frames already held (M4, M7, D01, B01–B05, N01–N02, S03). |
| 1.02-galley.2 | 2026-12-25 | [Galley window](docs/progress.md#galley-window) replaces the Field Notes chrome, start page and palette in the app (M7, D01, B01–B05, B08–B10, P01–P04, S03). |
| 1.02-galley.1 | 2026-12-24 | [Galley groundwork](docs/progress.md#galley-groundwork) records the owner's choice and adds page miniatures and one stored reading position (M7, D01, B01–B05, B10, P01–P04, S03). |
| 1.01-design.1 | 2026-12-24 | [Three directions to replace Field Notes](docs/progress.md#three-directions-to-replace-field-notes) audits the shipped window and compares nine static captures (M7, D01, B01–B05, P01–P02). No shipping change. |
| 1.02 | 2026-12-25 | [Defaults, trial app and launch counts](docs/progress.md#defaults-trial-app-and-launch-counts) registers 1,254 local observations (M4, M6, X1, A03, R05–R09, S01–S03). |
| 1.02-html.1 | 2026-12-25 | [HTML defaults](docs/progress.md#html-defaults) lays out plain tables and legacy table attributes below author CSS and settles the default cell alignment (M6, X1, R05–R09, S03, V01–V04). |
| 1.01-count.1 | 2026-12-25 | [Counted service load](docs/progress.md#counted-service-load) judges the composition load by the launch owners' own counts and explains the missed renderer (M4, A03, S01–S03). No product or gate change. |
| 1.01-live.1 | 2026-12-24 | [Address bar to page session](docs/progress.md#address-bar-to-page-session) adds a separate trial app without a network permission, gives the network child the worker limits, passes N2 and N3 cases through the app with compiled replies and writes the locked network recipe (M4, A03, B06–B09, F02–F03, N01–N05, S01–S04). The maintenance tool keeps the fetched CT schema for review. Public loading stays off. |
| 1.00-trace.1 | 2026-12-24 | [Panel folder records](docs/progress.md#panel-folder-records) never reach the preferences file, and the trace check now watches the whole run (M5, B12, S01–S02). |
| 1.01 | 2026-12-24 | [Grid, content and effects](docs/progress.md#grid-content-and-effects) registers 1,194 local observations (M6, X1, R05–R09, S03). |
| 0.99-content.6 | 2026-12-24 | [Effects on explicit grid items](docs/progress.md#effects-on-explicit-grid-items) joins generated boxes and box effects with grid tracks (M6, X1, R05–R09, S03, V01–V04). |
| 0.99-content.5 | 2026-12-24 | [Outer box shadows](docs/progress.md#outer-box-shadows) adds offset, spread, blur and color with a cost charged before work (M6, X1, R05–R09, S03, V01–V04). |
| 0.99-content.4 | 2026-12-24 | [Opacity groups](docs/progress.md#opacity-groups) fades an element and its contents as one bounded layer (M6, X1, R05–R09, S03, V01–V04). |
| 0.99-content.3 | 2026-12-24 | [Hidden boxes](docs/progress.md#hidden-boxes) adds inherited `visibility` without a new style field (M6, X1, R05–R09, B04–B05, S03, V01–V04). |
| 0.99-content.2 | 2026-12-24 | [Counters](docs/progress.md#counters-in-generated-text) adds scoped decimal counters to generated text (M6, X1, R05–R09, S03, V01–V04). |
| 0.99-content.1 | 2026-12-24 | [Generated boxes](docs/progress.md#generated-boxes) adds `::before`, `::after`, string and attribute content and `clear: both` to styled fixtures (M6, X1, R05–R09, B04–B05, B10, S03, V01–V04). |
| 0.99-grid.2 | 2026-12-24 | [Definite column item heights](docs/progress.md#definite-column-item-heights) let children of a flexed item resolve percentages when its size ignores them (M6, X1, R05–R09, S03, V01–V04). |
| 0.99-grid.1 | 2026-12-24 | [Explicit grid tracks](docs/progress.md#explicit-grid-tracks) add sized and repeated tracks, placement and alignment to offline grids under the slot budget (M6, X1, R05–R09, S03, V01–V04). |
| 1.00-bound.1 | 2026-12-24 | [Bound broker study after the worker contract](docs/progress.md#bound-broker-study-after-the-worker-contract) corrects how that study stops its child (M4, A03, S01–S04). No product or gate change. |
| 1.00 | 2026-12-24 | [Local file and verified workers](docs/progress.md#local-file-and-verified-workers) joins the picked local page and the approved worker launch (M4, M5, M7, A03, B12, J01–J03, N01–N02, S01–S04). |
| 0.98-launch.2 | 2026-12-24 | [Services on the verified launch](docs/progress.md#services-on-the-verified-launch) move both offline services to confirmed workers and remove the old v4 launch (M4, M5, A03, N01–N02, S01–S04). |
| 0.98-launch.1 | 2026-12-24 | [Verified worker launch](docs/progress.md#verified-worker-launch) accepts the worker contract and tests it with the real renderer and broker child (M4, M5, A03, N01–N02, S01–S04). Owner decision. Public loading stays off. |
| 0.99-file.5 | 2026-12-24 | [Field Notes for local files](docs/progress.md#field-notes-for-local-files) restyles the local file window with the shared chrome and joins it to the combined tree (M5, M7, D01, B04, B12). |
| 0.96-file.4 | 2026-12-24 | [Signed Mac evidence](docs/progress.md#open-file-package) covers denial, tampering, hostile pages, Stop and recovery. The real open panel still needs a person (M5, A03, B12, S01–S04). |
| 0.96-file.3 | 2026-12-24 | [Open File package](docs/progress.md#open-file-package) adds one menu action, one read and a labeled window in a separate signed package (M5, A03, B12, S01–S04). |
| 0.96-file.2 | 2026-12-23 | [Local page worker](docs/progress.md#local-page-worker) runs bounded scripts against the reserved VM and refuses to start without a sandbox (M5, J01–J03, S01–S03). |
| 0.96-file.1 | 2026-12-23 | [Local file contract](docs/progress.md#local-file) records the owner's read-only grant for one picked HTML file and its threat review (M5, A03, B12, J01–J03, S01–S04). |
| 0.98-m04.1 | 2026-12-24 | [M04 issuer and trial runbook](docs/progress.md#m04-issuer-and-trial-runbook) replaces M03 with Amazon ECDSA 256 M04 as the one approved leaf issuer and writes the stop-first steps for the trial (M4, F03, S03–S04). Nothing was fetched except one public certificate chain. |
| 0.96-notes.6 | 2026-12-24 | [Signed checks for Field Notes](docs/progress.md#signed-checks-for-field-notes) record the page, host and packaged runs after correcting the tab diagnostic for the start page (M7, D01, S01). |
| 0.99 | 2026-12-24 | [Flex, Field Notes and one-page evidence](docs/progress.md#flex-field-notes-and-one-page-evidence) registers 997 local observations and joins the chosen browser design (M4, M6, M7, X1, D01, B01–B05, F03, R05–R09, S03). |
| 0.96-notes.6 | 2026-12-24 | [Signed checks for Field Notes](docs/progress.md#signed-checks-for-field-notes) record the page and host runs and correct the packaged tab diagnostic for the start page (M7, D01, S01). |
| 0.96-notes.5 | 2026-12-24 | [Field Notes menus and settings](docs/progress.md#field-notes-menus-and-settings) add a Settings sheet for the two saved preferences, a page menu and a reviewed capture set (M7, D01, B01–B05, B10, P03–P04). |
| 0.96-notes.4 | 2026-12-23 | [Field Notes Library and notices](docs/progress.md#field-notes-library-and-notices) restyle the existing sheet, Find and failure lines without changing their owners (M7, D01, B04–B05, B08–B10, P03–P04). |
| 0.96-notes.3 | 2026-12-23 | [Compact and private window states](docs/progress.md#compact-and-private-window-states) check private omissions, long addresses and contrast at three window sizes (M7, D01, B01–B05, P01–P02). |
| 0.96-notes.2 | 2026-12-23 | [Field Notes start page](docs/progress.md#field-notes-start-page) gives new tabs and windows the bundled contents page without a false address (M7, D01, B01–B05). |
| 0.96-notes.1 | 2026-12-23 | [Field Notes rail and address row](docs/progress.md#field-notes-rail-and-address-row) replace the tab strip and toolbar in the app after the owner's choice (M7, D01, B01–B05). |
| 0.98-page.1 | 2026-12-24 | [Candidate first page](docs/first-load.md#candidate-first-page) records certificates and headers for one manual load, with its issuer still unapproved (M4, F03, S03–S04). |
| 0.98-logset.1 | 2026-12-24 | [CT list and trial evidence](docs/progress.md#ct-list-and-trial-evidence) parses a synthetic CT list and rechecks a compiled bundle for one page behind an unused build flag (M4, F03, S03–S04). Ordinary builds and the empty bundle still refuse. |
| 0.95-flex.5 | 2026-12-24 | [Flex size limits](docs/progress.md#flex-size-limits) join minimum and maximum sizes with factors, wrapping, columns and gaps (M6, X1, R05–R09, S03, V01–V04). |
| 0.95-flex.4 | 2026-12-23 | [Flex wrapping](docs/progress.md#flex-wrapping) breaks offline rows into independently sized lines (M6, X1, R05–R09, S03, V01–V04). |
| 0.95-flex.3 | 2026-12-23 | [Flex directions](docs/progress.md#flex-directions) add columns and both visual reversals (M6, X1, R05–R09, S03, V01–V04). |
| 0.95-flex.2 | 2026-12-23 | [Flexible lengths](docs/progress.md#flexible-lengths) resolve factors and bases on one offline row (M6, X1, R05–R09, S03, V01–V04). |
| 0.95-flex.1 | 2026-12-23 | [Flex gaps and alignment](docs/progress.md#flex-gaps-and-alignment) position one offline row and space implicit grid rows (M6, X1, R05–R09, S03, V01–V04). |
| 0.97 | 2026-12-24 | [Box, text, table and trust evidence](docs/progress.md#box-text-table-and-trust-evidence) registers 898 local observations and joins the offline certificate, document and worker studies (M4, M5, M6, X1, A03, F03, J01–J03, R05–R09, S01–S04). |
| 0.95-table.4 | 2026-12-23 | [Collapsed borders](docs/progress.md#collapsed-borders) resolve and paint shared solid borders under the slot budget offline (M6, X1, R05–R09, S03, V01–V02). |
| 0.95-table.3 | 2026-12-23 | [Border spacing](docs/progress.md#border-spacing) separates cells with inherited gaps and clips the layers behind them offline (M6, X1, R05–R09, V01–V02). |
| 0.95-table.2 | 2026-12-23 | [Cell alignment](docs/progress.md#cell-alignment) moves finished contents to the top, middle, bottom or row baseline offline (M6, X1, R05–R09, V01–V02). |
| 0.95-table.1 | 2026-12-23 | [Table spans](docs/progress.md#table-spans) place bounded column and row spans and grow shared tracks offline (M6, X1, R05–R09, S03, V01–V02). |
| 0.96-sct.1 | 2026-12-23 | [Embedded timestamp verification](docs/progress.md#embedded-timestamp-verification) checks SCT signatures and counts offline, and the [first load list](docs/first-load.md) orders what remains (M4, F03, S03–S04). Public admission stays closed. |
| 0.96-ct.2 | 2026-12-23 | [CT list check time](docs/progress.md#ct-list-check-time) counts freshness from our own verified fetch, with version rollback refusal (M4, F03, S03–S04). Owner decision. Public admission stays closed. |
| 0.96-contract.1 | 2026-12-23 | [Worker contract study](docs/progress.md#worker-contract-study) evaluates a proposed launch and shutdown contract and closes broker admission on failed exchange cleanup (M4, M5, A03, N01–N02, S01–S04). |
| 0.95-spacing.1 | 2026-12-23 | [Text spacing and case](docs/progress.md#text-spacing-and-case) add tracking, word spacing, case mapping and first-line indentation while runs keep their source text (M6, X1, R05–R09, B04–B05, S03, V01–V04). |
| 0.96-ct.1 | 2026-12-23 | [CT publication statement search](docs/progress.md#ct-publication-statement-search) found no Apple statement binding the exact list to its publication time (M4, F03, S03–S04). No trust or gate change. |
| 0.95-limits.1 | 2026-12-23 | [Box limits](docs/progress.md#box-limits) add minimum and maximum sizes to existing layout modes (M6, X1, R05–R09, S03, V01–V04). |
| 0.95-document.1 | 2026-12-23 | [Offline document study](docs/progress.md#offline-document-study) checks a single runtime fixture and final frame in a disposable worker (M5, A03, J01–J03, S01–S03, R08, V01). |
| 0.95-shape.1 | 2026-12-23 | [Pinned complex shaping](docs/progress.md#pinned-complex-shaping) compares Hebrew clusters, offsets and face resolution (M6, R05–R09, S03). |
| 0.95-glyphs.1 | 2026-12-23 | [Positioned RTL glyphs](docs/progress.md#positioned-rtl-glyphs) bound supplied design units and use the Rust mask pipeline offline (M6, R07, S03, V01–V02). |
| 0.95-font-cost.1 | 2026-12-23 | [Font cascade storage](docs/progress.md#font-cascade-storage) checks temporary ancestry and rule allocations in fresh offline passes under unchanged limits (M6, X1, R05–R09, F04, S03, V01–V04). |
| 0.94 | 2026-12-23 | [Media and bookmark verification](docs/progress.md#media-and-bookmark-verification) covers the combined renderer, shell and isolated controls (M2, M5, M6, B10, J02, R05–R09, S03, X1). |
| 0.94-media.1 | 2026-12-23 | [Combined media controls](docs/progress.md#combined-media-controls) register 700 local observations and progressive JPEG replay (M6, X1, R05–R09, S03). |
| 0.94-bookmarks.1 | 2026-12-23 | [Bookmark actions](docs/progress.md#bookmark-actions) cover editing, opening a single result and retiring old controls (M2, B10, P01–P04). |
| 0.94-jpeg.1 | 2026-12-23 | [Progressive JPEG](docs/progress.md#progressive-jpeg) adds bounded spectral selection and successive approximation for offline images (M6, X1, R07–R08, S03, V01–V02). |
| 0.94-gif.1 | 2026-12-23 | [Offline GIF selection](docs/progress.md#offline-gif-selection) composites one bounded frame by index or elapsed time (M6, X1, R07, S03, V01–V02). |
| 0.94-codecs.1 | 2026-12-23 | [Local image codecs](docs/progress.md#local-image-codecs) exercise bounded WebP and AVIF stills through the Rust painter (M6, R07–R09, S03). |
| 0.94-queue.1 | 2026-12-23 | [VM queue study](docs/progress.md#vm-queue-study) bounds native jobs and virtual timers together in an isolated offline build (M5, J02, S03). |
| 0.94-faces.1 | 2026-12-23 | [Bundled font faces](docs/progress.md#bundled-font-faces) select embedded files for offline measurement and paint (M6, X1, R05–R09, F04, S03, V01–V02). |
| 0.93 | 2026-12-23 | [Reader and image verification](docs/progress.md#reader-and-image-verification) covers offline history, Find, the compiled catalog and packed PNG decoding (M5, M6, B04–B09, J01–J03, R07–R09, S03). |
| 0.93-travel.1 | 2026-12-23 | [Restored reader actions](docs/progress.md#restored-reader-actions) exercise stale geometry, Find and link actions across Back and Forward (B04–B09, N01–N02, V04). |
| 0.93-text.1 | 2026-12-23 | [Reader text projection](docs/progress.md#reader-text-projection) keeps Find, selections and accessible links aligned with transformed and scrolling content (B04–B05, R08–R09, V04). |
| 0.93-catalog.1 | 2026-12-23 | [Catalog session](docs/progress.md#catalog-session) adds repeatable selections and timed details to the fixed worker checks (M5, J01–J03, R03, R05, R08, S02–S03). |
| 0.93-restore.1 | 2026-12-23 | [Reader traversal](docs/progress.md#reader-traversal) reuses one bundled layout under fresh document identities (M2, M6, B06–B10, N01–N02, P01–P04, R05–R09, V01–V04). |
| 0.93-png.1 | 2026-12-23 | [Packed PNG](docs/progress.md#packed-png) adds grayscale and palette fixtures at three sub-byte depths with native and interpreted replay (M6, X1, R07–R08, S03, V01–V02). Both fixed paint pauses failed. |
| 0.92.1 | 2026-12-23 | [Inline storage verification](docs/progress.md#inline-storage-verification) records the allocation and rendering controls for the compact layout data (M6, R06, R08, V01–V04). |
| 0.92-span.1 | 2026-12-23 | [Inline storage](docs/progress.md#inline-storage) bounds the cost of retaining static controls in a line (M6, R06, R08, V01–V04). |
| 0.92 | 2026-12-23 | [Visual and DOM verification](docs/progress.md#visual-and-dom-verification) records the combined fixture evidence and fixed paint samples (M5, M6, J01–J03, R05–R09, X1, S03). |
| 0.92-mixed.1 | 2026-12-23 | [Mixed visual effects](docs/progress.md#mixed-visual-effects) compare transformed clips, scrolled links and sticky layers (M6, R05–R09, X1). |
| 0.92-overflow.1 | 2026-12-23 | [Block overflow](docs/progress.md#block-overflow) clips ordinary flow and bounds Rust fixture offsets (M6, R05–R06, R08–R09, S03, X1). |
| 0.92-sticky.1 | 2026-12-23 | [Sticky block flow](docs/progress.md#sticky-block-flow) adds viewport offsets, containing bounds and ordered hit regions to offline fixtures. |
| 0.92-transforms.1 | 2026-12-23 | [Basic block transforms](docs/progress.md#basic-block-transforms) preserve flow while moving paint, hits and targets (M6, R04–R09, S03, X1). |
| 0.92-radius.1 | 2026-12-23 | [Rounded borders](docs/progress.md#rounded-borders) join per-side colors with rounded paint and hit testing (M6, X1, R05–R09, S03). |
| 0.91-paint.1 | 2026-12-23 | [Forms and gradients](docs/progress.md#forms-and-gradients) combine inert controls with CSS layers and register 536 cases (M6, R04–R09, X1). |
| 0.91-dom-integration.1 | 2026-12-23 | [Combined DOM checks](docs/progress.md#combined-dom-checks) register scoped queries and synthetic input dispatch in the signed checks (M5, J01–J03, S03). |
| 0.91-key-events.1 | 2026-12-23 | [Synthetic keyboard and input events](docs/progress.md#synthetic-keyboard-and-input-events) check editing, prevention and job order across timer turns (M5, J01–J03, S03). |
| 0.91-dom-lists.1 | 2026-12-23 | [Scoped DOM lists](docs/progress.md#scoped-dom-lists) cover static queries, dataset and checked element moves (M5, J01–J02, R03, R05, R08, S03). |
| 0.91-form-paint.1 | 2026-12-23 | [Offline form paint](docs/progress.md#offline-form-paint) adds inert controls, masked runs and clipped links (M6, X1, R04–R09, S03). |
| 0.91-gradients.1 | 2026-12-23 | [Gradient backgrounds](docs/progress.md#gradient-backgrounds) add directional fills with no new resource lookup (M6, X1, R05–R09, S03). |
| 0.90 | 2026-12-23 | [Interaction and style verification](docs/progress.md#interaction-and-style-verification) covers 480 local cases, compiled QuickJS interactions and paired CSS work (M5, M6, J01–J02, X1, R05–R09, S03). |
| 0.90-reading-queue.1 | 2026-12-23 | [Reading queue controls](docs/progress.md#reading-queue-controls) check QuickJS class changes and timer-driven paint (M5, J01–J02, S03, R05–R09). |
| 0.90-dom.1 | 2026-12-23 | [Offline DOM actions](docs/progress.md#offline-dom-actions) cover listener lifetime and class-driven rendering (M5, J01–J02, R03, R05, R08, S03). |
| 0.90-timers.1 | 2026-12-23 | [Virtual timer turns](docs/progress.md#virtual-timer-turns) cover callback arguments, intervals, cancellation and shared queue limits (M5, J01–J02, S03). |
| 0.90-variable-edges.1 | 2026-12-23 | [Variable box values](docs/progress.md#variable-box-values) resolve fixture dimensions, logical spacing and borders at the winning priority (M6, X1, R05–R09, S03). |
| 0.90-cascade.1 | 2026-12-23 | [Cascade costs](docs/progress.md#cascade-costs) compare offline style passes, matching work and exact output under unchanged limits (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.89 | 2026-12-23 | [Responsive verification](docs/progress.md#responsive-verification) covers 432 local cases, reader resize and width-aware packet rendering (M6, X1, B04–B05, R05–R09, S03). |
| 0.89-width-packets.1 | 2026-12-23 | [Responsive packets](docs/progress.md#responsive-packets) use the same CSS viewport width during discovery and layout (M6, X1, R05–R09, S03, V01–V04). |
| 0.89-media.1 | 2026-12-23 | [Screen width queries](docs/progress.md#screen-width-queries) in the offline cascade (M6, X1, R05–R06, R08–R09, F04, S03, V01–V04). |
| 0.89-reader-width.1 | 2026-12-23 | [Reader media widths](docs/progress.md#reader-media-widths) apply logical viewport changes to prepared and active offline fixtures (M6, X1, B04–B05, N01–N02, R05–R09, S03). |
| 0.88 | 2026-12-23 | [Reading list and tab verification](docs/progress.md#reading-list-and-tab-verification) covers 384 local cases, independent tab selection and signed fixture checks (M6, M7, X1, D01, R05–R09, S03). |
| 0.88-reading-list.1 | 2026-12-23 | [Reading list checks](docs/progress.md#reading-list-checks) compare local typography, selectors and margins with explicit controls under each style policy (M6, X1, R05–R09, V01–V04). |
| 0.88-study-tabs.1 | 2026-12-23 | [Offscreen tab selection](docs/progress.md#offscreen-tab-selection) checks local reader identity, close, zoom and background delivery (M7, D01, B01–B05). |
| 0.88-selector-lists.1 | 2026-12-23 | [Functional selector lists](docs/progress.md#functional-selector-lists) add bounded compound alternatives and exclusions to the offline cascade (M6, X1, R03, R05–R06, R08–R09, S03, V01–V04). |
| 0.88-font.1 | 2026-12-23 | [Font shorthand](docs/progress.md#font-shorthand) in the offline typography cascade (M6, X1, R05–R09, S03, V01–V04). |
| 0.88-logical.1 | 2026-12-23 | [Logical edges](docs/progress.md#logical-edges) share the horizontal LTR margin and padding cascade in offline fixtures (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.87 | 2026-12-23 | [Directory and layout verification](docs/progress.md#directory-and-layout-verification) covers 240 local observations, paired layout timings and offscreen chapter selection (M6, M7, X1, D01, R05–R09, S03). |
| 0.87-directory.1 | 2026-12-23 | [Directory rows](docs/progress.md#directory-rows) check selection, wrapping, color and destination boundaries together (M6, X1, R05–R09, V01–V04). |
| 0.87-field-notes.1 | 2026-12-23 | [Offscreen Field Notes](docs/progress.md#offscreen-field-notes) explores the local start screen and chapter selection (M7, D01, B01–B05). No shipping change. |
| 0.87-structural.1 | 2026-12-23 | [Structural selectors](docs/progress.md#structural-selectors) add bounded child positions and local list and table checks (M6, X1, R03, R05–R06, R08–R09, S03, V01–V04). |
| 0.87-hsl.1 | 2026-12-23 | [HSL theme colors](docs/progress.md#hsl-theme-colors) in the existing offline cascade, with independent authored observations and masked guest frames (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.87-wrap.1 | 2026-12-23 | [Emergency text wrapping](docs/progress.md#emergency-text-wrapping) in offline styled lines and intrinsic sizing (M6, X1, R05–R09, S03, V01–V04). |
| 0.87-row-cost.1 | 2026-12-23 | [Block edge costs](docs/progress.md#block-edge-costs) compare repeated layouts against the integrated engine (M6, R05–R06, R08–R09, S03, V01–V04). No behavior, limit or gate change. |
| 0.86 | 2026-12-23 | [Local compatibility verification](docs/progress.md#local-compatibility-verification) joins the 108 authored observations, short-page measurements and offscreen chrome study (M6, M7, D01, X1, R05–R09, S03). |
| 0.86-page-patterns.1 | 2026-12-23 | [Local page patterns](docs/progress.md#local-page-patterns) exercise combined selectors, sizing and alignment at two widths (M6, X1, R05–R09, V01–V04). |
| 0.86-attribute.1 | 2026-12-23 | [HTML attribute selectors](docs/progress.md#html-attribute-selectors) for offline fixtures and separate local observations (M6, X1, R05–R06, R08–R09, S03, V01–V02). |
| 0.86-box-sizing.1 | 2026-12-23 | [Box sizing](docs/progress.md#box-sizing) for offline styled dimensions and separate authored observations (M6, X1, R05–R09, S03, V01–V04). |
| 0.86-chrome.1 | 2026-12-23 | [Offline M7 study](docs/progress.md#reader-chrome-study) of window, tabs and address controls (D01, B01–B05, B08–B10). No production change. |
| 0.86-text-align.1 | 2026-12-23 | [Horizontal text alignment](docs/progress.md#horizontal-text-alignment) in offline styled lines with a separate authored matrix (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.86-short-layout.1 | 2026-12-23 | [Short line measurement](docs/progress.md#short-line-measurement) defers key setup and measures standalone printable runs in one pass. [Paired Linux results](benchmarks/short-layout.md#linux-results) match output and allocation counts. Both fixed paint observations failed (M6, R06–R09, S03, V01–V04). No limit or gate change. |
| 0.85 | 2026-12-23 | [Placement verification](docs/progress.md#placement-verification) compares scene storage and mixed contexts and distinguishes service fixture failures (M4, M6, S01–S04, R05–R09, V01–V04). |
| 0.85-flow-replay.1 | 2026-12-23 | [Nested float replay](docs/progress.md#nested-float-replay) checks shifted static origins, viewport attachment and document bands on mixed fixtures (M6, R04–R09, S03, V01–V02). |
| 0.85-scene-storage.1 | 2026-12-23 | [Scene storage](docs/progress.md#scene-storage) compares temporary positioning data and retained fixed ranges in offline layouts (M6, R06, R08–R09, S03, V01–V04). No behavior or gate change. |
| 0.84 | 2026-12-23 | [Full display sample](docs/progress.md#full-display-sample) verifies 592 CSS observations, fixed input and controlled tile events (M4, M6, X1, R04–R09, S01–S04). |
| 0.84-position-float.1 | 2026-12-23 | [Position and float integration](docs/progress.md#position-and-float-integration) combines all four caller groups and checks native and guest layout (M6, X1, R05–R09, S03, V01–V04). |
| 0.84-fixed-input.1 | 2026-12-23 | [Fixed link input](docs/progress.md#fixed-link-input) keeps native reader clicks and focus on the painted viewport after scrolling (M6, R09, V04). |
| 0.84-service-contract.1 | 2026-12-23 | [Managed service review](docs/progress.md#managed-service-review) checks documented guarantees for both roles (M4, A03, S01–S04). Keep production adoption blocked. |
| 0.84-position-flow.1 | 2026-12-23 | [Automatic positioned boxes](docs/progress.md#automatic-positioned-boxes) in offline styled fixtures (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.84-float-flow.1 | 2026-12-23 | [Horizontal floats](docs/progress.md#horizontal-floats) in offline styled flow and two pinned display groups (M6, X1, R04–R09, S03, V01–V04). |
| 0.83 | 2026-12-23 | [Nested layout verification](docs/progress.md#nested-layout-verification) combines computed line values, nested placement and Apple Silicon measurements (M4, M6, X1, R05–R09, S03, V01–V04). |
| 0.83-line-normal.1 | 2026-12-23 | [Computed normal line height](docs/progress.md#computed-normal-line-height) distinguishes the keyword from equal numeric heights in offline fixtures (M6, X1, R05–R06, R08–R09, S03, V01–V04). Both fixed paint checks remain open. |
| 0.83-nested-cost.1 | 2026-12-23 | [Nested scene placement](docs/progress.md#nested-scene-placement) compares repeated child placement, native replay and guest work (M6, R06, R08–R09, S03, V01–V04). No contract or gate change. |
| 0.82 | 2026-12-23 | [Display verification](docs/progress.md#display-verification) compares the merged renderer, fixed paint positions and compiler and package evidence (M4, M6, R04–R09, S01–S04, V01–V04). |
| 0.82-display.1 | 2026-12-23 | [Mixed container layout](docs/progress.md#mixed-container-layout) covers every literal display case, nested contexts and updated paint study offsets (M6, X1, R04–R09, S03, V01–V04). |
| 0.82-grid-flow.1 | 2026-12-23 | [Implicit grid rows](docs/progress.md#implicit-grid-rows) in styled fixtures (M6, X1, R04–R09, S03, V01–V04). |
| 0.82-table-roles.1 | 2026-12-23 | [Table wrappers and tracks](docs/progress.md#table-wrappers-and-tracks) extend sparse tables and inline placement in offline fixtures (M6, X1, R04–R09, S03, V01–V04). |
| 0.82-flow-cost.1 | 2026-12-23 | [Styled layout setup](docs/progress.md#styled-layout-setup) combines repeated style scans and measures ordinary pages on Linux and Apple Silicon (M6, R05–R09, S03, V01–V04). No contract or gate change. |
| 0.82-flex-flow.1 | 2026-12-23 | [Single-line flex](docs/progress.md#single-line-flex) in offline styled fixtures (M6, X1, R04–R09, S03, V01–V04). |
| 0.81 | 2026-12-23 | [Integrated display contexts](docs/progress.md#integrated-display-contexts) combine three display groups, Mac text measurements and isolated rendering checks (M4, M6, R04–R09, S01–S04). |
| 0.81-signed-xpc.1 | 2026-12-22 | [Development XPC renderer](docs/progress.md#development-xpc-renderer) tests selection of the embedded service with paired signing checks (M4, A03, S01–S04). |
| 0.81-restore-clock.1 | 2026-12-22 | [Snapshot return time](docs/progress.md#snapshot-return-time) checks complete CT and CRL windows across an offline read (M4, F03, S04). |
| 0.81-paint-review.1 | 2026-12-22 | [Protocol-specific paint checks](docs/progress.md#protocol-specific-paint-checks) report v2 and v4 timing drift separately during offline verification (M4, M6, S03, V01–V04). |
| 0.81-ct-window.1 | 2026-12-22 | [CT snapshot intervals](docs/progress.md#ct-snapshot-intervals) retain publication bounds and recheck offline history (M4, F03, S03–S04). No gate change. |
| 0.81-xpc-raster.1 | 2026-12-22 | [Embedded XPC raster](docs/progress.md#embedded-xpc-raster) checks one interpreted operation and refusal of reuse in an opt-in signed pair (M4, A03, R08–R09, S01–S04). No gate change. |
| 0.81-table-flow.1 | 2026-12-22 | [Block table flow](docs/progress.md#block-table-flow) for offline M6 fixtures (X1, R05–R09, S03, V01–V04). No gate change. |
| 0.81-ruby-flow.1 | 2026-12-22 | [Horizontal ruby](docs/progress.md#horizontal-ruby) pairs text and annotations in offline styled flow (M6, X1, R04–R09, S03, V01–V04). |
| 0.81-metrics-speed.1 | 2026-12-22 | [Positioned line prefixes](docs/progress.md#positioned-line-prefixes) in M6 normal flow, paired against the ADR 165 callback (R06–R09, S03, V01–V04). |
| 0.81-atomic-flow.1 | 2026-12-22 | [Atomic flow roots](docs/progress.md#atomic-flow-roots) in offline line layout and pinned display checks (M6, X1, R04–R09, S03, V01–V04). |
| 0.80 | 2026-12-22 | [Integrated line layout](docs/progress.md#integrated-line-layout) joins scene and guest checks, Apple timings, publication controls and signing rules (M4, M6, F03, R05–R09, S01–S04). |
| 0.80-team-seal.1 | 2026-12-22 | [Development launch rules](docs/progress.md#development-launch-rules) check service and worker constraints on a separate signed offline build (M4, A03, S01–S04). |
| 0.80-crl-time.1 | 2026-12-22 | [CRL time evidence](docs/progress.md#crl-time-evidence) separates issuer signature and freshness from scope and checks expiry before replacement (M4, F03, S04). |
| 0.80-ct-age.1 | 2026-12-22 | [CT publication bounds](docs/progress.md#ct-publication-bounds) model list identity, age and ordering on synthetic inputs (M4, F03, S03–S04). No trust or gate change. |
| 0.80-service-seal.1 | 2026-12-22 | [Service signing study](docs/progress.md#service-signing-study) examines declarative constraints and XPC pins on both offline services (M4, A03, S01–S04). No gate change. |
| 0.80-space-finish.1 | 2026-12-22 | [Breaks in preserved whitespace](docs/progress.md#breaks-in-preserved-whitespace) handles the remaining seven pinned white-space calls in offline styled flow (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.80-run-in.1 | 2026-12-22 | [Run-in flow](docs/progress.md#run-in-flow) adds sibling fixup and inline markers on offline fixtures (M6, X1, R04–R09, S03, V01–V04). |
| 0.80-inline-list.1 | 2026-12-22 | [Inline flow list items](docs/progress.md#inline-flow-list-items) share ordinals with blocks and fit their markers inside lines (M6, X1, R04–R09, S03, V01–V04). |
| 0.80-line-speed.1 | 2026-12-22 | [Joined text measurement](docs/progress.md#joined-text-measurement) profiles repeated prefixes in offline normal flow against exact scenes and frames (M6, R06–R09, S03, V01–V04). No gate change. |
| 0.79 | 2026-12-22 | [Combined controls and paint](docs/progress.md#combined-controls-and-paint) verify both signed study positions with the combined guest and reconcile offline policy checks (M4, M6, F03, R05–R09, S01–S04). |
| 0.79-apple-viewport.1 | 2026-12-22 | [Apple viewport comparisons](docs/progress.md#apple-viewport-comparisons) repeat the paired paint checks on arm64 (M6, R08, V03–V04). |
| 0.79-link-audit.1 | 2026-12-22 | [Verifier linkage audit](docs/progress.md#verifier-linkage-audit) checks test-only trust APIs in the signed reader and synthetic composition (M4, F03, S04). |
| 0.79-paint-index.1 | 2026-12-22 | [Frame viewport reuse](docs/progress.md#frame-viewport-reuse) measures repeated clip setup during retained CPU paint (M6, R08–R09, S03, V01–V04). No contract or gate change. |
| 0.79-flow-root.1 | 2026-12-22 | [Block flow roots](docs/progress.md#block-flow-roots) in normal flow, including list markers, margin boundaries and links (M6, X1, R04–R09, S03, V01–V04). |
| 0.79-space-trim.1 | 2026-12-22 | [Whitespace at box edges](docs/progress.md#whitespace-at-box-edges) covers trimming before inline flow and the pinned shorthand observations (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.79-trial-maintenance.1 | 2026-12-22 | [Manual trial evidence](docs/progress.md#manual-trial-evidence) limits a standalone Mac refresh to two publishers and offline use (M4, F03, S04). |
| 0.79-issuer-check.1 | 2026-12-22 | [Offline CRL staging](docs/progress.md#offline-crl-staging) checks signed lists for two pinned issuers outside the browser (M4, F03, S04). |
| 0.79-audit-pipeline.1 | 2026-12-22 | [Document and response self-audit](docs/progress.md#document-and-response-self-audit) checks staged discovery, policy, limits and session receipt handling (M4, A03, B06–B09, F01–F04, N01–N02, P01, S02–S04). No gate change. |
| 0.79-raster-owner.1 | 2026-12-22 | [Raster wait ownership](docs/progress.md#raster-wait-ownership) bounds ordinary v4 cleanup (M4, A03, B13, N01–N02, S01–S04). No gate change. |
| 0.79-variable-color.1 | 2026-12-22 | [RGB custom properties](docs/progress.md#rgb-custom-properties) resolve the pinned root variables in the offline cascade (M6, X1, R05–R06, R08, S03, V01–V04). |
| 0.78-mac-crypto.1 | 2026-12-22 | [Offline Mac signature checks](docs/progress.md#offline-mac-signature-checks) examine embedded timestamps and signed revocation dates on pinned inputs only (M4, F03, S04). |
| 0.77 | 2026-12-22 | [Combined CSS and trust checks](docs/progress.md#combined-css-and-trust-checks) recheck partial paint, target inputs and the audit after list, color and whitespace changes (M4, M6, F03, R05–R09, S01–S04). |
| 0.77-marker-color.1 | 2026-12-22 | [Marker color integration](docs/progress.md#marker-color-integration) compares native and guest list hits and calculated ink under all style masks (R05–R06, R08–R09, S03). |
| 0.77-personal-audit.2 | 2026-12-22 | [Dependency comparison replay](docs/progress.md#dependency-comparison-replay) links source evidence and status review scope (M4, F03, S04). |
| 0.77-personal-audit.1 | 2026-12-22 | M4, F02–F03, S01–S04 [Personal self-audit](docs/progress.md#personal-self-audit) defines candidate review and limits the Apple trust experiment to offline tests. |
| 0.77-target-paint.1 | 2026-12-22 | [Target paint replay](docs/progress.md#target-paint-replay) checks identical scenes and compares retained paints on Apple Silicon (M6, R08, V03–V04). |
| 0.77-atomic-owner.1 | 2026-12-22 | [Single-use owner study](docs/progress.md#single-use-owner-study) evaluates a kernel-bound image and an exclusively waited fork for fixed work (M4, A03, S01–S04). No gate change. |
| 0.77-release-handshake.1 | 2026-12-22 | [Cooperative release study](docs/progress.md#cooperative-release-study) checks one-use page admission after synthetic child entry (M4, A03, S01–S04). No gate change. |
| 0.77-status-bundle.1 | 2026-12-22 | [Revocation evidence for fixed paths](docs/progress.md#revocation-evidence-for-fixed-paths) checks historical issuer refusals and restricts synthetic review reuse (M4, F03, S03–S04). No update feed or production change. |
| 0.77-audit-review.1 | 2026-12-22 | M4, A03, F03, S04 [Dependency self-audit](docs/progress.md#dependency-self-audit) maps published review limits and local risks to the locked inputs. No gate change. |
| 0.77-rgb-calc.1 | 2026-12-22 | [Calculated RGB channels](docs/progress.md#calculated-rgb-channels) cover typed math and font-dependent signs in offline color and alpha (M6, X1, R05–R06, R08, S03, V01–V02). |
| 0.77-list-flow.1 | 2026-12-22 | [Block flow list items](docs/progress.md#block-flow-list-items) add outside markers, scoped numbering and 11 display spellings (M6, X1, R04–R09, S03, V01–V04). Paint checkpoint open. |
| 0.77-offline-trust.1 | 2026-12-22 | M4, F03, S04 [Offline Apple trust study](docs/progress.md#offline-apple-trust-study) checks historical path, revocation and CT observations after webpki. No gate change. |
| 0.77-preserve-wrap.1 | 2026-12-22 | [Wrapping preserved spaces](docs/progress.md#wrapping-preserved-spaces) in styled fixtures with inherited pre-wrap, tab stops and five pinned calls (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.76 | 2026-12-22 | [Combined ownership and evidence checks](docs/progress.md#combined-ownership-and-evidence-checks) repeat Apple inputs, broker admission and the partial paint check after normal-flow and paint changes (M4, M6, F03, S01–S04, R05–R09). |
| 0.76-fresh-hop.1 | 2026-12-22 | M4, F02–F03, N02 [Redirect admission](docs/progress.md#redirect-admission) exercises a controlled redirect into the dormant public driver with no second GET. |
| 0.76-signed-evidence.2 | 2026-12-22 | [Arm64 artifact record](docs/progress.md#arm64-artifact-record) reports the observed executable and guest digests from a cold local build (M4, A03, S04). |
| 0.76-signed-evidence.1 | 2026-12-22 | [Signed artifact observations](docs/progress.md#signed-artifact-observations) associate the five local executables with a checked source tree and embedded module (M4, A03, S01–S04). |
| 0.76-owned-launch.1 | 2026-12-22 | [Suspended child study](docs/progress.md#suspended-child-study) tests dynamic validation and sole wait ownership on local fixtures (M4, A03, S01–S04). No gate change. |
| 0.76-status-veto.1 | 2026-12-22 | M4, F03, S04 [Public certificate admission](docs/progress.md#public-certificate-admission) refuses a valid path and name without authenticated status. No activation. |
| 0.76-broker-reap.1 | 2026-12-22 | [Broker terminal usage](docs/progress.md#broker-terminal-usage) checks per-child accounting and forced Stop in the Rust owner (M4, A03, N01–N02, S02–S03). No gate change. |
| 0.76-display-contents.1 | 2026-12-22 | [Boxless normal flow](docs/progress.md#boxless-normal-flow) for offline styled fixtures and two pinned display calls (M6, X1, R04–R09, S03, V01–V02). |
| 0.76-paint-work.1 | 2026-12-22 | [Retained paint work](docs/progress.md#retained-paint-work) profiles CPU replay with exact scene and frame comparisons (M6, R08–R09, S03, V01–V04). No gate change. |
| 0.76-apple-inputs.1 | 2026-12-22 | M4, A03, F03, S04 [Apple compiler inputs](docs/progress.md#apple-compiler-inputs) track the offline release libraries separately from the signed fixture. No gate change. |
| 0.75 | 2026-12-22 | [Pre-line guest calibration](docs/progress.md#pre-line-guest-calibration) requires the same two distinct partial surfaces on the combined renderer (R06, R08–R09, S03). |
| 0.75-signed-access.1 | 2026-12-22 | [Development-signed access checks](docs/progress.md#development-signed-access-checks) combine the five-role fixture with a bound Raster launch (A03, S01–S03). |
| 0.75-issuer-seven.1 | 2026-12-22 | M4, F03, S04 [DHL issuer archive](docs/progress.md#dhl-issuer-archive) matches the ninth missing DER and checks its historical CA path offline. Six gaps remain. No trust or gate change. |
| 0.75-bound-raster.1 | 2026-12-22 | [Bound Raster service](docs/progress.md#bound-raster-service) adds an opt-in v4 owner for M4, A03, B13, N01–N02 and S01–S04. No gate change. |
| 0.75-composition-access.1 | 2026-12-22 | [Composed access checks](docs/progress.md#composed-access-checks) for all five test roles and both signed service connections (M4, A03, S01–S02). |
| 0.75-text-breaks.1 | 2026-12-22 | [Preserved line breaks](docs/progress.md#preserved-line-breaks) in wrapping, collapsed text and three shorthand aliases. All six allocation workloads match. Partial paint remains open (M6, X1, R05–R06, R08–R09, S03, V01–V04). |
| 0.75-bound-broker.1 | 2026-12-22 | [Bound broker study](docs/progress.md#bound-broker-study) checks a separate XPC owner and the limits of SIGTERM (M4, A03, S01–S04). No gate change. |
| 0.74.1 | 2026-12-22 | [Cross-platform controls](docs/progress.md#cross-platform-controls) replay retained Apple measurements in the source suite (V03–V04, S03). |
| 0.74 | 2026-12-22 | [Combined guest controls](docs/progress.md#combined-guest-controls) check RGB policy and partial paint after the whitespace and color changes (R05–R09, S02–S03, X1). |
| 0.74-nowrap.1 | 2026-12-22 | [Collapsed text without wrapping](docs/progress.md#collapsed-text-without-wrapping) adds nowrap and both collapse aliases in styled fixture flow (M6, X1, R05–R06, R08–R09, S03, V01–V02). |
| 0.74-issuer-review.1 | 2026-12-22 | M4, F03, S04 [Recovered issuer certificates](docs/progress.md#recovered-issuer-certificates) match eight of 15 missing DER fingerprints, including the unexpired Bayerische CA. No trust or gate change. |
| 0.74-modern-rgb.1 | 2026-12-22 | [Modern RGB literals](docs/progress.md#modern-rgb-literals) and offline color declaration, computed value and pixel checks (M6, X1, R05–R06, R08, V01–V02). |
| 0.73 | 2026-12-22 | [Target verification controls](docs/progress.md#target-verification-controls) require two in-progress paint samples and a confirmed signing refusal on the target (A03, B13, S01–S03). |
| 0.74-apple.1 | 2026-12-22 | M6, V03–V04 [Apple Silicon workloads](docs/progress.md#apple-silicon-workloads) repeat native frame, retained viewport and allocation measurements on the target. |
| 0.73-space-flow.1 | 2026-12-22 | [White-space aliases](docs/progress.md#white-space-aliases) cover six equivalent normal and preformatted spellings (M6, X1, R05–R06, V01–V02). |
| 0.73-wpt-spacing.1 | 2026-12-22 | [Offline white-space vectors](docs/progress.md#offline-white-space-vectors) check declaration acceptance and computed whitespace for 72 pinned calls (M6, X1, V01–V02, R05–R06). No runtime or gate change. |
| 0.73-layout-storage.1 | 2026-12-22 | M6, R06, R08–R09, S03, V01–V04 [Block layout storage](docs/progress.md#block-layout-storage) reduces layout calls and requested bytes in [all six retained workloads](benchmarks/README.md#block-layout-storage) with identical scene and frame output. No API, rendering contract or gate change. |
| 0.73-ct-reference.1 | 2026-12-22 | M4, F03, S04 [Historical CT reference](docs/progress.md#historical-ct-reference) checks embedded signatures independently of the counts model. No gate change. |
| 0.72 | 2026-12-22 | M5, J02, S03 [Classify terminal failures](docs/progress.md#classify-terminal-failures) checks the task deadline before walking the failed VM heap. |
| 0.71 | 2026-12-22 | M6, R05–R06, V01–V04, X1 [Flow and container integration](docs/progress.md#flow-and-container-integration) checks how the computed display type affects the width used for line height. |
| 0.71-issuer-status.1 | 2026-12-22 | M4, F03, S03–S04 [Synthetic issuer status](docs/progress.md#synthetic-issuer-status) checks complete offline CRL coverage and freshness on one fixture path. No gate change. |
| 0.71-ct.1 | 2026-12-22 | [Embedded CT policy model](docs/progress.md#embedded-ct-policy-model) exercises synthetic counts and the limits of webpki metadata (M4, F03, S04). No trust or gate change. |
| 0.71-viewport-alloc.1 | 2026-12-22 | [Viewport allocation requests](docs/progress.md#viewport-allocation-requests) match across [two Linux captures](benchmarks/README.md#allocation-results-at-55a7df0) of six offline fixtures (M6, V03–V04). |
| 0.71-viewport.2 | 2026-12-22 | [Linux viewport observations](docs/progress.md#linux-viewport-observations) retain both 100-sample runs on a shared host (M6, V03–V04). |
| 0.71-viewport.1 | 2026-12-22 | [Retained viewport costs](docs/progress.md#retained-viewport-costs) measure scroll paint and width changes separately on offline fixtures (M6, V03–V04). |
| 0.71-display-flow.1 | 2026-12-22 | [Normal flow display aliases](docs/progress.md#normal-flow-display-aliases) resolve five spellings to existing block and inline layout (M6, X1, V01–V02, R05–R06). |
| 0.71-wpt-expand.1 | 2026-12-22 | [Offline display vectors](docs/progress.md#offline-display-vectors) track declaration acceptance, computed display and skipped position and float cases at the existing WPT pin (M6, X1, V01–V02, R05–R06). No runtime or gate change. |
| 0.71-audit-evidence.1 | 2026-12-22 | M4, A03, F03, S04 [Unpacked dependency evidence](docs/progress.md#unpacked-dependency-evidence) compares registry sources with locked archives and distinguishes Linux compiler inputs from Apple target assumptions. No gate change. |
| 0.71-line-sign.1 | 2026-12-22 | [Container units in line height](docs/progress.md#container-units-in-line-height) for offline M6, X1, V01–V02, R05–R06. |
| 0.70 | 2026-12-22 | M4 and M6 [Combined offline checks](docs/progress.md#combined-offline-checks) verify certificate fixtures, signer controls and measured stage summaries (F03, S01–S04, V03, X1). |
| 0.70-query-history.1 | 2026-12-22 | M4, B06–B09, F02, P01 [Navigation without query replay](docs/progress.md#navigation-without-query-replay) keeps query-bearing addresses out of Back and Forward stacks. |
| 0.70-reply-owner.1 | 2026-12-22 | M4, A03, S02–S03 [Broker reply ownership](docs/progress.md#broker-reply-ownership) checks active receipt ownership before accepting a reply pipe. |
| 0.69-launch-binding.1 | 2026-12-22 | [Launch binding check](docs/progress.md#launch-binding-check) for synthetic helpers (M4, A03, S01–S04). No gate change. |
| 0.69-audit-scope.1 | 2026-12-22 | [Audit coverage](docs/progress.md#audit-coverage) of the M4 candidate libraries and signed fixture build (A03, F03, S04). Public use remains blocked. |
| 0.69-cert-status.1 | 2026-12-22 | [Offline certificate exclusions](docs/progress.md#offline-certificate-exclusions) for verified paths and CT policy review (M4, F03, S04). No clock or gate change. |
| 0.70-native.1 | 2026-12-22 | M6, V03 [Native baseline replay](docs/progress.md#native-baseline-replay) records six offline workloads and independently checks their timing summaries. |
| 0.70-composed-pins.1 | 2026-12-22 | M4, A03, S01–S03 [Composed caller checks](docs/progress.md#composed-caller-checks) isolate signer refusal at each service with the other path intact. |
| 0.70-broker-freshness.1 | 2026-12-22 | [Broker receipt freshness](docs/progress.md#broker-receipt-freshness) before URL and body copies in the Rust session (M4, A03, N01–N02, S02–S03). No gate change. |
| 0.70-isolation-matrix.1 | 2026-12-22 | [Five-role isolation review](docs/progress.md#five-role-isolation-review) separates signed composition evidence from reader and probe results and checks offline build boundaries (M4, A03, F02, S01–S03). No gate change. |
| 0.70-line-calc.1 | 2026-12-22 | [Calculated line height](docs/progress.md#calculated-line-height) adds bounded length and percentage sums to fixture styles (M6, X1, V01–V02, R05–R06). |
| 0.70-wpt-fonts.1 | 2026-12-22 | [Offline line height vectors](docs/progress.md#offline-line-height-vectors) track declaration acceptance and pixel results across the pinned WPT files (M6, X1, V01–V02, R05–R06). No engine or gate change. |
| 0.69 | 2026-12-22 | [Isolated heap measurements](docs/progress.md#isolated-heap-measurements) separate the allocator limit from full cycle scans in the fixed probes (J02, S03). |
| 0.68-trial-review.1 | 2026-12-22 | [Independent pre-trial review](docs/progress.md#independent-pre-trial-review) of address exclusions, trust and candidate dependencies (M4, F02–F03, S04). No clock, policy or gate change. |
| 0.68 | 2026-12-22 | [Signed page composition](docs/progress.md#signed-page-composition) runs one session through both controlled services (M4, A03, N01–N02, S02–S03). |
| 0.67 | 2026-12-22 | [Controlled 64 KiB path](docs/progress.md#controlled-64-kib-path) unifies wire 3 and v4 page limits (F03, S03). |
| 0.66 | 2026-12-22 | [Resolver roadmap](docs/progress.md#resolver-roadmap) keeps system DNS for M4 and adds an optional in-house resolver to M6 (F02, X2). |
| 0.65-session-v4.1 | 2026-12-22 | M4, A03, F04, N01–N02, R05, R08–R09, S02–S03 [Session page packets](docs/progress.md#session-page-packets) bind document policy, title and bands to v4 operations. |
| 0.65 | 2026-12-22 | [Page limit alignment](docs/progress.md#page-limit-alignment) between the broker and renderer (F03–F04, S03). |
| 0.63-sidecar.1 | 2026-12-22 | [Attended desktop checks](docs/progress.md#attended-desktop-checks) separate a real screen move from a change of scale (B01–B05, B10–B12). |
| 0.64 | 2026-12-22 | [Local development identity](docs/progress.md#local-development-identity) verifies caller signing on the sealed renderer (A03, S01–S04). |
| 0.63 | 2026-12-22 | [Guard the desktop clipboard](docs/progress.md#guard-the-desktop-clipboard) before access and preserve intervening changes (B04–B05, P01). |
| 0.62 | 2026-12-22 | Enforce the [whole script stack ceiling](docs/progress.md#script-stack-ceiling) and integrate [app access checks](docs/progress.md#desktop-shell-evidence) (M2, M5, J01–J03, B01–B05, S01–S03). |
| 0.58-desktop.1 | 2026-12-22 | M2, A02, B01–B05, B10–B12, S01–S02 [Desktop shell evidence](docs/progress.md#desktop-shell-evidence) closes S1 host and names controls for assistive clients. Visible checks remain open. |
| 0.58-script-evidence.1 | 2026-12-22 | M5, J01–J03, S02–S03 [Script session evidence](docs/progress.md#script-session-evidence) closes J1–J3 on the signed worker. S1–S3 keep M5 open. |
| 0.61 | 2026-12-22 | Integrate the portable [page session](docs/decisions/095-page-session.md) (M4, A01–A03, B06–B09, N01–N05). The reader does not link it. |
| 0.58-session.1 | 2026-12-22 | M4, A01–A03, B06–B09, F02–F03, N01–N05, S01–S03 [Page session](docs/progress.md#page-session) orders one tab's work over controlled services. No reader or gate change. |
| 0.61-broker-service.1 | 2026-12-22 | M4, A03, F01–F04, N01–N05, S01–S03 [Broker service](docs/progress.md#broker-service) gains the public pipe contract, shared budgets, static response checks and a controlled packaged service. Not activated and no gate change. |
| 0.60 | 2026-12-22 | Integrate the unshipped [network child](docs/decisions/093-live-broker.md) with caller-bound broker delivery (F01–F04, N01–N05, S01–S04). No gate change. |
| 0.59 | 2026-12-22 | Integrate [signed broker Stop](docs/decisions/090-broker-lease.md) with the page path contracts (A03, F03, N01–N02, S02–S03). |
| 0.56-broker-lease.1 | 2026-12-22 | [Signed broker Stop](docs/progress.md#signed-broker-stop) binds controlled XPC delivery and cleanup to the caller. Both signed studies passed (M4, A03, F03, N01–N02, S02–S03). |
| 0.62-launch-pages.1 | 2026-12-22 | [Offline page launcher](docs/progress.md#offline-page-launcher) for M4, A03, B13, N01–N02 and S01–S03. No gate change. |
| 0.58-packets.4 | 2026-12-22 | M4, A03, R05–R09, V03, S03 [Interpreted page costs](docs/progress.md#interpreted-page-costs) under existing budgets. |
| 0.58-packets.3 | 2026-12-22 | M4, A03, N01–N02, S02–S03 [App reply validation](docs/progress.md#app-reply-validation) through Pages.h. |
| 0.58-packets.2 | 2026-12-22 | M4, F04, A03, R05, S02–S03 [Inline style restrictions](docs/progress.md#inline-style-restrictions) in v4 only. |
| 0.58-packets.1 | 2026-12-22 | M4, A03, R08–R09, N01–N02, S01–S03 [General page packets](docs/progress.md#general-page-packets) define v4 windows, titles and the launcher contract. No gate change. |
| 0.58 | 2026-12-22 | [Page path contracts](docs/progress.md#page-path-contracts) join both services to a tab (M4, A03, B06–B09, S01–S03). No gate change. |
| 0.58-live-broker.1 | 2026-12-22 | M4, F01–F04, N01–N05, S01–S04 [Network child](docs/progress.md#network-child) with sockets, system lookup, public intent, a clock window and a stop on a closed Darwin pipe. Not activated and no gate change. |
| 0.56-compact-edges.1 | 2026-12-22 | M6, R05–R06, V01–V03, S03 [Compact computed edges](docs/progress.md#compact-computed-edges) compare owned style storage on synthetic pages. No CSS or gate change. |
| 0.57 | 2026-12-22 | [Packaged recovery](docs/progress.md#packaged-recovery) after active stop on the same service (A03, B13, N01–N02). |
| 0.56 | 2026-12-22 | [Interrupted launcher pipes](docs/progress.md#interrupted-launcher-pipes) exercise caller loss during reads and writes (A03, B13, S02–S03). |
| 0.55-style-memory.1 | 2026-12-22 | M6, V03, S03 [Calculated style memory](docs/progress.md#calculated-style-memory) on paired offline builds. No gate change. |
| 0.55 | 2026-12-22 | [Active packaged stop](docs/progress.md#active-packaged-stop) under one client deadline (A03, B13, S02–S03). |
| 0.54-broker-stop.1 | 2026-12-22 | M4, A03, F03, N01–N02, S02–S03 [Controlled broker stop](docs/progress.md#controlled-broker-stop) covers blocked pipes, exit status and slot ownership. |
| 0.54 | 2026-12-22 | [Signed renderer tab delivery](docs/progress.md#signed-renderer-tab-delivery) covers committed, stopped and refused packaged reads (B5, N01–N02, S02). |
| 0.53-launch-review.1 | 2026-12-22 | M4, A03, S01–S04 [Signed launch review](docs/progress.md#signed-launch-review) of caller identity, child execution and cancellation. No gate change. |
| 0.53-mdn-interaction.1 | 2026-12-22 | M5, J01–J02, R03, R05, R08, S04 [MDN event delegation](docs/progress.md#mdn-event-delegation) in the compiled worker. |
| 0.53-calc-edges.1 | 2026-12-22 | M6, X1, V01–V02, R05–R06 [Calculated box edges](docs/progress.md#calculated-box-edges) in computed styles and normal flow. |
| 0.53 | 2026-12-22 | [Packaged renderer](docs/progress.md#packaged-renderer) checks a signed offline build with the ordinary interpreter (A03, S01–S03). |
| 0.52-broker-stdio.1 | 2026-12-22 | M4, A03, S01–S03 [Controlled broker descriptors](docs/progress.md#controlled-broker-descriptors) at child launch. |
| 0.52-offline-pages.1 | 2026-12-22 | M5, J01–J02, R03, S04 [Offline MDN page](docs/progress.md#offline-mdn-page) in the compiled worker suite. |
| 0.52-more-standards.1 | 2026-12-22 | [Offline margin and padding vectors](docs/progress.md#offline-margin-and-padding-vectors) for M6, X1, V01–V02 and R05–R06. |
| 0.52 | 2026-12-22 | [Script task costs](docs/progress.md#script-task-costs) for equal-deadline timers and form values under the existing J02–J03 limits. |
| 0.51 | 2026-12-22 | [Partial resource delivery](docs/progress.md#partial-resource-delivery) after matched broker failures (N3, F03–F04, S02). |
| 0.50 | 2026-12-22 | [Budget failures in broker replies](docs/progress.md#budget-failures-in-broker-replies) for N3, F03 and S03. |
| 0.49-recheck-hops.1 | 2026-12-22 | M4, N2, F01–F03, N03–N05 [Redirect peer checks](docs/progress.md#redirect-peer-checks) across controlled broker pipes. |
| 0.49 | 2026-12-22 | [Signed scene stability](docs/progress.md#signed-scene-stability) while the toolbar changes height. |
| 0.48 | 2026-12-22 | [Reader quick start](docs/progress.md#reader-quick-start) with history controls and build requirements. |
| 0.47 | 2026-12-22 | [Trusted retry controls](docs/progress.md#trusted-retry-controls) show the failed fixture separately. |
| 0.46 | 2026-12-22 | [Failed reads](docs/progress.md#failed-reads) preserve the eligible history movement for a manual retry. |
| 0.45-load-pressure.1 | 2026-12-22 | M4, A03, S03, V03 [Concurrent signed pages](docs/progress.md#concurrent-signed-pages) with fixed offline workers. |
| 0.45-history-removal.1 | 2026-12-22 | M2, B03, B10, D01, P04 [Remove one history entry](docs/progress.md#remove-one-history-entry) across a shared Library. |
| 0.45 | 2026-12-22 | [Host and display review](docs/progress.md#host-and-display-review) on the development Mac. |
| 0.44 | 2026-12-22 | [Directory lock lifetime](docs/progress.md#directory-lock-lifetime) during concurrent launches. |
| 0.43 | 2026-12-22 | [Recovery layout boundary](docs/progress.md#recovery-layout-boundary) before releasing stale callbacks. |
| 0.42-actions-shell.1 | 2026-12-22 | M2, B3–B4, D01, S01 [Reader action controls](docs/progress.md#reader-action-controls) in unordered test windows. |
| 0.42-tab-recovery.1 | 2026-12-22 | M2, B5, B13, A01–A03, N01–N02 [signed tab recovery](docs/progress.md#signed-tab-recovery) on fixed isolated rasters. |
| 0.42 | 2026-12-22 | [Reopen shortcuts after clear](docs/progress.md#reopen-shortcuts-after-clear) in two ordinary windows. |
| 0.41 | 2026-12-22 | [Provisional addresses](docs/progress.md#provisional-addresses) shown separately from the committed page and draft. |
| 0.40 | 2026-12-22 | [Clear recently closed tabs](docs/progress.md#clear-recently-closed-tabs) with the owning Library history. |
| 0.39-shell-gates.1 | 2026-12-22 | M2 [shell evidence review](docs/progress.md#shell-evidence-review) for B1–B5, P1–P2 and S1 host. No gate change. |
| 0.39 | 2026-12-22 | [QuickJS timing](docs/progress.md#quickjs-timing) in development and test builds. |
| 0.38 | 2026-12-22 | [Native address boundaries](docs/progress.md#native-address-boundaries) for typed hosts and fixture paths. |
| 0.37 | 2026-12-22 | [Signed delivery checkpoint](docs/progress.md#signed-delivery-checkpoint) and linked component evidence. |
| 0.36 | 2026-12-22 | [Broker child checks](docs/progress.md#broker-child-checks) cover the exact signed tool before dispatch. |
| 0.35-entry-policy.1 | 2026-12-22 | M2, B06–B09, N03–N05 [offline address classification](docs/progress.md#offline-address-classification) with fixture-only reader dispatch. |
| 0.35-cancel-frame.1 | 2026-12-22 | M4, A03, B13, R08–R09, S03 [disposable paint cancellation](docs/progress.md#disposable-paint-cancellation) and explicit recovery on the signed test route. |
| 0.35 | 2026-12-22 | [Static document admission](docs/progress.md#static-document-admission) before discovery and rasterization. |
| 0.34 | 2026-12-22 | [Integrity metadata](docs/progress.md#integrity-metadata) on linked sheets blocks unverified use. |
| 0.33 | 2026-12-22 | [Blocked ports](docs/progress.md#blocked-ports) before broker admission. |
| 0.32-response-review.1 | 2026-12-22 | M4, F02–F04, R01 [static response review](docs/progress.md#static-response-review) covers redirect metadata, text encoding and remaining policy gaps. |
| 0.32-resource-envelope.1 | 2026-12-22 | M4, A03, S03, V03 [signed page resources](docs/progress.md#signed-page-resources) for the controlled two-service path. |
| 0.32 and earlier | 2026-12-22 | [Revision history](docs/contracts/revisions.md) |

## Component guides

These linked contracts are part of this specification. Update them with
the matching requirement and record each revision above.

- [Shell, records and privacy](docs/contracts/shell.md)
- [Rendering and fixture formats](docs/contracts/rendering.md)
- [Renderer isolation and IPC](docs/contracts/isolation.md)
- [Static resource delivery](docs/contracts/transport.md)
- [Script experiments](docs/contracts/scripting.md)
- [Compatibility and performance](docs/contracts/evidence.md)
- [Revisions through 0.32](docs/contracts/revisions.md)
