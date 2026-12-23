# 109 · Isolation evidence for the two-service page

**Assessment only · 2026-12-22 · `258b29d` · M4 · A03, F02, S01–S03**

Keep [S1–S3](../gates.md#m4-and-m5--shared-isolation) open. Credit each
observation to the build that produced it. Reusing another build's result
would miss changes in caller, tool, container or grants. This costs another
target run whenever the launch path changes.

## Which build runs

- On a clean tree [make browser](../../Makefile) copies the release Reader
  (top-level Swift and `libbrowser.a`) and signs it ad hoc with App Sandbox.
  The workspace build produces other artifacts separately. No page session,
  XPC services or tools ship in this bundle. [S1 host](../progress.md#desktop-shell-evidence)
  covers six external denials at launch and after self-test with positive
  controls on this offline app only. [isolated-browser](../../crates/platform-macos/Renderer/package.sh)
  adds the sealed launcher diagnostic only.
- [composition-test](../../tests/composition/run.sh) builds a separate
  arm64 macOS 14+ fixture app. The Swift host defines `PACKAGED_RENDERER`
  and `PAGE_COMPOSITION`. Both services define `PACKAGED_RENDERER`.
  Ad hoc pairing uses the reader's identifier plus a build UUID. No profile
  is opened, but the identifier does not establish a separate container.
  [signed-composition-test](../../crates/platform-macos/Pages/signing.sh)
  uses the separate `.signedpages` namespace, both flags and
  `LOCAL_DEVELOPMENT` in all three Swift processes. Each service also
  requires the Apple chain, pinned development leaf and team from its seal.
  The [wrong-leaf control](../progress.md#local-development-identity)
  used the sealed diagnostic.
- Both compositions sign inside out with hardened runtime. The app pins
  each service by ID and CDHash. Services require the paired caller before
  resume and [check](../../crates/platform-macos/Renderer/Identity.swift)
  each nested tool by ID and CDHash before launch. The [package check](../../tests/composition/verify.py)
  checks all five signatures, grants, pins and pairing. The app and both
  services have **App Sandbox only**. The two tools add **inherit** and
  share their respective parent's sandbox. No network grants.

## Five roles

The middle column describes source controls. The last column identifies
recorded Apple Silicon macOS 27.2.1 runs. **Separate** means a different
executable or harness. Neither composition ran access probes.
[ADR 129](129-composition-access.md) adds a later, instrumented build
for the five roles and two receiver checks. Keep its evidence separate.

| Process | Responsibility and limits | Observations and limits of evidence |
| --- | --- | --- |
| Browser | [Driver](../../crates/platform-macos/Pages/Driver.swift) runs one fixed tab off-main with `session` + `protocol/page-abi`. It drains copied effects, matches document and operation, releases the broker before first raster and rechecks the requested window through Rust. | [Both compositions](../progress.md#signed-page-composition) matched two 1024 × 256 bands (2,097,152 RGBA bytes), URL, title, five fetches, local 404, three typed failures, mask 3 on both scans and raster, Back and an ignored success held across Stop. No AppKit delivery or active cancellation. |
| Broker.xpc | [Service](../../crates/platform-macos/Broker/Service/BrokerService.swift) admits one connection, increasing opens, 32 owners including releases, one exchange per owner. [Pool](../../crates/broker/src/pool.rs) allows 16 children, eight per origin. Caller lease and 35 s exchange deadline. Client allows 5 s for checked release. | Signed page delivery exercised the normal service. [Separate broker controls](../progress.md#broker-service) enabled `BROKER_CHECKS`, checked six denials, mismatches, two tabs, early and partial Stop, expiry and reuse. |
| Controlled | [Package](../../crates/platform-macos/Broker/package.sh) copies the `public-broker` example. [Wire 3](../../crates/broker/src/ipc/child.rs) uses live intent with [memory peers and fixture trust](../../crates/broker/examples/controlled-broker.rs). One document, 32-byte headers, 8 KiB URLs, 64 references up to 256 bytes each, 64 KiB HTML or CSS each, 1 MiB delivered bodies total. | Redirect, policy and failure cases used synthetic DNS and TLS. Separate `--checks` substitutes [checked-public](../../crates/broker/examples/checked-public.rs) for six denials. The observed held child disappeared within 2 s of caller loss. Its wait status was unknown. |
| Launcher.xpc | [One owner](../../crates/platform-macos/Renderer/Launcher/PageService/main.swift), rising operations, one 5 s call. [C receiver](../../crates/platform-macos/Renderer/Launcher/PagePacket.h) checks read pipes, 32-byte v4 header, IDs, mode, 13 B–1 MiB payload and EOF. One fresh child per scan or band. Reply bounded by role, then by trusted window in the app. | [Separate v4 run](../progress.md#offline-page-launcher) covered invalid packets, mismatches, maximum frame, two confirmed active stops and reuse. Six service denials came from the [launch study](../progress/2026-12-22-isolation.md#launcher-access-checks). |
| Raster | [Build](../../crates/platform-macos/Renderer/build-pages.sh) embeds the fixed Wasm module with `embedded` only. [Wasmi](../../crates/isolator/src/lib.rs) rejects imports, limits a fresh store to 192 MiB linear memory and 500 million fuel. Darwin sets zero file growth and 3 CPU seconds, checks 256 MiB peak RSS and 5 s wall. | Separate study wrappers denied six external operations but [saw a shared empty marker](../progress/2026-12-22-isolation.md#launcher-storage-controls). Probe guests refused seven operations. The [standalone cost study](../../benchmarks/page-cost.md) measured 0.314 CPU s and 96.3 MiB peak RSS at 64 KiB HTML on Mac. Later 128 KiB windows exhausted fuel. |

The [broker pipe](../../crates/platform-macos/Broker/BrokerPipe.swift)
allows 16 writers per sender and the [renderer pipe](../../crates/platform-macos/Renderer/MessagePipe.swift)
two. Each bulk XPC transfer requires exact EOF. The child broker pipe
instead carries successive length-delimited exchanges. The 1 MiB v4
payload must fit framing and names as well as delivered bodies.
[Replies](../../crates/session/src/wire.rs) allow 64 names of up to 256
bytes per scan or a 2048 × 2048 maximum window with 16 MiB RGBA,
512 title bytes and 64 KiB hit data. These limits apply per message.

## What still blocks activation

1. **S1.** Verify file and profile read/write, loopback connect and bind
   with positive controls on the intended five roles. Review frameworks,
   other services, descendants and cross-document metadata. Both
   [broker](../../crates/broker/src/ipc/launch.rs) and
   [renderer](../../crates/platform-macos/Renderer/Launcher/Process.h)
   spawn by path with empty environment, cwd `/`, private pipes, null
   stderr and Darwin close-by-default. Prove the verified tool remains
   protected through spawn. [Local signing](086-production-launch.md)
   alone cannot do that. Test outbound authority separately before use.
2. **S2.** XPC decodes handles before dispatch. FIFO direction and EOF
   cannot establish descriptor provenance. Test foreign, stale, malformed
   and oversized calls on both actual connections before allocation or
   mutation. [BrokerCall.receive](../../crates/platform-macos/Broker/Receipt.swift)
   checks the original call before reading, but [finish](../../crates/platform-macos/Broker/Client.swift)
   checks current ownership afterwards. [session_broker](../../crates/session/src/ffi/input.rs)
   can copy a bounded success before [Load](../../crates/session/src/load.rs)
   checks the ticket. Move freshness checks ahead of those copies and
   verify no stale grants, history or pixels. Retain the final commit check.
   [ADR 111](111-broker-freshness.md) addresses the Rust session check
   after this review. The [Swift reader](097-broker-service.md)
   now checks call ownership independently. Verify both in the signed app.
3. **S3.** Exercise active Stop and caller loss through the driver during
   I/O, decode and paint. The synchronous driver waits for the broker
   and uses a default renderer lease with no exposed Stop handle.
   Verify wait status, slot recovery and manual retry.
   Broker [cleanup](../../crates/broker/src/ipc/launch/process.rs)
   polls for 250 ms per termination attempt and can quarantine a slot.
   Launcher `wait4` can block after kill beyond the publication deadline.
   Measure below, at and above [each ceiling](../../SPEC.md#security)
   with concurrent tabs in one shell, including CPU, peak RSS, child
   allocations, IPC and host copies. [Serial accounting](../progress.md#signed-page-resources)
   and [paired clients](../progress.md#concurrent-signed-pages) used other
   builds. Neither measured this composition or enforced live aggregate limits.

[ADR 097](097-broker-service.md) implemented the parent and wire changes
planned in [ADR 093](093-live-broker.md). Only [make network-child](../../tests/network-child.mk)
selects both `--features network-child` and `--cfg network_child`. The [dormant driver](../../crates/broker/src/live.rs)
uses different trust, resolver and I/O. Its presence in unit tests gives
no signed N2–N3 evidence. M2, B6 static, [pre-trial review](102-trial-review.md#still-blocking-a-trial)
and S04 remain separate. Public loading, scripting and distribution
stay disabled.

**F02 history follow-up.** The [navigation test](../../crates/session/tests/navigation.rs)
requires the active address to retain its query. At the reviewed revision
the [session](../../crates/session/src/history.rs) also retained it for
Back and Forward. The [follow-up](095-page-session.md#query-history)
omits those entries from both traversal stacks. The session makes no
profile writes. Review automatic visits and diagnostics separately at
integration without changing privacy defaults.
