# Resource policy and transport

## Inline script response policy

The [broker](../../crates/resources/src/broker/mod.rs) checks the current
document before consulting [public response restrictions](../../crates/resources/src/policy/public.rs).
The [script classifier](../../crates/resources/src/csp/script.rs)
reduces each policy to a veto independently of the existing style mask.
The result remains inside the broker. See [ADR 272](../decisions/272-inline-script-policy.md).

## Offline M4 preparation

The separate [resources crate](../../crates/resources/src/lib.rs) parses absolute URLs,
address entry and link references. [Origin](../../crates/resources/src/origin.rs)
validates authority and [address policy](../../crates/resources/src/address.rs)
filters literals and supplied answers against the same
[reviewed exclusions](../decisions/052-special-addresses.md). [GET plans](../../crates/resources/src/request.rs)
require a checked endpoint before serialization. The [response decoder](../../crates/resources/src/response/mod.rs)
tracks a single message across reads and separates [header rules](../../crates/resources/src/response/head.rs)
from [chunk syntax](../../crates/resources/src/response/chunk.rs). The reader uses this URL resolver without issuing HTTP requests.

## Offline DNS

Use [resources::dns::Queries](../../crates/resources/src/dns/mod.rs) only on
synthetic input. Pass an approved named HTTPS plan to
`Queries::new(get, a_id, aaaa_id)`. Read `a()` and `aaaa()` for the two query
messages. Consume the pair with `pin(a_reply, aaaa_reply)` to obtain one
`PinnedGet` or a typed error. [Message decoding](../../crates/resources/src/dns/message.rs)
validates name boundaries. [Reply validation](../../crates/resources/src/dns/response.rs)
binds both address sets to the same path before `Get::pin`. Drop the pair
on cancellation and construct a fresh pair per redirect. Numeric literals
continue to use `Get::pin(&[])`. A plan confers no network permission.

The [broker](../../crates/resources/src/broker/delivery.rs) stores one active
question pair per ticket. `Exchange::from_dns` consumes the answer sets
once. The integration test uses synthetic messages. A caller must advance
the clock before delivering responses and must never reuse an ID pair on
a shared live channel. See [ADR 030](../decisions/030-offline-dns.md).

The [static response policy](../../crates/resources/src/policy.rs) consumes
the HTTP decoder with `finish_static(&get)`. It returns content with a
checked media declaration, a new unpinned GET plan or a typed failure.
[ADR 022](../decisions/022-offline-broker.md) covers the original field list.
For 200 responses, the [metadata check](../../crates/resources/src/policy/metadata.rs)
validates the [additional fields](../decisions/041-inert-metadata.md), including
[calendar checks](../../crates/resources/src/policy/date.rs). No field values
pass through to the content consumer. [Media checks](../decisions/070-static-response-review.md)
validate optional redirect declarations and reject a UTF-16 mark on decoded
HTML or CSS with `StaticError::MediaType`.

The [HTTP budget](../../crates/resources/src/response/budget.rs) belongs to
the document. Pass the same budget to `push_for_document` for every read,
including redirects. Plain `push` remains for standalone framing checks.
Use `headers_received` after a successful read to distinguish header and
body stalls. Neither a completed header nor a body boundary publishes data.

The [content decoder](../../crates/resources/src/response/coding.rs) feeds
dechunked bytes incrementally to [inflate](../../crates/inflate/src/lib.rs)
for gzip and zlib-wrapped deflate. `Response.headers` describes the wire
format and `Response.body` is already decoded. Unsupported codings yield
`HttpError::UnsupportedEncoding`. Malformed or incomplete streams inside
a complete HTTP message yield `HttpError::InvalidEncoding`. Premature
HTTP EOF remains `HttpError::Truncated`. See [ADR 028](../decisions/028-content-coding.md).

## Controlled broker

