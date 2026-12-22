# Implementation map

The [Makefile](../Makefile) packages the same executable used by the
[standalone reader](../crates/platform-macos/main.swift). The app has a new
container identity and [sandbox entitlement](../crates/platform-macos/Bundle/Browser.entitlements).
It has no network or user-selected file entitlement.

1. [Fixture resolution](../crates/browser/src/site.rs) normalizes a reference,
   drops the fragment for lookup and admits only compiled document bytes.
2. [HTML](../crates/engine/src/html) decodes UTF-8, builds tokens and constructs
   a bounded arena. A document generation prevents stale handle reuse.
3. [Layout](../crates/engine/src/layout) measures runs, wraps at soft breaks and
   retains link fragments and anchors. The [display list](../crates/engine/src/layout/display.rs)
   drives both [paint](../crates/engine/src/paint.rs) and reverse hit tests.
4. [Reader](../crates/browser/src/reader.rs) prepares a replacement before
   [history](../crates/browser/src/history.rs) commits. Fragment moves keep
   the document. The [viewport](../crates/browser/src/reader/viewport.rs)
   maps clicks into CSS pixels once and clamps scrolling after reflow.
5. The [bridge](../crates/browser/src/bridge.rs) owns C-compatible text and
   geometry until [Swift](../crates/platform-macos/ReaderBridge.swift) copies
   and releases it. The [view](../crates/platform-macos/ReaderPage.swift)
   presents Rust pixels and invalidates the backing image on scale changes.
   Stale generation numbers cannot address newer frames.
6. The [shell](../crates/platform-macos/ReaderWindow.swift) owns independent
   [tabs](../crates/platform-macos/TabStrip.swift) and attaches the selected
   reader to a clipped viewport. [Menus](../crates/platform-macos/ReaderMenu.swift)
   route actions through the key window. The [address editor](../crates/platform-macos/ReaderAddress.swift)
   hands submitted text to the Rust reader. AppKit window restoration stays off.

7. [Text interaction](../crates/platform-macos/ReaderText.swift) uses a
   [UTF-16 projection](../crates/platform-macos/TextMap.swift) of the Rust
   display list for drag selection, [find](../crates/platform-macos/ReaderFind.swift)
   and [accessible links](../crates/platform-macos/ReaderAccessibility.swift).
   The reader supplies prefix widths for selection boundaries.

See [progress](progress.md) for demonstrated behavior and [the spec](../SPEC.md)
for remaining work.

## Fixture image decoding

[Images](../crates/engine/src/image.rs) owns each document's pixel budget and
stores complete frames. [PNG](../crates/engine/src/image/png.rs) validates
the container and dimensions. [DEFLATE](../crates/inflate/src/lib.rs)
streams into [row reconstruction](../crates/engine/src/image/png/rows.rs).
The [asset table](../crates/browser/src/reader/resources.rs) retains images
across reflow and binds them to the owning document. See
[ADR 010](decisions/010-image-decoding.md) for the ownership and memory costs.

## M3 fixture styles

[CSS](../crates/engine/src/css.rs) collects stylesheets before visiting elements
in parent-first order. The [cascade](../crates/engine/src/css/cascade.rs) sorts
matches by specificity, preserving document order, then applies inline styles
within each importance level. Only the fixture caller supplies linked CSS.
The M1 layout path remains separate. See [ADR 009](decisions/009-styles.md).

Each `Computed` entry contains a display mode, font and line height, whitespace
and underline flags, colors, dimensions and edges. Box percentages stay in CSS
units, so `Length::Percent(50.)` means half the relevant basis. Only layout
can determine that basis. Border widths already account for suppressed sides.
The fixture pass recognizes normal or pre whitespace, underline or none, and
solid or absent borders. It omits per-side colors and font shorthand.

