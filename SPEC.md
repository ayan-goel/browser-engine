# Browser Engine specification

**Revision 0.5 · 2026-12-21 · M1 verified · M2 partially verified**

This is the project’s source of truth for scope, behavior, architecture and acceptance.
It describes the intended system. The owner has authorized incremental implementation. [Progress](docs/progress.md) records verified work.
[Decisions](docs/decisions/README.md) preserve the reasons behind the current design.

[Goals](#goals) · [Milestones](#milestones) · [Browser behavior](#browser-behavior) ·
[Navigation](#navigation) · [Architecture](#architecture) · [Rendering](#rendering) ·
[Networking](#networking) · [Scripting](#scripting) · [Data](#data) ·
[Security](#security) · [Verification](#verification) · [Development](#development) ·
[Open questions](#open-questions) · [M1 implementation](#m1-implementation-contract) ·
[M2 implementation](#m2-implementation-contract) · [Implementation plan](#implementation-plan) · [Revision record](#revision-record)

## Goals

The first user is a developer on an Apple Silicon Mac who wants to browse documentation,
read articles and use web apps in a browser they control. The engineering goal is to
understand and improve how a document becomes an interactive frame.

| ID | Outcome | Evidence of success |
| --- | --- | --- |
| G1 | Own the rendering pipeline. | A custom tab renders the reference site with WebKit disabled, from input bytes through hit testing. |
| G2 | Make daily work possible early. | A WebKit session passes the daily workflow suite, survives restart and recovers from a lost content process. |
| G3 | Make the two engines distinguishable. | A user can identify the engine, explain which data it can access and reopen an eligible page without replaying a submission. |
| G4 | Make correctness and speed inspectable. | Each engine milestone has reproducible fixtures, structural outputs and costs attributable to individual stages. |

**Scope.** Build the desktop shell, navigation policy, resource scheduler, HTML and CSS
parsers, document model, style resolution, layout, display list, input handling and web
API bindings. Reuse platform controls, graphics primitives, text shaping, maintained
protocol and TLS libraries, media decoders and an embedded JavaScript runtime.
WebKit provides a separate whole-page compatibility path. It must never supply hidden
layout results, scripting or pixels to a custom document.

**Outside the first release.** Other operating systems, a new JavaScript VM or JIT,
browser extensions, cloud sync, password management, DRM guarantees, developer tools
parity and full web standards compliance. No telemetry, remote account or hosted
backend is required. No promise of compatibility with a specific login provider.

## Milestones

These are verification gates, not calendar estimates. A milestone passes only after
its dependencies pass and the linked [acceptance cases](docs/verification.md) have
recorded evidence. Partial support stays labeled partial. M1 passed on the recorded Mac. M2 has a working development build. Remaining
[acceptance gaps](docs/progress.md#remaining-m2-checks) keep it open. M3 is underway in parallel with M2. M4–M6 are unstarted.

| Gate | Depends on | Required result | Cases |
| --- | --- | --- | --- |
| M0 · Design | — | Source of truth, history, workflow and readable entry point. Documentation only. | D0 |
| M1 · Offline reader | Owner go-ahead and M0 | Open a bundled two-page site, render text, follow a link, resize, scroll and go back using the custom pipeline. | R1, R2 |
| M2 · Everyday shell | M1 | Browse in WebKit with tabs, safe navigation, separate private windows, persistent state, downloads, permissions and recovery. | B1–B6, P1, P2, S1 (host checks) |
| M3 · Styled documents | M1 | Render the declared CSS subset, images and deterministic fixture resources. Compare against WebKit in a controlled test harness. | R3–R6, N1 |
| M4 · Isolated reading | M2 and M3 | Permit explicitly selected public HTTPS documents only after the static-content security review. | N2, N3, S1–S3 |
| M5 · Interactive fixtures | M3 | Run bounded JavaScript and form interactions in an isolated offline test environment. Public custom scripting remains disabled. | J1–J3, S1 |
| M6 · Expanded compatibility | M4 and M5 | Graduate individual features with tests and a new security review before allowing any scripted public browsing. | X1, X2 and all applicable regressions |

**First usable build.** M2 is the target for personal use on the WebKit path. M3 may
proceed independently of M2 after M1. M5 does not unlock live scripts. A passed
functional suite alone cannot authorize wider network or script access.

## Browser behavior

### Window and tabs

- **B01** Launch into a normal window with a local new-tab page unless session restore
  is enabled. Provide tab strip, back, forward, reload/stop, address field, visible
  engine label and page area. Browser controls live outside the page surface.
- **B02** Each tab owns an independent navigation state, active document, viewport,
  focus, zoom and scroll position. A background tab cannot focus the address bar,
  replace the selected title or steal input. Show plain-text titles and a safe
  fallback host label. Cap title display without modifying the stored URL.
- **B03** Support ⌘T new tab, ⌘W close, ⇧⌘T reopen, ⌘L address, ⌘R reload, Esc stop,
  ⌘[ and ⌘] history, ⌘F find, ⌘D bookmark, ⌘+ and ⌘− zoom, ⌘0 reset, ⌘N window
  and ⇧⌘N private window. Closing the last tab closes that window. Reopen only
  eligible normal tabs in the same profile. Never reopen discarded private state.
- **B04** Support keyboard-only navigation, visible focus, accessible names, native
  text editing, copy, paste and selection. Expose the WebKit accessibility tree.
  Provide ordered accessible text and link actions in the custom reader before M4.
  Browser shortcuts take priority over untrusted page handlers.
- **B05** Find highlights matches within the current document, wraps in both directions
  and clears on navigation. Zoom is per tab and survives resize. Resizing reflows
  content at the new CSS viewport. Respect display scale changes independently.

### Address and navigation controls

- **B06** Keep the editing buffer separate from the committed URL. On Enter trim outer
  whitespace, parse explicit supported URLs, infer HTTPS for a bare host and encode
  other text as a query for the configured search provider. Reject malformed explicit
  URLs, embedded credentials and forbidden schemes locally. Never submit rejected URLs
  to search. No keystroke requests or remote suggestions. Without a configured provider
  offer setup. Offline reader mode never searches the web.
- **B07** Display the committed destination after redirects. Preserve an in-progress
  user edit during asynchronous updates. Esc while editing restores the committed URL.
  Show pending destinations distinctly. Keep the host readable when shortening a URL.
  Use the serialized ASCII hostname when safe Unicode presentation is uncertain.
- **B08** History records successful top-level commits. Back/forward traverses without
  duplicating entries. A new navigation after Back drops the forward branch on commit.
  Same-document fragment changes scroll to the target without refetching. Reload
  replaces the current entry. Do not silently resubmit a form.
- **B09** Show failures as trusted browser UI with a reason, safe destination and
  available actions. Preserve Back and allow retry of eligible reads. A certificate
  failure has no bypass. A failed load must never pair old content with a new trusted
  origin indicator.

### Everyday workflows

- **B10** Bookmarks persist title and URL, allow rename, search and removal. History
  is searchable by title and host, with per-item deletion and clear-all. Show recent
  downloads with progress, cancel, failure, completion and reveal-in-Finder actions.
- **B11** Downloads require user intent and a confirmed destination. Sanitize suggested
  filenames, resolve collisions through the save panel, preserve platform quarantine
  protections, remove abandoned partial files and never auto-open a download.
  Uploads require an explicit file chooser scoped to selected files.
- **B12** Attribute permission requests to the requesting origin and capability.
  Deny unknown, background or unsupported requests. Require an explicit choice for
  supported prompts. Default to one-time grants. Revoke on navigation or tab closure.
  Block unsolicited pop-ups. Open allowed user-initiated new windows in the same
  privacy context with a visible destination. Confirm external-app handoffs.
- **B13** Stop cancels pending work. Losing a renderer shows a reload action in the
  affected tab while other tabs remain usable. After an unclean exit, offer a review
  of restorable tabs before making requests. Do not repeatedly reload a crashing page.

## Navigation

### Ownership and lifecycle

**N01.** The shell assigns stable window and tab IDs and a monotonically increasing
navigation generation per tab. Each load has a request ID. A committed document has
a separate identity that survives fragment changes. Carry identities across callbacks,
resource responses and frames. A closed tab ID must never be recycled within a session.

| Transition | Condition | Effect |
| --- | --- | --- |
| Idle or showing → provisional | User or allowed page initiates a load | Validate policy, choose engine, issue generation, retain previous committed state. |
| Provisional → provisional | Redirect | Validate target and limits again, preserve generation, update pending destination. |
| Provisional → committed | Active engine accepts a document | Bind final URL, origin, document and history atomically. Retire prior document resources. |
| Committed → showing | First presentable frame | Replace placeholder, publish title and accept document input. Track outstanding resources separately. |
| Loading → stopped or failed | Cancel, timeout, policy denial or transport failure | Invalidate pending work. Retain the previous commit before commit, or label partial content after commit. |
| Any → closed | Tab closes | Revoke grants, cancel outstanding work, detach callbacks and release engine state. |

**N02.** A later navigation supersedes earlier provisional work. Reject stale callbacks
before touching UI, storage, history or a frame. The previous committed page may remain
visible until replacement. Validate its messages against its own document identity.
An HTTP error document is a response with a status, distinct from a transport failure.
The WebKit adapter maps native lifecycle events into these states and uses native
back/forward items for same-engine traversal. The shell does not reconstruct POSTs.

### Engine selection

**N03.** Normal public navigation defaults to WebKit. Accept HTTPS by default.
For explicit HTTP addresses, offer HTTPS first and require a deliberate choice for
insecure HTTP in WebKit. Never downgrade automatically. Bundled reader fixtures use Rust.
Until M4 an attempt to open a public URL in Rust must explain the restriction locally.
After M4 consult an explicit per-origin preference for eligible new top-level reads.
Key by scheme, canonical host and effective port. Never select an engine by inspecting
page content or rewriting a redirect in motion. A tab retains its engine during traversal.

**N04.** “Open in other engine” creates a new tab only after a user action and a
policy check. Permit only eligible top-level GETs with known method and a supported
destination. Show the destination and separate-session warning before sending. Deny
unknown methods, submissions, credentials in URLs, downloads, local documents,
one-time authentication callbacks and unsupported schemes. Treat query strings and
fragments as potentially sensitive. Do not forward them across engines automatically.
For a URL containing either, offer an explicit fresh visit to its origin root instead.

**N05.** Keep the source tab unchanged. Never copy cookies, authorization, referrer,
form data, history objects, script state or storage. The destination starts its own
history in the same privacy mode. An unsupported feature produces an explanation,
never automatic fallback or a second network request. See [ADR 002](docs/decisions/002-engine-selection.md).

## Architecture

### Component contracts

The proposed macOS host uses native AppKit controls, a WebKit view or a custom drawing
surface in the page area, and a Rust core. A thin platform adapter owns native objects
and enforces main-thread affinity. Validate the binding strategy before choosing
packages. See [ADR 001](docs/decisions/001-scope.md) and [ADR 003](docs/decisions/003-rendering.md).

| Owner | Input → output | Boundary |
| --- | --- | --- |
| Shell | User actions and engine events → window and tab state | Sole owner of trusted chrome, prompts, engine choice and session policy. |
| Platform adapter | Shell commands → native controls, surfaces and callbacks | Owns object lifetimes, focus, scale and accessibility. No page policy. |
| WebKit adapter | Validated actions → native navigation and observable events | Uses WebKit networking, website data, scripting and painting as a unit. |
| Custom renderer | Document bytes, resources, input and viewport → scene, semantics and resource requests | Owns one document’s mutable model. Cannot write history or grant itself access. |
| Resource broker | Authorized request → bounded response stream or typed failure | Checks destinations and redirects, budgets and cancellation for the Rust path. |
| Presenter | Validated frame and viewport → displayed surface | Ignores obsolete frames, reports presentation and releases buffers. |
| Profile service | Authorized shell mutations → committed records and restore snapshots | Owns application storage. No raw page access to database handles. |

**A01.** Commands cover navigate, stop, traverse, reload, resize, focus, input, find,
zoom and dispose. Events cover provisional URL, commit, progress, title, first frame
where observable, completion, request for permission, download, failure and exit.
Expose capabilities explicitly. Absence of a WebKit timing signal is unavailable data.
Never synthesize a first-paint timestamp from load completion.

**A02.** Keep mutable DOM, style, layout and script execution on a single document
owner initially. Move blocking I/O and expensive decoding off the UI thread.
Use bounded queues, immutable snapshots and cancellation tokens. Coalesce redundant
resizes and frame requests while preserving input order and navigation boundaries.
A slow consumer must throttle its producer or discard obsolete work.

**A03.** Trusted fixtures can run in process. Before custom public browsing, separate
the shell, broker and sandboxed renderer with typed, versioned messages. Validate
message size, variant, sender authority, IDs, offsets and lengths before allocation.
Use a fresh renderer for each new public document initially. Retire the old one after
commit. Defer shared memory, pooling and a dedicated GPU process until measurement
justifies them. See [ADR 004](docs/decisions/004-isolation.md).

### Directories when implementation begins

These are logical responsibilities. Start with modules and introduce crates only for
real ownership, build or process boundaries. No empty scaffolding is required.

| Planned location | Responsibility |
| --- | --- |
| `crates/browser/` | Entry point, app state, navigation, commands and profiles |
| `crates/platform-macos/` | AppKit integration, WebKit adapter, dialogs and accessibility |
| `crates/engine/` | HTML, DOM, CSS, style, layout, paint, hit testing and scripting modules |
| `crates/resources/` | Fixture loading, network broker, budgets, scheduling and cache policy |
| `crates/protocol/` | Shared value types, process messages and validation when isolation lands |
| `tests/` | Shared fixture data and reference outputs. Executable integration tests live in the owning crate’s tests directory. |
| `benchmarks/` | Corpus descriptions, replay settings and measurement procedures |
| `docs/` | Progress, verification, decisions and future operational guides |

## Rendering

**R01 · Input.** M1 reads only named bundled fixtures through an in-memory resolver.
Decode UTF-8 incrementally, consume an optional byte order mark and replace malformed
sequences consistently across chunk boundaries. Normalize line endings. Return a
visible unsupported-encoding error for explicitly unsupported charsets. Keep raw
response bytes separate from decoded text. Follow the [HTML parsing model](https://html.spec.whatwg.org/multipage/parsing.html)
for the supported subset and document divergences.

**R02 · Parsing.** Separate tokenization from tree construction. Emit start and end
tags, attributes, comments, doctype, text and EOF. Handle quoted and unquoted values,
common character references, void elements, implied document structure and paragraph
closure. Preserve unknown element children. Do not display head, style or script source.
Ensure forward progress on malformed input. Bound token, node, attribute and nesting
growth. Report a resource-limit error instead of recursing without a bound.

**R03 · DOM.** Use document-scoped node handles with generation checks or equivalent
stale-handle protection. Maintain one parent per attached child, reciprocal child
ordering and no cycles. Store element names, attributes and text independently of
geometry. A discarded document invalidates all its handles. Mutations identify
affected style, geometry, paint and accessibility work.

**R04 · Reader.** M1 supports headings, paragraphs, line breaks, links, lists,
emphasis and preformatted text. Provide a readable built-in stylesheet, whitespace
collapse in normal flow, preserved whitespace in preformatted blocks, line wrapping
and vertical scrolling. Resolve relative links against the document URL. Fragment
targets must be reachable by mouse and keyboard. Unrecognized markup must leave
readable text in document order unless it is non-rendered content.

**R05 · Styles.** M3 adds embedded, linked fixture and inline styles. Tokenize CSS
independently. Support type, universal, class, ID and compound selectors, lists,
child and descendant combinators. Apply supported declarations using origin and
importance, inline precedence, specificity and source order. Resolve inheritance,
initial values and relative units into computed styles. Skip invalid declarations
at the proper recovery boundary. An unsupported selector must never broaden a match.
Use the [CSS cascade](https://www.w3.org/TR/css-cascade-5/) as the reference.

**R06 · Declared layout subset.** Support normal-flow block, inline and hidden boxes,
anonymous line containers, content-box width, auto width, explicit and auto height,
margin, border, padding, color, background color, font family, size, weight, line
height, text decoration and whitespace. Handle px, em, rem and percentage widths
against the containing block. Resolve vertical sibling margin collapse for ordinary
in-flow blocks. Test constrained widths, empty blocks, inline fragmentation and long
unbreakable words. Defer floats, complex margin collapse, tables, positioned layout,
Flexbox, Grid and writing modes to separate feature gates. Track differences from
the [visual formatting model](https://www.w3.org/TR/CSS22/visuren.html).

**R07 · Text and images.** Use a maintained shaping library with font fallback,
cluster-aware selection and measured glyph advances. Pin fonts in reference tests.
Keep CSS coordinates fractional until rasterization. For PNG and JPEG fixtures,
reserve declared space, derive missing dimensions from intrinsic ratio, decode
within pixel and memory limits and reflow when dimensions become known. Expose
alternative text when an image fails. Defer downloadable fonts.

**R08 · Paint and input.** Generate an ordered display list of filled rectangles,
borders, glyph runs, images and clips. Start with a CPU rasterizer. Carry scroll
offsets and clip stacks consistently into reverse-order hit testing. Map pointer
coordinates through display scale, zoom and scroll exactly once. A wrapped link
must be clickable on each visible fragment and nowhere in the gap between them.

**R09 · Invalidation.** Keep a full recomputation path as the correctness oracle.
Scrolling changes viewport composition without reparsing. Width changes trigger
reflow. Color-only edits can repaint without changing geometry. Text changes may
affect ancestor sizes and following siblings. Compare incremental changes with full
rebuilds before enabling an optimization. Prefer full invalidation when dependencies
are uncertain. Record frame generation and discard obsolete results.

## Networking

**F01 · Request model.** Use a maintained [URL parser](https://url.spec.whatwg.org/)
and store canonical URL, initiator origin, destination type, document identity,
method, credential mode, policy context and cancellation token. Compute origins
from structured values. Never send fragments over HTTP. Resolve relative references
against a validated base. Reapply policy to base changes and each redirect.

**F02 · Staged access.** Fixture resources resolve deterministically without sockets.
M4 initially admits only user-initiated public HTTPS GET documents, with same-origin
HTTPS stylesheets and supported images. No credentials, cookies, ambient client
certificates, third-party subresources, frames, scripts, forms or downloads on that
path. Disallow local files, custom schemes, loopback, private and link-local addresses.
Validate all resolved addresses and bind the connection to a checked address. Reject
cross-origin redirects in this initial subset. WebKit keeps its own network stack.

**F03 · Delivery.** The broker schedules documents before critical CSS and visible
images, bounds concurrency per origin and globally, and cancels work on supersession.
Use maintained HTTP, TLS and decompression implementations with certificate and hostname
validation. Enforce timeouts, redirect count, compressed and decoded body limits,
image pixels and aggregate per-document memory. Reject unsupported media types.
Show a typed document failure or a localized subresource placeholder. Never retry a
non-idempotent operation automatically.

**F04 · Storage and policy.** Begin with no persistent custom HTTP cache. A later
cache must partition by profile and top-level site, respect method, URL, Vary,
freshness, validation, no-store and private mode per [RFC 9111](https://www.rfc-editor.org/rfc/rfc9111.html).
Honor applicable [Fetch](https://fetch.spec.whatwg.org/), [CSP](https://www.w3.org/TR/CSP3/)
and [mixed content](https://www.w3.org/TR/mixed-content/) restrictions before each load.
Block a resource when its required security policy cannot be enforced. Never rely
on CORS as permission to send an otherwise disallowed request.

## Scripting

**J01.** Evaluate QuickJS as the first embedded runtime for M5. Allocate separate
execution state per fixture document. Expose only reviewed bindings. No native file,
process, arbitrary module or network access. Bound heap, stack, running time, pending
jobs and timer counts. Use runtime interruption and an independent process watchdog.
See the [QuickJS embedding reference](https://bellard.org/quickjs/quickjs.html).

**J02.** Start with classic inline fixture scripts, document lookup by ID, text
content, element creation, append/remove, attribute changes, event listeners,
preventDefault, promises and timers. Keep node wrappers tied to document identity.
Dispatch input with capture, target and bubble phases. Run a task, drain microtasks
within budget, then update dirty rendering state at a rendering opportunity. Cancel
queued callbacks and release roots when the document is destroyed.

**J03.** Test text inputs, submit events, URL-encoded GET and POST and asynchronous
fetch against an in-memory responder only. Record request bodies only in synthetic
assertions. Do not persist submissions or permit cross-engine replay. Modules,
workers, storage APIs, cross-origin fetch and public scripts each need an explicit
scope update, policy design and regression cases before enablement.

## Data

**P01 · Ownership.** Store application records locally under the app’s private
Application Support directory. Use SQLite as the proposed normal-profile store.
Use WebKit's [website data store](https://developer.apple.com/documentation/webkit/wkwebsitedatastore)
for WebKit site data. Do not extract its cookies or copy its database. The custom
reader starts stateless across documents. See [ADR 005](docs/decisions/005-storage.md).

| Record | Minimal fields | Lifetime and recovery |
| --- | --- | --- |
| Visit | ID, sanitized URL, title, commit time, engine | Normal top-level commits only. Remove individually or by range. |
| Bookmark | ID, user-approved URL, title, creation time | Explicit save until deletion. Independent of history. |
| Preference | Profile, setting, value, schema version | Validate values on read. Ignore unsupported future keys safely. |
| Engine rule | Profile, exact origin, engine | Explicit opt-in, removable, subordinate to current security gates. |
| Session | Snapshot version, window/tab order, active index, eligible URL, engine, zoom and scroll | Atomic replace. Restore lazily, recheck policy and clamp geometry. |
| Download | ID, display name, state, time, approved file reference if needed | Normal profile only. Removing a record never deletes the completed file. |

**P02 · Privacy.** Exclude credentials, known sensitive callbacks, form bodies and
secret-bearing URLs from automatic persistence. Strip queries and fragments from
automatic visit records. Skip restoring a URL if redaction would change the requested
resource. Show the exact saved URL when bookmarking. Never store arbitrary page HTML.
Avoid saving page titles for sensitive or redacted entries. Keep diagnostics free of
browsing content, URLs, tokens and local paths by default.

**P03 · Private windows.** Use an isolated nonpersistent WebKit store per private
session, shared only within that session. Keep shell state in memory. Disallow durable
bookmark and rule writes from private windows initially. On final private close,
release stores, revoke grants, cancel transfers and drop reopen records. Inform users
that explicitly saved files remain on disk. No promise of anonymity or OS-wide erasure.

**P04 · Maintenance.** Provide separate clearing controls for history, site data,
download records and preferences. Include matching session and reopen entries when
clearing history, and invalidate pending writes so removed data cannot reappear.
Report partial deletion. Use transactional migrations, validate schema versions and
recover the last valid snapshot after interruption. Preserve unreadable data for
explicit recovery. Never silently overwrite a newer or damaged profile.

## Security

**S01 · Trust model.** Treat page bytes, URLs, images, script, titles, filenames,
persisted records and renderer messages as untrusted. The shell alone draws origin
indicators, owns user gestures, presents permission UI and grants capabilities. A
renderer compromise must not imply authority over files, sockets, other tabs or
profile storage. Keep privileged APIs out of page JavaScript.

**S02 · Isolation gates.** Before personal WebKit use, review app entitlements,
[App Sandbox](https://developer.apple.com/documentation/security/app-sandbox),
[navigation decisions](https://developer.apple.com/documentation/webkit/wknavigationdelegate)
and [UI callbacks](https://developer.apple.com/documentation/webkit/wkuidelegate).
Before M4, demonstrate effective renderer restrictions on the target OS, broker-only
network access, bounded decoders and validated IPC. Before M5, exercise script
termination in an isolated fixture process. If isolation cannot be demonstrated,
keep the affected mode disabled. Process separation alone is insufficient.

**S03 · Resource budgets.** These are proposed initial test values for the custom
path, subject to measurement and a documented revision. They do not configure WebKit.

| Initial ceiling | Rationale and response |
| --- | --- |
| 5 redirects, 10 s to response headers, 30 s overall per fetch | Bound loops and stalled resources. Cancel and surface the failing stage. |
| 8 concurrent requests per document, 16 total | Bound broker pressure. Queue lower-priority work and release slots on cancel. |
| 8 MiB encoded and 16 MiB decoded per resource, 64 MiB total decoded response bodies per document | Limit expansion and resource fan-out. Stop streaming at the first exceeded limit. |
| 16 million pixels per image, 128 MiB live decoded image buffers per document | Check dimensions and arithmetic before allocation. Substitute alternative text. |
| 100,000 nodes, 256 nesting levels, 256 attributes per element, 1 MiB per token | Bound malformed input and traversal costs. End the load with a resource error. |
| 64 MiB script heap, 512 KiB script stack, 100 ms execution per task including microtasks, 1,000 pending timers or jobs per document | Bound fixture execution. Interrupt or terminate the document and keep the shell responsive. |

Measure peak process memory independently of these sublimits. Before public access,
specify and test aggregate process, IPC, CPU and allocation budgets on target hardware.
Validate both sides of each boundary and cancellation cleanup. Never silently relax
a limit to make a fixture pass.

**S04 · Release discipline.** Track dependency provenance, licenses, pinned versions,
security updates and minimum supported OS before distribution. Keep supported OS
and WebKit patches current. Never ship test trust stores, permissive debug entitlements
or an unrestricted bridge. Require signing, notarization, rollback instructions and
a documented vulnerability reporting channel before distributing builds to others.

## Verification

The [verification guide](docs/verification.md) defines case inputs, observable checks
and reporting. Record platform, toolchain, dependency lock, fixture revision, test
command, observed result and unrun checks. Every supported behavior needs positive,
negative and regression coverage appropriate to its risk.

- **V01 · Correctness.** Compare token streams, normalized DOMs, computed styles,
  geometry, display lists, image output and interactions separately. Pin fonts, locale,
  clock, scale and viewport. Treat unexplained visual differences as failures.
- **V02 · Compatibility.** Pin a [Web Platform Tests](https://web-platform-tests.org/)
  revision. Publish the selection, exclusions and counts for pass, failure, timeout,
  crash and skip. A subset result must never be reported as whole-web compatibility.
- **V03 · Performance.** Measure parsing throughput, style and layout time per node,
  first contentful frame, input-to-present, peak memory, retained memory and reflow.
  Compare paired builds on identical fixtures. Establish baselines before adopting
  regression thresholds. No measured performance claims exist at M0.
- **V04 · Readiness.** Block the affected milestone on a reproducible crash, privacy
  leak, policy bypass, silent data loss, stale-document commit or unresolved required
  case. Record deviations explicitly. Retain the last verified narrower mode.

## Development

For staged documentation changes run `git diff --cached --check` after staging
and inspect `git diff --cached --stat`. Resolve relative paths and anchors with exact
case. Review rendered tables, milestone references and all status claims.

Use these commands from the repository root.

| Purpose | Command |
| --- | --- |
| Format check | `cargo fmt --all -- --check` |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Tests | `cargo test --workspace --locked` |
| Release build | `cargo build --workspace --release --locked` |
| Full Rust checks | `make check` |
| Signed WebKit development app | `make browser` |
| Signed browser checks | `make web-test` |
| Optional public HTTPS test in an ephemeral window | `make network-smoke` |
| Open the reader | `make run` |
| Native workflow check | `make native-test` |
| Optimized reader | `make release` |

Rust 1.88 with rustfmt and Clippy, Apple Swift 6.4.2 in Swift 5 language mode
and Command Line Tools were used on arm64 macOS 27.2.1. Cargo builds the Rust
libraries. Make also compiles and links the AppKit executable. A logged-in
graphical session is needed to run native checks.

**Engineering rules.** Follow [AGENTS.md](AGENTS.md). Prefer small cohesive modules,
typed identifiers such as `DocumentId`, descriptive operations such as
`cancel_navigation` and explicit error handling. Keep I/O outside pure transforms.
Document the reason for constraints, state changes and non-obvious tradeoffs.

- **Always** update this spec and [progress](docs/progress.md) in each change set,
  document decisions, test relevant behavior and disclose missing verification.
- **Confirm first** before expanding platform scope,
  changing privacy defaults, adding privileged capabilities or shipping a release.
- **Never** commit secrets or personal browsing data, hide failures, weaken a
  security gate silently or treat a proposed component as already implemented.

## Open questions

| Decision still needed | Current default | Resolve by |
| --- | --- | --- |
| HTTP, TLS, runtime and isolation details | Evaluate Hyper, rustls and Tokio behind the broker. No public custom traffic yet. | Before M4 review |
| JavaScript binding and maintenance policy | Evaluate QuickJS only in isolated fixtures | Before M5 |
| First advanced layout feature and performance budgets | Select from measured compatibility gaps and profiles | Before M6 |

## M1 implementation contract

See [ADR 007](docs/decisions/007-reader.md) for ownership and tradeoffs.
The initial build targets macOS 14 or newer on Apple Silicon. Swift owns AppKit
views, font measurement and drawing. Rust owns HTML, DOM, wrapping, positioned
runs, hit testing, the in-memory resolver and navigation. Use a small C interface
to a Rust static library, with owned JSON snapshots and a synchronous font-width
callback. Coordinates are logical points measured from the top left. Swift never
receives a raw DOM pointer. The reader only resolves two embedded HTML documents
under `fixture://reader/`. Only `index.html` and `guide.html` resolve after URL
normalization and fragment removal.
No filesystem navigation, sockets or WebKit are needed. Failed loads preserve
both history stacks. Same-document fragment moves reuse the existing scene.

## M2 implementation contract

The current development build uses two windows with different capabilities.
WebKit handles live navigation in browser tabs. File → Open Offline Reader
opens a separate Rust reader window. The per-origin engine rules and cross-engine
reopening in N03–N05 remain planned. See [ADR 008](docs/decisions/008-webkit-host.md)
and the [implementation map](docs/implementation.md).

- **B01–B09, N01–N02.** AppKit owns controls and tab selection. Each WebKit
  adapter checks navigation identity and generation. The committed address
  changes at commit. Write an eligible normal visit only after finish, using
  the observed title or a bounded fallback. Keep search disabled until the user
  supplies an HTTPS endpoint. Never send address edits to a provider.
- **B10–B13.** Bookmarks and normal history live in SQLite. Transfers use a
  confirmed destination and temporary staging. Recent download records currently
  last only for the running session. Upload selection is limited to the active
  HTTPS main frame. Camera and microphone access are denied. Process loss
  exposes manual recovery. Actual process termination still needs verification.
- **P01–P04.** Keep normal history until cleared. Session restore is off by
  default. Save eligible HTTPS tabs, order, selection, zoom and sampled scroll
  positions when enabled. Use a shared ephemeral WebKit store for each private
  session. Never put private visits in the normal database.
- **S01–S02.** Use separate signed development and test bundle identifiers.
  Verify container restrictions before any public navigation test. The default
  suite uses synthetic content. Only the explicit network smoke test contacts
  example.com. Passing the automated suite establishes no distribution approval.

## Implementation plan

Verify each row before integrating it. Independent work may proceed once its
listed prerequisites are met. Preserve the [milestone gates](#milestones).

| Work | Prerequisite | Evidence required |
| --- | --- | --- |
| M2 recovery and privacy | M1 | Check WebKit navigation, crash and session transitions with synthetic data. Keep real process loss, file panels, accessibility and daily use separately evidenced in B1–B6, P1–P2 and S1. |
| M3 styles | M1 | R3 computed values from linked, embedded and inline rules. Check invalid declarations and selector lists, inheritance, cascade and relative units. |
| M3 images | M1 | R4 PNG and JPEG decode, intrinsic dimensions, malformed input and S03 budget checks with original fixtures. |
| M3 flow and display | M3 styles and images for integration | R4–R6 at both reference widths. Check boxes, wrapped links, alternative text, zoom, edits and full rebuild comparisons in Rust and AppKit. |
| M3 comparison | M3 flow and display for integration | N1 denied and confirmed synthetic transfers, compare a single pinned fixture through both independent engines. |
| M4 static isolation | M2 and M3 | Demonstrate denied capabilities, message validation, cancellation and broker policy in controlled tests. Require the target Mac security review before live use. |
| M5 offline interaction | M3 | Demonstrate isolated termination before running J1–J3. Keep submissions and fetch inside the in-memory harness. |
| M6 compatibility | M4 and M5 | Pin a measured gap, standards corpus and performance baseline. Run X1–X2 before graduating a feature. Public scripting requires separate approval. |

## M3 implementation contract

**R08–R09, B05.** Reader zoom ranges from 50% to 300% in 10 percentage
point steps. Retain scroll in document CSS pixels and reflow at the logical
window width divided by zoom. AppKit owns display scale. Pointer events arrive
in logical window points, independent of backing scale.

## Revision record

| Revision | Date | Change and evidence |
| --- | --- | --- |
| 0.5a | 2026-12-21 | [Reader zoom](docs/progress.md#reader-zoom) and viewport input. |
| 0.5 | 2026-12-21 | [Resumed work](docs/progress.md#restart-baseline) with a dependency-ordered plan and a fresh Rust baseline. |
| 0.4 | 2026-12-21 | Recorded the [development build and verification results](docs/progress.md#webkit-host), including playback retries, restart and live HTTPS evidence. Further work paused at owner request. |
| 0.3 | 2026-12-21 | R1 and R2 passed. [WebKit host](docs/progress.md#webkit-host) underway. |
| 0.2 | 2026-12-21 | M1 implementation authorized. [Reader evidence](docs/progress.md#offline-reader). |
| 0.1 | 2026-12-21 | Initial design, behavior contracts, stage gates, documentation rules and proposed tests. [M0 record](docs/progress.md#m0-design-baseline). No runtime results. |

Keep the current contract here. Record superseded reasoning in decision records and
older evidence in the progress log. Update this section even when a change affects
only verification, documentation or implementation status.