Keep one [Broker](../../crates/resources/src/broker/mod.rs) for all simulated
documents. The [driver tests](../../crates/resources/tests/broker/static_page.rs)
show how to supply a fake transport without changing the reader.

1. Call `navigate(previous, Intent::Controlled, url)` from a trusted fixture
   driver. Save the request ID and its document ID. A replacement retires
   the prior generation only on admission. The shell keeps the old page.
2. [Advance time](../../crates/resources/src/broker/scheduling.rs) before
   each event and while idle. Handle all returned failures. Call `dispatch`
   while it returns work. Each ticket reserves a slot, even before pinning.
3. [Pin and deliver](../../crates/resources/src/broker/delivery.rs) with the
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

The standalone [TLS crate](../../crates/tls/src/lib.rs) bounds a record from
its header. The reader does not link it. See [ADR 020](../decisions/020-tls.md)
and [component checks](../verification/network.md#offline-tls).

[Handshake](../../crates/tls/src/handshake.rs) takes an independent DNS name
and one DER root via `Handshake::start(name, root_der)`. The standalone
`Handshake::start_with_mozilla_roots(name)` uses the [filtered Mozilla set](../../crates/tls/src/certificate/roots.rs).
On first use, check all 112 compiled anchors and exclude the three
[dated keys](../decisions/056-trust-filter.md). A changed snapshot returns
`Error::Certificate` before ClientHello. Both constructors share webpki
verification. Send the returned ClientHello and feed one complete record per
call. [Hello negotiation](../../crates/tls/src/hello.rs) precedes the
[ring key schedule](../../crates/tls/src/keys.rs) and [record protection](../../crates/tls/src/record.rs).
[Server authentication](../../crates/tls/src/certificate.rs) checks the path,
name and transcript signature before Finished. Every identity also requires
the [compiled exclusions](../../crates/tls/src/certificate/status.rs).
The webpki callback sees only verified candidates. It can refuse a path
but cannot add trust. [Status checks](../verification/network.md#certificate-exclusions)
cover the limits of this snapshot. Drop to cancel. An incomplete
handshake at EOF is failure. Success yields the protected client Finished.

The [issuer checks](../../crates/tls/src/certificate/status/crls/issuer.rs)
use only generated inputs and compile only into TLS unit tests.
[ADR 112](../decisions/112-issuer-status.md) explains which freshness
information the generator must supply. [ADR 143](../decisions/143-status-bundle.md)
binds the review to the exact path. A separate [historical control](../../crates/tls/src/certificate/status/crls/historical.rs)
checks CRL rejection on the retained public chains and leaf expiry
at the beginning of the public clock window.

The [CT model](../../crates/tls/tests/transparency/model.rs) compiles
only in the [offline test](../verification/network.md#embedded-ct-counts).
It has no entry point in the TLS library. The separate
[SCT verifier](../../crates/tls/src/certificate/transparency.rs) runs after
path and revocation checks. Its [leaf reader](../../crates/tls/src/certificate/transparency/precert.rs),
[list parser](../../crates/tls/src/certificate/transparency/receipts.rs),
[log set](../../crates/tls/src/certificate/transparency/snapshot.rs) and
[counts](../../crates/tls/src/certificate/transparency/policy.rs) are private.
[Admission](../../crates/tls/src/certificate/admission.rs) passes no log set
from the handshake, and [ordinary builds cannot make one](../decisions/239-sct-verifier.md#the-log-set-cannot-exist-in-production).
The [trial evidence](../decisions/240-trial-evidence.md) is a separate build
with an empty bundle that refuses to start.
The standalone [Linux reference](../../tests/ct-reference/main.c) uses
[OpenSSL CT](../../tests/ct-reference/embedded.c) on one historical path.
It shares only fixed fixture bytes with the Rust tests.
The separate [Apple study](../decisions/148-offline-trust.md) passes
the historical path from a private copy of the webpki tests to a
[sandboxed evaluator](../../tests/offline-trust/Evaluation.swift).
No result returns to the TLS library.
The [Mac signature harness](../../tests/mac-crypto/run.sh) uses the
Linux reference sources and an additional [CRL test](../../tests/mac-crypto/status.c)
only after private webpki controls. No browser target links libcrypto.

Send client Finished before using the returned [session](../../crates/tls/src/session.rs).
Each send protects one fragment, each receive takes one complete record.
`Some(bytes)` is application output. Empty output covers empty data and
[discarded tickets](../../crates/tls/src/tickets.rs), including partial
fragments. `None` is authenticated peer closure. Call `close` once for
outbound closure and consume the session with `eof` on stream end.
Discard the session on transport failure.
No parser or request scheduling is implicit in this API.

## Controlled HTTPS

[Exchange](../../crates/transport/src/lib.rs) starts from a broker dispatch ticket
and a complete supplied address set. The DNS path requires one
`tls::Trust` selection. The direct fixture path takes a DER anchor.
Pass arbitrary reads to `feed` and deliver any outbound records immediately to
the same peer. The driver advances broker time before each delivery. A clean
`eof` produces a broker completion. Cancellation or failure retires the hop.

## Controlled connector

Use [broker::drive](../../crates/broker/src/lib.rs) after dispatch of one
controlled named ticket. It uses only the 109 retained Mozilla anchors. Pass
the trusted resolver, query IDs, elapsed clock and cancellation flag in
`Controls`. For the synthetic peer use `broker::drive_fixture` with its
separate final argument, the trusted test certificate in DER. Implement
[ControlledIo](../../crates/broker/src/channel.rs) with exclusive in-memory
UDP and TCP channels. Consume both `Outcome.result` and `other_timeouts`.
A redirect needs a new dispatch and controls. The
[example harness](../../crates/broker/tests/support/mod.rs) uses the TLS
test peer. No application linkage or live mode. See [ADR 037](../decisions/037-controlled-connector.md).

## Network child

[live.rs](../../crates/broker/src/live.rs) holds the public driver and the
`network-broker` entry. It is not activated. See [ADR 093](../decisions/093-live-broker.md). It installs the [worker
guard](../../crates/broker/src/ipc/guard.rs) first, and the [trial app](shell.md#trial-app) can package it without a permission.
Start with `Broker::public()` and `Intent::Live`. For each dispatched hop the
driver checks `tls::Moment`, takes the name from `unresolved_host`, looks it
up, pins the complete set and connects through [Sockets](../../crates/broker/src/sockets.rs).
`Broker::remaining` bounds every wait. The [lookup](../../crates/broker/src/live/lookup/service.rs)
makes four system calls on macOS and returns `Unsupported` elsewhere.
[Family](../../crates/broker/src/live/lookup/family.rs) turns callbacks into
one answer set. The child reuses the [controlled loop](../../crates/broker/src/ipc/child.rs)
with its own fixed `Rules`.

`make network-child` compiles it to `target/network-child`. It signs, packages
and runs nothing. Never copy that output into an app or study.

## Controlled broker process

Build the [test executable](../../crates/broker/examples/controlled-broker.rs)
with `cargo build --locked --offline --release -p broker --example controlled-broker`.
For the signed raster experiment, use `broker` only as a harness
dev-dependency. Give [Tab::new](../../crates/broker/src/ipc/host.rs) a fresh
tab number and the absolute path to `target/release/examples/controlled-broker`.
Run off the UI thread and pass a fresh initially false `AtomicBool` for
stop. Call `navigate(document, "https://fixture.test/color.html#sample", &stop)`.
Use the returned HTML body for the [isolated discovery](renderer.md#isolated-discovery)
passes. For each validated name call `fetch(document, kind, name, &stop)`
with `Subresource::Style` then `Subresource::Image`. Keep exact names.
Require CSS with UTF-8 bytes and PNG, JPEG or GIF for pictures. Omit
`absent.png` only on `ipc::Error::Missing`. Close the tab and compare the
assembled packet, raster and hits with the existing reference.

[ADR 047](../decisions/047-broker-receipts.md) defines v2 on both ends.
Rebuild the example with the harness. Each [delivery](../../crates/broker/src/ipc/mod.rs)
includes `tab`, `document`, wire `sequence`, `role` (None for HTML), a
`resources::Url` in `final_url`, `media` and `body`. Check the generation again
when installing a frame. Commit the document's final URL with the prepared
page. Keep any local fragment separate. Queries are denied. For a redirect
use `https://fixture.test/old/start`, which lands on `/color.html`.
The [redirect checks](../verification/network.md#redirect-peer-checks) use
three fixed initial paths to change the second in-memory DNS pair and
simulate a mismatched peer. The child checks channel activity locally.
Both refused routes return only `Policy` to the host.
The [failure mapping](../../crates/broker/src/ipc/failure.rs) separates
`Certificate`, `HttpStatus(code)`, `Missing` (404), `Transport`, `Policy`,
`Timeout` and `Protocol`. A malformed control frame reports `Malformed`.
Handle stop, deadline and protocol failures by discarding pending results.
Never retry or replace the prior commit automatically.

[ADR 042](../decisions/042-broker-ipc.md) describes the process lifetime.
The [launcher](../../crates/broker/src/ipc/launch.rs) sets up only the two
pipes and null stderr using [spawn actions](../decisions/082-broker-stdio.md).
`Pool::confirmed` starts each child suspended and passes its number to the
service's [check](../../crates/broker/src/ipc/launch/process/hold.rs) before
the first request. The signed service has no other pool. Linux cannot hold
a child, so its tests cover only the order and the refusals. Keep
exclusive child wait rights with the worker. On Linux the offline
runner needs glibc 2.34 or later.

Under [ADR 087](../decisions/087-broker-stop.md), set the operation's
stop flag on cancellation and leave it set. The Rust owner checks it during pipe
waits and before accepting a reply. A stopped or expired exchange returns
`Cancelled` or `Timeout` after successful cleanup. On `Error::Cleanup`,
inspect `operation` for the original error and `failure` for local
supervisor evidence. Explicit `close()` has no triggering operation.
Check its result. An unexpected terminal exit is reaped. An unconfirmed
wait retains capacity through another close or pool quarantine. Never
retry the request. The [signed bridge](#signed-offline-broker) also
polls the caller during Rust I/O.
After cleanup, read [terminal evidence](../decisions/134-broker-reap.md)
with `Tab::terminal(document)` or `Client::terminal(document)`. A match
returns exit status, CPU microseconds and peak resident bytes for the
last child on this tab. A running or unconfirmed child has no reading.
`Cleanup::InvalidUsage` carries the reaped status without a measurement
and keeps the slot charged. `Cleanup::Excess` reports a confirmed child
that went over a ceiling.
The [child](../../crates/broker/src/ipc/child.rs) has no renderer connection.
Do not include this executable, its synthetic peer or test trust in the app.

The [separate delivery path](../../crates/protocol/examples/isolated-check/delivery.rs)
keeps the controlled peer inside an independently launched example. The
parent retains operation IDs, references and typed bodies. Each discovery or
painting request uses a fresh interpreter instance in its own process.

[Cross-tab admission](../../crates/broker/src/pool.rs) wraps the per-document
broker pipes. Share one pool across trusted windows, assign a client per tab
and close each client after dependent resources have completed. Capacity is
global only within that owner. A single pool is required for the application.

[Assembly](../../crates/protocol/src/assembly.rs) holds one provisional raster
packet. Each scan supplies names for exactly one role and operation. Consume
names in order via `attach` or `omit`. A second scan can begin only after
the first list is exhausted. Finalization requires both passes to finish.

[DocumentLoad](../../crates/protocol/src/document.rs) binds that packet
to the broker's final document address. Pass the original target and the
owner's tab and generation to `start`. Ask for `expected` before each
sequential fetch. The process driver passes those IDs to `Client::fetch_next`.
Call `missing` only for a matched error with `can_omit_resource()`. A
preflight denial cannot consume a sequence. Drop the pending load on
cancellation, ambiguous denial or terminal failure. Call `paint` off-main. Pass the
owner's current operation to `PreparedPage::commit` to obtain the final
address and corresponding pixels in one step. For a separate signed
launcher, call `raster` instead of `paint`. Keep the pending receipt in
the owner, write the packet with its operation and pass the complete
checked reply to `PendingFrame::read` before that same commit.

## Signed offline broker

[BrokerStudy](../../tests/broker-study/BrokerStudy.swift) is a test-only XPC
interface. Call `start(until:reply:)` once and match the independent service PID.
Then call `exchange(tab, document, serial, operation, until:caller:reply:)` serially.
Supply the absolute monotonic deadline in nanoseconds and a fresh
read-only pipe. Hold the only writer until completion or Stop.
[ADR 090](../decisions/090-broker-lease.md) describes the synchronous
lease check in `Budget::leased` for `navigate_with` and `fetch_with`.
It supplements the original Rust cap without extending the caller's wait.
Use the build's fixed tab, increasing nonzero generations for navigation and admitted
serials 1–32 across generations. The reply is
`(tab, document, serial, status, urlCount, bodyCount, source)`. Match all
three IDs and the service PID before consuming anything. Accept at most
64 URL bytes and 2,048 body bytes. Read URL then body from the same pipe,
requiring EOF at the claimed boundary. For success
require the expected media status, canonical URL and exact body.
All other statuses require empty data.

The [bridge](../../tests/broker-study/service/bridge.rs) maps `page` to
`/old/start`, `sheet` to `./color.css` and `missing` to `absent.png`.
The image actions use the final document as their base.

| Action | Reference | Status | Body bytes |
| --- | --- | --- | --- |
| png (9) | `pattern.png` | png (8) | 239 |
| jpeg (10) | `pattern.jpg` | jpeg (9) | 1,257 |
| gif (11) | `pattern.gif` | gif (10) | 52 |

Other actions select fixed error controls. In the standalone build only,
`held` (12) waits for caller Stop on an incomplete image reply. Require
`stopped` (−5) on checked cancellation. A cleanup failure (−3) consumes
the service tab. Finish once with `close(until:reply:)` or, in the page
build, `pageUsage(until:reply:)`. Both require a successful Rust close.
Only the service owns a
[controlled broker process](#controlled-broker-process). The signed
client neither spawns it nor interprets the v2 pipe. See
[ADR 058](../decisions/058-broker-service.md) for limits and lifetime.

The default client is `local.browser-engine.broker-study` on tab 7.
For `local.browser-engine.launch-study` on tab 2, compile the Swift
study with `-D PAGE_STUDY` and the bridge with `--cfg page_study`.
Link [AccessChecks.swift](../../tests/macos/AccessChecks.swift) into
the service and [Identity.swift](../../crates/platform-macos/Renderer/Identity.swift)
into both peers. [ADR 061](../decisions/061-broker-pictures.md) requires
the same denial checks in either build. A denied startup check returns PID zero.

Keep `local.browser-engine.broker-study.service` for Broker.xpc and append
`.controlled` for its Controlled tool. Before signing the service, set
these Info.plist strings.

- `ClientBuild` must match the caller's signed `StudyBuild` UUID.
- `NestedCDHash` pins Controlled with 40 lowercase hexadecimal characters.
- `AccessRoot` names the control's fresh `/private/tmp/be-host.*` directory
  with empty `document` and `profile/history` files.
- `AccessPort` is the live IPv4 loopback listener's decimal port above 1024.

The caller must pin the signed broker service's own CDHash and identifier.
The standalone caller stores this hash in its own `NestedCDHash`. A caller
with two services needs distinct pins for each.

## Controlled page driver

[The study adapter](../../tests/page-study/Page.h) owns one serial
[page](../../tests/page-study/flow.rs). Start at action 1. Positive
actions select a broker fixture. Negative actions request a scan or frame
with the bytes from `page_packet`. Feed validated replies to `page_step`
and retire immediately on failure. Zero means the entire page was verified.
Free the page exactly once. See [ADR 063](../decisions/063-controlled-page.md).

The [combined driver](../../tests/page-study/Driver.swift) uses
`BrokerCDHash` for the broker and `NestedCDHash` for the launcher.
[The build](../../tests/page-study/embed.sh) compiles the fixed tab 2
service and adds it to the launcher template before the enclosing app
is signed. The smaller launcher study remains independent. No study
executable is part of Browser.app.

Call `page_display` only on the serial owner after a successful final
step. Copy the address and pixels before freeing the page. Earlier
steps and retired pages have no display. Keep the byte pointers out
of asynchronous callbacks.

The signed page build compiles the ordinary shell views with a separate
entry point. [StudyFrame](../../tests/page-study/Display.swift) uses the
shared sRGB image constructor. The frame and its checked address enter
the reader together. Only the test build has this input. Keep loading,
copying and generation verification separate from drawing.

[PageReport](../../tests/page-study/PageReport.swift) gathers one
[usage report](../../tests/page-study/PageMeter.swift) from each signed
service before row 30 finishes. The broker releases the tab at that point
and cannot reopen it. The launcher retains three renderer reap measurements
as CPU sum and largest RSS. The host checks aggregate totals after
presentation. Only the combined build has these test methods.
[ADR 069](../decisions/069-page-resources.md) defines the counted bytes.

The separate [paired build](../decisions/077-page-pressure.md) adds
`PAGE_PRESSURE` to the signed host and launcher. Each host reaches a
[barrier](../../tests/page-study/pressure/Pressure.swift) before the last
broker exchange. Only this launcher can retire two completed scans before
rasterization through `stopScans`. The broker build and admission path
are identical to those of the serial study.

The signed service runs a [checked wrapper](../../crates/broker/examples/checked-broker.rs)
before entering the controlled broker. The ordinary example remains
separate and performs no access probes. Both XPC studies build the
wrapper after the harness has created its private synthetic endpoints.

## Packaged Broker.xpc

[BrokerClient](../../crates/platform-macos/Broker/Client.swift) accepts one
open, sequential fetch effects and cancel for each document. Share one
instance across windows. Call submit in emission order with the tab,
document, operation, UTF-8 text bytes and a CLOCK_MONOTONIC nanosecond
deadline. Role 0 opens, 1 loads a sheet and 2 loads an image. Dispatch
the completion back to the session owner and check currency. Copy
[receipt](../../crates/platform-macos/Broker/Receipt.swift) status, HTTP
code, media, styleBlocks, URL and body unchanged. Require the two CSP bits
on every renderer request. Keep a heavy part local as a policy omission.
Call cancel even after failure. Its Boolean completion alone reports
checked release. Once released, ignore later cancel effects for that same
document locally. Invalidation disables the client. Never replay requests.

The [service bridge](../../crates/platform-macos/Broker/Service/bridge.rs)
configures one Rust pool from the fixed bundle location. It holds exclusive
per-document handles and copies bounded URL and body bytes into Swift-owned
storage. A local refusal may consume a session operation without writing a
pipe request. Validate those counters separately. See the
[contract](../decisions/097-broker-service.md#packaged-service).

The [listener](../../crates/platform-macos/Broker/Service/BrokerService.swift)
and caller lease also compile into a [separate experiment](../decisions/131-bound-broker.md).
The ordinary entry configures the Rust pool, and its
[document owner](../../crates/platform-macos/Broker/Service/Document.swift)
contains the lease callback into the bridge. Only the study links a
Foundation owner. It has no safe SIGKILL operation.