The M3 [GIF decoder](../crates/engine/src/image/gif.rs) parses the screen,
extensions and first image. Its [LZW reader](../crates/engine/src/image/gif/lzw.rs)
streams palette indices into frame order. [Calibration](verification.md#gif-calibration)
covers decoding independently of placement.

The [JPEG decoder](../crates/engine/src/image/jpeg.rs) combines a
[marker and table parser](../crates/engine/src/image/jpeg/header.rs),
[entropy reader](../crates/engine/src/image/jpeg/entropy.rs) and
[integer pixel transform](../crates/engine/src/image/jpeg/transform.rs).
[ADR 015](decisions/015-baseline-jpeg.md) explains its memory bounds
and scan restrictions.

## Offline M4 preparation

The separate [resources crate](../crates/resources/src/lib.rs) parses absolute URLs,
address entry and link references. [Origin](../crates/resources/src/origin.rs)
validates authority and [address policy](../crates/resources/src/address.rs)
filters literals and supplied answers. [GET plans](../crates/resources/src/request.rs)
require a checked endpoint before serialization. The [response decoder](../crates/resources/src/response/mod.rs)
tracks a single message across reads and separates [header rules](../crates/resources/src/response/head.rs)
from [chunk syntax](../crates/resources/src/response/chunk.rs). The reader uses this URL resolver without issuing HTTP requests.

## TrueType fonts

[Font parsing and Latin positioning](../crates/engine/src/font.rs) run independently
of the host. [ADR 014](decisions/014-fonts.md) records the pinned face and license.
[Outline decoding](../crates/engine/src/font/outline.rs) expands contours before
measuring control bounds. [Run rasterization](../crates/engine/src/font/raster.rs)
uses [quadratic subdivision](../crates/engine/src/font/curve.rs) and
[scan conversion](../crates/engine/src/font/scan.rs).

For R07, reuse `engine::font::Font::bundled()?`. Use `measure(text, px)?` for
the advance and `shape(text, px)?` for glyph IDs, UTF-8 cluster starts and pen
positions. Obtain the ascent with `metrics(px)?.ascent`. At the target pixel
size, call `rasterize(text, px)?` and add `left` and `top` to the baseline
origin. Composite `alpha` as coverage with a stride of `width` bytes. A blank
mask still has an advance. Propagate errors without committing partial ink.

## M3 CPU paint

[Painter](../crates/engine/src/paint.rs) parses the eight pinned faces at
creation. Pass its `measure` callback to reader or styled layout. Supply
`render` with the resulting scene, matching image store and a `View` holding
physical width and height, zoom times backing scale, CSS scroll and optional
focused link index. The [frame](../crates/engine/src/paint/frame.rs) returns
opaque top-down RGBA8, four bytes per pixel with no row padding.

[Text](../crates/engine/src/paint/text.rs) selects the face for both paths.
The [cache](../crates/engine/src/paint/masks.rs) retains uncolored coverage
and original text. Keep the painter document-local. See
[ADR 021](decisions/021-cpu-paint.md) for cancellation, limits and licensing.

## Offline process experiment

The [v1 codec](../crates/protocol/src/wire.rs) checks each message against
an independently supplied operation. The [frame validator](../crates/protocol/src/frame.rs)
checks inline lengths and finite text geometry before creating runs. See
[ADR 019](decisions/019-fixture-ipc.md). This experiment is separate from the reader.

The [fixture harness](../crates/protocol/src/harness.rs) retires the previous
worker before accepting a replacement. A [supervisor](../crates/protocol/src/supervisor.rs)
owns the direct child through exit or termination while a separate thread
exchanges one request and reply. The [worker](../crates/protocol/src/bin/fixture-worker.rs)
uses the engine and fixed text metrics. A caller must provide fresh IDs,
a trusted executable path and synthetic data from outside the UI thread.

On macOS the [sandbox target](../tests/protocol.mk) builds a temporary
[background app](../crates/protocol/macos/Info.plist) with its own
[entitlements](../crates/protocol/macos/Worker.entitlements). The
[test harness](../crates/protocol/examples/sandbox-check.rs) supplies
temporary controls to a [test-only probe](../crates/protocol/src/bin/fixture-worker/probe.rs)
and checks layout and [raster parity](../crates/protocol/tests/support/color.rs) through the same signed binary. The default worker
has no probe mode. Before dispatch, macOS workers apply
[process limits](decisions/035-worker-limits.md). The driver samples
[resident memory](../crates/protocol/src/supervisor/resident.rs) before
each exit check. Over-budget work follows the same termination and
reaping path as cancellation. The signed check also
demonstrates that the container shares empty filenames between launches.

The [static response policy](../crates/resources/src/policy.rs) consumes
the HTTP decoder with `finish_static(&get)`. It returns content with a
checked media declaration, a new unpinned GET plan or a typed failure.
[ADR 022](decisions/022-offline-broker.md) covers the original field list.
For 200 responses, the [metadata check](../crates/resources/src/policy/metadata.rs)
validates the [additional fields](decisions/041-inert-metadata.md), including
[calendar checks](../crates/resources/src/policy/date.rs). No field values
pass through to the content consumer.

The [HTTP budget](../crates/resources/src/response/budget.rs) belongs to
the document. Pass the same budget to `push_for_document` for every read,
including redirects. Plain `push` remains for standalone framing checks.
Use `headers_received` after a successful read to distinguish header and
body stalls. Neither a completed header nor a body boundary publishes data.

### Controlled broker

Keep one [Broker](../crates/resources/src/broker/mod.rs) for all simulated
documents. The [driver tests](../crates/resources/tests/broker/static_page.rs)
show how to supply a fake transport without changing the reader.

1. Call `navigate(previous, Intent::Controlled, url)` from a trusted fixture
   driver. Save the request ID and its document ID. A replacement retires
   the prior generation only on admission. The shell keeps the old page.
2. [Advance time](../crates/resources/src/broker/scheduling.rs) before
   each event and while idle. Handle all returned failures. Call `dispatch`
   while it returns work. Each ticket reserves a slot, even before pinning.
3. [Pin and deliver](../crates/resources/src/broker/delivery.rs) with the
   full synthetic answer set and the same ticket. Use only the checked
   peer and serialized bytes. Call `push` for each read and `finish` at EOF,
   or `transport_failed` for a lost transport. A redirect already queued
   the next hop. Never reuse the old ticket or retry a rejected request.
4. On `Completion::Loaded`, match the request and final URL to the current
   document before consuming bytes. After a document succeeds, `enqueue`
   each known stylesheet or visible image by relative or absolute reference.
   No HTML discovery or image decoding occurs in the broker.
5. Use `cancel` for an individual request or `close` for the generation.
   Discard external work on timeout, cancellation, replacement or closure.
   The broker owns no connection, persistent cache or renderer.

## Offline TLS

The standalone [TLS crate](../crates/tls/src/lib.rs) bounds a record from
its header. The reader does not link it. See [ADR 020](decisions/020-tls.md)
and [component checks](verification.md#offline-tls).

[Handshake](../crates/tls/src/handshake.rs) takes an independent DNS name
and one DER root via `Handshake::start(name, root_der)`. The standalone
`Handshake::start_with_mozilla_roots(name)` selects [bundled anchors](decisions/040-tls-interop.md)
instead. Send the returned ClientHello and feed one complete record per
call. [Hello negotiation](../crates/tls/src/hello.rs) precedes the
[ring key schedule](../crates/tls/src/keys.rs) and [record protection](../crates/tls/src/record.rs).
[Server authentication](../crates/tls/src/certificate.rs) checks the path,
name and transcript signature before Finished. Drop to cancel. An incomplete
handshake at EOF is failure. Success yields the protected client Finished.

Send client Finished before using the returned [session](../crates/tls/src/session.rs).
Each send protects one fragment, each receive takes one complete record.
`Some(bytes)` is application output. Empty output covers empty data and
[discarded tickets](../crates/tls/src/tickets.rs), including partial
fragments. `None` is authenticated peer closure. Call `close` once for
outbound closure and consume the session with `eof` on stream end.
Discard the session on transport failure.
No parser or request scheduling is implicit in this API.

## Controlled HTTPS

[Exchange](../crates/transport/src/lib.rs) starts from a broker dispatch ticket
and a complete supplied address set. Its caller supplies the trusted anchor.
Pass arbitrary reads to `feed` and deliver any outbound records immediately to
the same peer. The driver advances broker time before each delivery. A clean
`eof` produces a broker completion. Cancellation or failure retires the hop.

## Offline measurement

The opt-in [example](../crates/engine/examples/offline/pipeline.rs) calls
the public engine APIs directly with compiled and generated inputs.
[Collection](../benchmarks/README.md) runs separately from the browser,
so timing, memory reporting and correctness checks add no app code.

## M5 worker

The [supervisor](../crates/script/tests/supervisor/mod.rs) launches only
[compiled cases](../crates/script/src/main.rs). A [VM](../crates/script/src/runtime.rs)
drains native jobs after each task and advances [virtual timers](../crates/script/src/tasks.js).
A [single-use child](../crates/script/tests/supervisor/child.rs) checks
output and retires a [running timer](../crates/script/src/navigation.rs)
before starting its replacement. See [ADR 023](decisions/023-script.md) and the
[signed check](verification.md#m5-script-experiments). No browser call path exists.

[Document edits](../crates/engine/src/html/dom/mutation.rs) preflight the
existing arena and invalidate computed state via `Document::take_dirty`.
Only ASCII element and attribute names starting with a letter and continuing
with letters, digits, hyphen, underscore or colon are accepted for edits.

## M2 offline records

The [profile](../crates/browser/src/profile.rs) derives a new normal snapshot
from one [validated](../crates/browser/src/profile/input.rs) command and an
expected revision. The fixture allowlist shares constants with the document
resolver. [ADR 024](decisions/024-offline-profile.md) explains what the shell
must supply. The [store](../crates/browser/src/profile/storage.rs) locks the
private directory and validates the current [encoding](../crates/browser/src/profile/codec.rs)
before each change. The ordinary [Library sheet](../crates/platform-macos/LibrarySheet.swift)
presents [controls](../crates/platform-macos/LibraryView.swift) and
[confirmation actions](../crates/platform-macos/LibraryActions.swift).
The [coordinator](../crates/platform-macos/LibraryStore.swift) serializes
edits, coalesces visits and waits for writes before quitting.
[ADR 044](decisions/044-native-library.md) explains manual snapshots,
private exclusion and the application directory.

## Offline raster worker

The [v2 codec](../crates/protocol/src/raster.rs) checks a
[typed resource map](../crates/protocol/src/raster/request.rs) and binds
[opaque pixels and hit regions](../crates/protocol/src/raster/frame.rs)
to the driver’s requested dimensions. See [ADR 025](decisions/025-raster-ipc.md).

For the [raster child](../crates/protocol/src/render/raster.rs)
use `protocol::RasterTab::new(tab_id, absolute_worker_path)`. Pass a fresh
`Operation::new(tab_id, document_id, request_id)` to `start(id, request)`
and then `finish(id)` or `cancel(id)`. Use one persistent tab per synthetic
tab. Both document and request numbers must increase. Check finish before
using `frame()`, since failure preserves the last successful frame.

Build a `RasterRequest` with `width` and `height` (u16), `html` (`Vec<u8>`)
and `resources` (`BTreeMap<String, Resource>`). Use `Resource::Sheet(String)`
and `Resource::Image(Vec<u8>)` keyed by exact raw references such as
`./color.css`. The [exchange](../crates/protocol/src/exchange.rs) selects
`--raster` after the three launch IDs. The child measures pinned fonts,
lays out with decoded images and returns a `RasterFrame` with `rgba` and
`hits`. Call `hit_test(x, y)` for a pixel's untrusted local reference.
The parent must check pending navigation identity, policy and user intent
before acting. See [discovery](#isolated-discovery) for how the controlled driver finds resources.

The [bindings](../crates/script/src/dom.rs) expose only document-local
wrapper indices to the [element and event subset](../crates/script/src/dom.js).
[Fixture pages](../crates/script/src/page.rs) execute a snapshot of inline
sources and check text and pixels at explicit task boundaries. An uncaught
script or render error terminates the case with a fixed failure status.

[Offline bindings](../crates/script/src/offline.rs) store synthetic edits
by node handle. Serialize named, enabled descendant text inputs in tree order
with the [form encoder](../crates/script/src/offline/encode.rs). Only a
non-cancelled submit event can record a form. Fetch reads one compiled
string on a virtual timer and permits one response text consumption.
The [request cases](../crates/script/src/requests.rs) invoke submission
explicitly and return a fixed mismatch status without printing form data.

The [native client](../crates/platform-macos/ProfileClient.swift) copies
the Rust-owned reply before release. Use it off the main thread and keep
the observed revision with each edit. Only trusted shell code and synthetic tests call it.

The [end-to-end test](../crates/protocol/tests/support/pipeline.rs) supplies
a closed synthetic server and drives an independent in-memory peer. It maps completed
broker resources into a raster request and hands it to the supervised child.
The browser and worker link neither the test peer nor a network stack.

The [content decoder](../crates/resources/src/response/coding.rs) feeds
dechunked bytes incrementally to [inflate](../crates/inflate/src/lib.rs)
for gzip and zlib-wrapped deflate. `Response.headers` describes the wire
format and `Response.body` is already decoded. Unsupported codings yield
`HttpError::UnsupportedEncoding`. Malformed or incomplete streams inside
a complete HTTP message yield `HttpError::InvalidEncoding`. Premature
HTTP EOF remains `HttpError::Truncated`. See [ADR 028](decisions/028-content-coding.md).

## Isolated discovery

[Version 3](../crates/protocol/src/discovery.rs) validates sheet and image
requests separately. The [child](../crates/protocol/src/render/discover.rs)
uses the stylesheet lookup to collect active sheets and the computed map to
suppress hidden images. See [ADR 032](decisions/032-discovery.md).

### Offline DNS

Use [resources::dns::Queries](../crates/resources/src/dns/mod.rs) only on
synthetic input. Pass an approved named HTTPS plan to
`Queries::new(get, a_id, aaaa_id)`. Read `a()` and `aaaa()` for the two query
messages. Consume the pair with `pin(a_reply, aaaa_reply)` to obtain one
`PinnedGet` or a typed error. [Message decoding](../crates/resources/src/dns/message.rs)
validates name boundaries. [Reply validation](../crates/resources/src/dns/response.rs)
binds both address sets to the same path before `Get::pin`. Drop the pair
on cancellation and construct a fresh pair per redirect. Numeric literals
continue to use `Get::pin(&[])`. A plan confers no network permission.

The [broker](../crates/resources/src/broker/delivery.rs) stores one active
question pair per ticket. `Exchange::from_dns` consumes the answer sets
once. The integration test uses synthetic messages. A caller must advance
the clock before delivering responses and must never reuse an ID pair on
a shared live channel. See [ADR 030](decisions/030-offline-dns.md).

The [line breaker](../crates/engine/src/styled/lines.rs) retains edge
markers until each word fits, including any collapsed space. On line
completion the [fragment stack](../crates/engine/src/styled/fragments.rs)
places each background and border ahead of its contents. Continuations
reuse the same computed style without duplicating horizontal edges.
Both reverse hits and fragment navigation use the resulting geometry.

The [image formatter](../crates/engine/src/styled/picture.rs) resolves CSS
and HTML dimensions against the containing block before applying intrinsic
ratio. A block image uses the ordinary box formatter, with alt text laid
out inside its declared dimensions when decoding fails. A sized
[inline image](../crates/engine/src/styled/replacement.rs) uses the same
outer fragment for pixels and fallback. When one axis is unknown, a local
pass measures the alternative text before placing the fragment.

## M2 offline actions

[Actions](../crates/browser/src/actions.rs) binds prompts and one-time replies to
[registered fixture documents](../crates/browser/src/actions/documents.rs).
The shell harness selects the foreground document and supplies the gesture.
[ADR 033](decisions/033-offline-actions.md) defines the trust assumptions.
The [chooser](../crates/browser/src/actions/chooser.rs) returns one selected
compiled sample. [Downloads](../crates/browser/src/actions/downloads.rs)
move from a revocable stage into a mode-specific in-memory collection.
No reader or native entry point calls this model.

The [admission guard](../crates/script/src/admission.rs) counts timers
and outstanding promise creations separately from exposed JS reservations.
See [ADR 034](decisions/034-job-admission.md) for the limits of this estimate.

## Signed host boundary

`make verify` builds the [test host](../tests/macos/host.mk) separately with
`HOST_PROBE` and a private test identity. Only this variant exercises the
external sentinels, loopback denials and controlled restart. Normal launch
keeps automatic persistence disabled.

## Import-free module experiment

[The module](../crates/render-module/src/lib.rs) reserves input memory once.
The trusted caller copies one bounded packet, chooses the mode and supplies
all three identities independently. A successful result encodes the output
offset in the upper 32 bits and length below. Validate both before copying,
then validate the reply through the existing protocol. Zero or a trap is
terminal. The standalone interpreter smoke check grants no app capability.

### Controlled connector

Use [broker::drive](../crates/broker/src/lib.rs) after dispatch of one
controlled named ticket. Pass the trusted resolver, query IDs, DER anchor,
elapsed clock and cancellation flag in `Controls`. Implement
[ControlledIo](../crates/broker/src/channel.rs) with exclusive in-memory
UDP and TCP channels. Consume both `Outcome.result` and `other_timeouts`.
A redirect needs a new dispatch and controls. The
[example harness](../crates/broker/tests/support/mod.rs) uses the TLS
test peer. No application linkage or live mode. See [ADR 037](decisions/037-controlled-connector.md).

The private [socket adapter](../crates/broker/src/sockets.rs) type-checks
only in unit tests. Its open methods require an uninhabited receiver.
No constructor, executable or feature enables OS access.

The Wasmi [host probe](../crates/isolator/src/host_probe.rs) is a feature-gated,
bounded v2 entry point for the signed test XPC service. It accepts one fixed
viewport and a caller-provided output buffer. The service process exits after
one request. [RenderClient](../tests/macos/RenderClient.swift) owns one
connection, validates the frame, process identity and access results, and
waits for exit. The [cases](../tests/macos/ChildChecks.swift) choose recovery.
The host, service and unsandboxed control share one [access probe](../tests/macos/AccessChecks.swift).
The browser target embeds neither the test client nor the service.

[Wasmi](../crates/isolator/src/lib.rs) runs only in a dedicated interpreter
worker. Its build script [in the test suite](../tests/isolated.sh) embeds the
release module at compile time. The [driver](../crates/protocol/examples/isolated-check.rs)
supplies a trusted executable path. The child reads at most one bounded
packet, copies the reply and exits. No native rendering fallback.

### Controlled broker process

Build the [test executable](../crates/broker/examples/controlled-broker.rs)
with `cargo build --locked --offline --release -p broker --example controlled-broker`.
For the signed raster experiment, use `broker` only as a harness
dev-dependency. Give [Tab::new](../crates/broker/src/ipc/host.rs) a fresh
tab number and the absolute path to `target/release/examples/controlled-broker`.
Run off the UI thread and pass a fresh initially false `AtomicBool` for
stop. Call `navigate(document, "https://fixture.test/color.html#sample", &stop)`.
Use the returned HTML body for the [isolated discovery](#isolated-discovery)
passes. For each validated name call `fetch(document, kind, name, &stop)`
with `Subresource::Style` then `Subresource::Image`. Keep exact names.
Require CSS with UTF-8 bytes and PNG, JPEG or GIF for pictures. Omit
`absent.png` only on `ipc::Error::Missing`. Close the tab and compare the
assembled packet, raster and hits with the existing reference.

[ADR 047](decisions/047-broker-receipts.md) defines v2 on both ends.
Rebuild the example with the harness. Each [delivery](../crates/broker/src/ipc/mod.rs)
includes `tab`, `document`, wire `sequence`, `role` (None for HTML), a
`resources::Url` in `final_url`, `media` and `body`. Check the generation again
when installing a frame. Commit the document's final URL with the prepared
page. Keep any local fragment separate. Queries are denied. For a redirect
use `https://fixture.test/old/start`, which lands on `/color.html`.
The [failure mapping](../crates/broker/src/ipc/failure.rs) separates
`Certificate`, `HttpStatus(code)`, `Missing` (404), `Transport`, `Policy`,
`Timeout` and `Protocol`. A malformed control frame reports `Malformed`.
Handle stop, deadline and protocol failures by discarding pending results.
Never retry or replace the prior commit automatically.

[ADR 042](decisions/042-broker-ipc.md) describes the process lifetime.
The [child](../crates/broker/src/ipc/child.rs) has no renderer connection.
Do not include this executable, its synthetic peer or test trust in the app.

The [separate delivery path](../crates/protocol/examples/isolated-check/delivery.rs)
keeps the controlled peer inside an independently launched example. The
parent retains operation IDs, references and typed bodies. Each discovery or
painting request uses a fresh interpreter instance in its own process.

[Cross-tab admission](../crates/broker/src/pool.rs) wraps the per-document
broker pipes. Share one pool across trusted windows, assign a client per tab
and close each client after dependent resources have completed. Capacity is
global only within that owner. A single pool is required for the application.

[Assembly](../crates/protocol/src/assembly.rs) holds one provisional raster
packet. Each scan supplies names for exactly one role and operation. Consume
names in order via `attach` or `omit`. A second scan can begin only after
the first list is exhausted. Finalization requires both passes to finish.

## Provisional reader

The [synchronous entry point](../crates/browser/src/reader/event.rs) uses
the same operations available to a Rust caller with deferred preparation.

1. Capture `reader.document()` when receiving input. Pass it with the action,
   coordinates and measurement callback to `begin`. Non-navigation events
   finish locally. On navigation, keep the ticket. `pending()` returns the
   ticket and provisional label. Use `snapshot()` for the committed page.
2. Call [`dispatch(ticket, None)`](../crates/browser/src/reader/navigation.rs)
   once. For a synthetic redirect, pass `Some(location)` and the active
   ticket instead. The new job's `ticket()` supersedes the old hop.
3. Move the job to a bounded worker and call `prepare` with local metrics.
   Discard an empty result. Return a completion to the owner for
   `commit(result, measure)`. Only success produces a new history commit.
4. Use `cancel(ticket)` for delayed stop and `fail(ticket, error)` for a
   loading failure. On idle renderer loss, pass the affected root to
   `begin` with `renderer-failed`. Drop the reader on close. See
   [ADR 046](decisions/046-reader-navigation.md) for lifetime and costs.
