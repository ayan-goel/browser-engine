# Isolated document rendering

## Offline process experiment

The [v1 codec](../../crates/protocol/src/wire.rs) checks each message against
an independently supplied operation. The [frame validator](../../crates/protocol/src/frame.rs)
checks inline lengths and finite text geometry before creating runs. See
[ADR 019](../decisions/019-fixture-ipc.md). This experiment is separate from the reader.

The [fixture harness](../../crates/protocol/src/harness.rs) retires the previous
worker before accepting a replacement. A [supervisor](../../crates/protocol/src/supervisor.rs)
owns the direct child through exit or termination while a separate thread
exchanges one request and reply. The [worker](../../crates/protocol/src/bin/fixture-worker.rs)
uses the engine and fixed text metrics. A caller must provide fresh IDs,
a trusted executable path and synthetic data from outside the UI thread.

On macOS the [sandbox target](../../tests/protocol.mk) builds a temporary
[background app](../../crates/protocol/macos/Info.plist) with its own
[entitlements](../../crates/protocol/macos/Worker.entitlements). The
[test harness](../../crates/protocol/examples/sandbox-check.rs) supplies
temporary controls to a [test-only probe](../../crates/protocol/src/bin/fixture-worker/probe.rs)
and checks layout and [raster parity](../../crates/protocol/tests/support/color.rs) through the same signed binary. The default worker
has no probe mode. Before dispatch, macOS workers apply
[process limits](../decisions/035-worker-limits.md). The driver samples
[resident memory](../../crates/protocol/src/supervisor/resident.rs) before
each exit check. Over-budget work follows the same termination and
reaping path as cancellation. The signed check also
demonstrates that the container shares empty filenames between launches.

## Offline raster worker

The [v2 codec](../../crates/protocol/src/raster.rs) checks a
[typed resource map](../../crates/protocol/src/raster/request.rs) and binds
[opaque pixels and hit regions](../../crates/protocol/src/raster/frame.rs)
to the driver’s requested dimensions. See [ADR 025](../decisions/025-raster-ipc.md).

For the [raster child](../../crates/protocol/src/render/raster.rs)
use `protocol::RasterTab::new(tab_id, absolute_worker_path)`. Pass a fresh
`Operation::new(tab_id, document_id, request_id)` to `start(id, request)`
and then `finish(id)` or `cancel(id)`. Use one persistent tab per synthetic
tab. Both document and request numbers must increase. Check finish before
using `frame()`, since failure preserves the last successful frame.

Build a `RasterRequest` with `width` and `height` (u16), `html` (`Vec<u8>`)
and `resources` (`BTreeMap<String, Resource>`). Use `Resource::Sheet(String)`
and `Resource::Image(Vec<u8>)` keyed by exact raw references such as
`./color.css`. The [exchange](../../crates/protocol/src/exchange.rs) selects
`--raster` after the three launch IDs. The child measures pinned fonts,
lays out with decoded images and returns a `RasterFrame` with `rgba` and
`hits`. Call `hit_test(x, y)` for a pixel's untrusted local reference.
The parent must check pending navigation identity, policy and user intent
before acting. See [discovery](#isolated-discovery) for how the controlled driver finds resources.

The [end-to-end test](../../crates/protocol/tests/support/pipeline.rs) supplies
a closed synthetic server and drives an independent in-memory peer. It maps completed
broker resources into a raster request and hands it to the supervised child.
The browser and worker link neither the test peer nor a network stack.

## Isolated discovery

[Version 3](../../crates/protocol/src/discovery.rs) validates sheet and image
requests separately. The [child](../../crates/protocol/src/render/discover.rs)
uses the stylesheet lookup to collect active sheets and the computed map to
suppress hidden images. See [ADR 032](../decisions/032-discovery.md).

## Import-free module experiment

[The guest](../../crates/render-module/src/guest.rs) reserves input memory once.
Its [allocator](../../crates/render-module/src/allocator.rs) reuses small
blocks within one instance. The store owns every chunk until teardown.
The trusted caller copies one bounded packet, chooses the mode and supplies
all three identities independently. A successful result encodes the output
offset in the upper 32 bits and length below. Validate both before copying,
then validate the reply through the existing protocol. Zero or a trap is
terminal. The standalone interpreter smoke check grants no app capability.

[Wasmi](../../crates/isolator/src/lib.rs) runs only in a dedicated interpreter
worker. Its build script [in the test suite](../../tests/isolated.sh) embeds the
release module at compile time. The [driver](../../crates/protocol/examples/isolated-check.rs)
supplies a trusted executable path. The child reads at most one bounded
packet, copies the reply and exits. No native rendering fallback.

The separate [XPC fixture](../decisions/169-xpc-raster.md) links the
static isolator into a [test service](../../tests/xpc-raster/service/main.swift).
The [client](../../tests/xpc-raster/client/main.swift) checks the fixed
frame and a second, empty refusal. Neither role links the native engine.
[Local development signing](../../tests/xpc-raster/development.py)
is a separate explicit option for the same synthetic operation.

## Page packets

[Version 4](../contracts/isolation.md#page-packets-v4) uses worker switches
`--page-sheets`, `--page-images` and `--page` for wire tags 1–3 and guest
modes 6–8. The renderer admits 64 KiB of HTML inside the same 1 MiB
payload. Broker wire 3 matches this limit. Wire 2 keeps its 16 KiB cap. Keep the style mask from the trusted
receipt on every pass. The [app bridge](../../crates/protocol/src/page_abi.rs)
returns validated, owned names or a frame. Test it with `sh tests/pages.sh`.
The sealed diagnostic below remains a separate integration step.

## Packaged interpreter

The [client](../../crates/platform-macos/Renderer/Client.swift) starts
before AppKit for the plain diagnostic. The [packaged tab](../../crates/platform-macos/Renderer/PackagedTab.swift)
also runs it on the [reader queue](../../crates/platform-macos/ReaderQueue.swift)
without ordering a window. Only the job holding the verified image can
present it after the Rust ticket check. The [service](../../crates/platform-macos/Renderer/Launcher/main.swift)
owns one connection and consumes three sealed operations in order.
The [job lifetime](../../crates/platform-macos/Renderer/Lease.swift) sends
a read end at each step. The launcher signals the client once the raster
input is closed. Only the launcher can [acknowledge a stop](../decisions/088-active-stop.md)
after reaping the child. Reuse the same deadline through final delivery.
The [ordinary worker](../../crates/isolator/src/main.rs) shares its
[live resident checks](../../crates/isolator/src/resident.rs) with the
study wrapper. See [ADR 083](../decisions/083-packaged-renderer.md).

## Offline page launcher

Run `sh crates/platform-macos/Renderer/build-pages.sh "$service"` with the
new Launcher.xpc path and an existing parent. The [build](../../crates/platform-macos/Renderer/build-pages.sh)
stages the service and ordinary interpreter. The enclosing build supplies
the matching UUID, signs inside out and seals the child and service pins.
The [fixture driver](../../tests/launch-pages/run.sh) shows the exact app
source list and native Rust archive. Keep these sources out of the sealed
package and the default app.

Give each renderer connection one [PageClient](../../crates/platform-macos/Renderer/PageClient.swift).
Issue calls serially off-main, in the order chosen by the session.
Construct `PageCall(id:mode:window:)` using the pending operation and
window. Use a fresh [PageLease](../../crates/platform-macos/Renderer/PageLease.swift)
and call `client.render(call, packet: bytes, lease: lease, until: deadline)`.
Retire the session operation before calling `lease.stop()` on another thread.

Only accepted packets and typed document or layout failures carry
`result.bytes`. Deliver those complete packets to the session's Rust
reader. Report timeout, service loss or renderer failure without bytes.
A cancellation racing a clean exit discards bytes and keeps the actual
receipt. Only `.stopped` attests to a confirmed kill. The connection
cannot recover from a missing receipt or a failed pin.
See [ADR 099](../decisions/099-page-launcher.md) and
[ordinary v4 cleanup](../decisions/151-raster-owner.md). [PageHeld.c](../../crates/platform-macos/Renderer/Launcher/PageHeld.c)
starts the worker suspended and calls the service's check before it sends
the page. See [ADR 236](../decisions/236-worker-contract.md). The private
pending flag transfers only an outstanding wait after synchronous
cleanup expires. It never crosses XPC. The test runner's explicit
`--fixture` service build selects unique compiled roles, debug or
release hosts and, separately, the signed paint control.

Pass `--bound-raster` after the service path for the separate macOS
14.4+ [Foundation build](../decisions/128-bound-raster.md). Only that
build links [BoundRaster](../../crates/platform-macos/Renderer/Launcher/BoundRaster.swift)
and the [launch requirement](../../crates/platform-macos/Renderer/Launcher/BoundHelper.swift)
shared with the [synthetic check](../decisions/104-launch-binding.md).
It omits the confirming owner. Both builds use the same v4 caller,
packet checks and receipt numbers. Keep composition on the default owner.

## Dedicated launcher

The [signed study](../../tests/launch-study/run.sh) starts a separate
XPC launcher and an inherited, single-use tool for each fixed scan or
raster request. [Signing requirements](../../crates/platform-macos/Renderer/Identity.swift)
bind both XPC directions before resume. The launcher writes up to 1 MiB
plus the operation header through
a nonblocking pipe, sharing one deadline with output and reap. The child
reads to EOF before starting work. Only the tool runs Wasmi.
The launcher verifies the tool before every spawn and checks the child exit
and peak memory before returning a result. The client validates exact
bytes, IDs and elapsed time. The styled page adds two v3 discovery
requests and one v2 raster under a second tab identity. The signed
[client](../../tests/launch-study/client/main.swift) sends these packets
via `Study.render`. The [channel](../../crates/platform-macos/Renderer/MessagePipe.swift)
sends only a read end and size through XPC for each bulk transfer. The [launcher](../../tests/launch-study/launcher/main.swift)
compares them against its own signed `.request` files and pipes the received
bytes to the tool. Its `.size` files bound reply allocation. Other CSV
rows use `Study.measure` with just an operation number. `Discovery::write`
checks role constraints even for a serialized request. A separate
[probe build](../../tests/build-probe.sh) checks guest storage denial
inside the three signed workers. See [ADR 049](../decisions/049-launch-study.md)
for the differences from the one-shot service and the remaining limits.

After page reporting, the [test wrapper](../../tests/launch-study/worker.rs)
holds one Wasmi invocation at the [paint checkpoint](../../crates/isolator/src/checkpoint.rs).
Only this child sends progress over a separate private pipe.
The [launcher](../../crates/platform-macos/Renderer/Launcher/Child.c) checks growth,
termination status, usage and both EOFs. The client requests the replacement
separately and checks its complete frame through the original oracle.

Only the combined build runs [tab recovery](../decisions/074-tab-recovery.md)
after this series. The original launcher accepts 34–37 on a separate
scalar method. Its separately pinned replacement accepts only 38.
The request source is the sealed color raster fixture with fresh tab 3
operation IDs. No extra operation accepts packets or a process target.
