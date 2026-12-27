# M4 internal review of interpreted rendering

**2026-12-21 · f7572a4 · A03, F01–F04, N01–N02, S01–S04 · Public use blocked**

The observed empty-filename channel is **materially closed to the fixed
interpreted guest**. It has private memory and no way to ask the host for
filesystem operations. The native wrapper can still see container state.
[ADR 038](decisions/038-renderer-storage.md) keeps the native check open.
[ADR 039](decisions/039-wasmi.md) approves only the interpreter. Neither
result proves containment of the signed application or its broker.

**Follow-up on 2026-12-22.** The [dedicated launcher](decisions/049-launch-study.md)
now verifies identity mismatches and controlled access denials while
replaying the full styled fixture. All three second-tab children required
native access and guest denial for a launcher-owned marker. Production
identity, integration and broker containment remain open. The following
assessment describes the original snapshot.

## What the controls establish

- **Native process.** The [signed fixture
  worker](progress/2026-12-21-containment.md#worker-storage-probe) hit SIGXFSZ on growth. A second
  process reopened the empty name. The [six permission
  denials](gates.md#m4-and-m5--shared-isolation) cover external synthetic
  document and profile opens for read/write, loopback connect and bind under
  that identity. They say nothing about access inside its own container.
- **Guest authority.** The [build](../tests/isolated.sh) separates the normal
  module from the denial module. The [host](../crates/isolator/src/lib.rs)
  embeds local bytes, validates the module, rejects **every** import before
  instantiation and uses an empty linker. Each call consumes a fresh machine
  with bounded memory and fuel. The
  [guest](../crates/render-module/src/lib.rs) retires its input slot on use.
  No native retry. This assumes trusted build inputs, interpreter, wrapper
  and caller. The [pipe entry](../crates/isolator/src/main.rs) chooses
  the mode and nonzero IDs separately from stdin. The caller must pin the
  executable and check the copied reply before publication.
- **Known file.** The [native control](../crates/isolator/src/probe.rs)
  exclusively creates an empty marker, checks metadata, opens it and verifies
  no sibling before and after guest calls. Two instances coexist and run in
  turn, followed by a replacement. Each must report all seven `Unsupported`
  results for metadata, read open, write open, sibling creation, enumeration,
  connect and bind. These are Rust Wasm stubs. Missing files, refused connections
  and timeouts fail the probe. It establishes no kernel denial.
- **Independent checks.** [Prior signed
  results](progress/2026-12-21-containment.md#guest-storage-denial) cover 11 refused imports, memory
  separation and fuel exhaustion. The [pipe
  driver](../crates/protocol/examples/isolated-check.rs) cancels v1 and
  verifies replacement text. The [color
  test](../crates/protocol/tests/support/color.rs) checks two 1024 × 1800
  frames against the same engine in process, all 7,372,800 RGBA bytes per
  frame and hit results across the return link and adjacent rows. This is one
  fixture and one viewport.
- **Integration.** The [controlled HTTPS
  run](../crates/protocol/tests/support/pipeline.rs) uses a scheduler and
  memory TLS peers in the driver, two v3 guest scans, one sheet, three images
  and one local 404 before v2 raster. The [private broker
  example](../crates/broker/examples/controlled/checks.rs) separately checks
  redirected delivery over pipes. At this revision the comparison does not
  exercise that broker process.

## Findings that block sign-off

- [ ] **S1–S3, B5 · Signed launch.** The [XPC service](../tests/macos/xpc/main.swift)
  calls [Wasmi](../crates/isolator/src/host_probe.rs) for a 320 × 240 fixture.
  It can accept repeat calls and checks `Data` size after decoding. Its
  [client](../tests/macos/ChildChecks.swift) checks selected fields and a
  pixel, compares recovery bytes and waits up to 15 seconds for a reply.
  [Interruption evidence](progress/2026-12-21-containment.md#signed-host-isolation) leaves caller
  identity, fresh process, preallocation limits and clean exit unverified.
  Require the full [frame validator](../crates/protocol/src/raster/frame.rs),
  [Darwin limits](../crates/protocol/src/bin/fixture-worker/limits.rs)
  and [independent supervision](../crates/protocol/src/supervisor.rs)
  or equivalent evidence on the actual path. Verify zero file growth,
  3 CPU seconds, 5 seconds of wall time and 256 MiB sampled resident memory.
  Sampling can miss peaks. The [existing sampler](decisions/035-worker-limits.md#production-constraint)
  calls a private Darwin API. Require a supported whole-process control
  before production use.
  **Update.** The [one-shot service](progress/2026-12-21-launcher.md#one-shot-signed-renderer)
  now refuses repeat calls, exits after each reply and passes the full fixture
  comparison and six denials in each painting process. Relaunch takes about
  10 s, so this launch path cannot meet the 5 s deadline. Caller identity,
  preallocation limits and Darwin limits remain open.
- [ ] **S1 · Storage.** Repeat known-marker and creation checks across
  overlapping launches, cancellation, crash and restart on the target.
  Keep the native positive control. Verify OS denials separately under each
  signed identity, including the broker. Inspect signatures, dependencies,
  inherited descriptors, descendants, services and pipe ownership. Confirm
  only the interpreted path handles every untrusted discovery and render
  operation. Keep native rendering restricted to trusted fixtures.
- [ ] **N3, S2 · Timeout handling.** Reproduced through private pipes on
  Linux. [ADR 042](decisions/042-broker-ipc.md) calls for retirement on
  timeout. The [buffered expiry test](../crates/broker/src/ipc/tests.rs)
  covers the five-second pipe watchdog. A shorter driver timeout reaches
  the catch-all in [load](../crates/broker/src/ipc/child.rs) as a generic
  failure. The [host](../crates/broker/src/ipc/host.rs) retains that
  generation on subresource failure.
  1. Use [Tab and serve](../crates/broker/src/ipc/mod.rs) with one child,
     tab and document 1, fresh [memory peers](../crates/broker/tests/support/mod.rs)
     and distinct DNS IDs per hop. Accept a 200 HTML response at
     `https://fixture.test/color.html`.
  2. Fetch `stall.png` as an image with [Fault::StallTcp](../crates/broker/tests/support/stream.rs).
     The driver returned `Io(TimedOut)`, dropped the stream and sent no GET.
     The pipe caller received `Failed`.
  3. Fetch `color.css` as a sheet with a normal 200 CSS response. The same
     generation returned the exact body. Expect `Stale` instead. Preserve
     the timeout distinction end to end, retire both endpoints and add this
     regression beside the [404 control](../crates/broker/examples/controlled/checks.rs).
     An ordinary missing image should leave the document usable.
- [ ] **B2, B6, S2 · Commit identity.** The child retains the accepted
  redirect base. [Delivery](../crates/broker/src/ipc/mod.rs) carries only
  media and bytes. V1 cannot tell chrome the final path or distinguish a
  certificate failure from most other failures. Before shell integration,
  bind the checked final URL and typed outcome to the active generation.
  Reject late, malformed, unauthorized or cross-role replies without
  changing history, grants or pixels. Commit the final address with the
  prepared frame. Exercise stop, replacement and a delayed older reply.

## Network review and remaining evidence

- [ ] **N2 · Origin and route.** [Origin](../crates/resources/src/origin.rs)
  checks scheme, canonical host and effective port. [GET plans](../crates/resources/src/request.rs)
  strip fragments on the wire and repeat exact origin checks for children
  and redirects. [Address exclusions](../crates/resources/src/address.rs)
  apply to literals and every answer. They reject private, loopback,
  link-local, mapped IPv6 and 6to4 addresses. The name check also blocks
  single labels and local suffixes. [Paired DNS](../crates/resources/src/dns/mod.rs)
  requires matching alias paths and selects A before AAAA. The
  [driver](../crates/broker/src/driver.rs) compares the connected endpoint
  with the numeric pin before writing any TLS bytes. The
  [driver tests](../crates/broker/tests/driver.rs) show zero connections
  for a denied second family and zero writes on peer mismatch. A
  [changed redirect answer](../crates/broker/tests/driver/lifecycle.rs)
  cannot reuse the old pin. The named driver refuses literals before DNS.
  [ADR 052](decisions/052-special-addresses.md) subsequently compared both
  IANA registries and added four exclusions and range-edge tests.
  Verify resolver selection, query freshness, source, numeric peer and
  original TLS name together on the target. Synthetic IDs and supplied
  replies provide no resolver authentication.
- [ ] **N2–N3 · TLS and policy.** [Exchange](../crates/transport/src/lib.rs)
  uses the pinned numeric endpoint and original hostname. It emits GET
  after authentication and requires authenticated closure plus stream EOF
  before broker completion. The [certificate code](../crates/tls/src/certificate.rs)
  checks server usage, chain, time and DNS name. The controlled path uses
  explicit DER. The [Mozilla snapshot](decisions/040-tls-interop.md) is a
  separate choice. Rejecting a fixture chain under it supplies no positive
  public-chain evidence. Keep the test peer and its root out of normal builds.
  [Ticket tests](../crates/tls/tests/application.rs) check discard through
  eight and rejection at nine. No resumption or early data. Review trust
  updates, revocation, clock policy, protocol state, advisories and
  dependencies independently before use.
- [ ] **N3 · Content.** [Static policy](../crates/resources/src/policy.rs)
  checks complete framing, role-specific types on 200 and same-origin
  redirect locations. It discards [bounded metadata](decisions/041-inert-metadata.md)
  only on 200. Unknown restrictions, cookies and downloads remain blocked.
  [Discovery](../crates/protocol/src/render/discover.rs) rejects base and
  HTTP-equivalent directives. Require policy checks before scheduling,
  including Fetch, CSP and mixed content. Test cancellation during decoding,
  failed and redirected byte charges, no persistent cache and slot recovery.
  One scheduler per child cannot enforce global or per-origin limits across
  children. Verify aggregate admission, CPU, copies, IPC and peak allocations.

## Test policy and decision

The [child](../crates/broker/src/ipc/child.rs) admits only controlled
`https://fixture.test:443` navigation. The [example](../crates/broker/examples/controlled-broker.rs)
supplies compiled responses and a fresh test peer per hop. The
[scheduler](../crates/resources/src/broker/mod.rs) denies live intent.
Use [synthetic controls](verification.md#test-environment) with temporary
profiles, pinned fixtures and memory transports. Keep probe operations,
test roots and the reference peer outside the app. Never invoke the
[inactive adapter](decisions/037-controlled-connector.md#inactive-socket-boundary)
or make a production exception for a test. See the [review run](progress/2026-12-21-review.md#interpreted-renderer-readiness)
for exact scope and unrun checks.

Keep [ADR 036](decisions/036-broker-authority.md) inactive. M3 has controlled
acceptance. M2 and the [M4 checks](gates.md#before-adding-network-privilege)
remain prerequisites. Record N2–N3, S1–S3 and B6 static through the real
signed workflow before claiming M4. Only a separately sandboxed broker is
eligible for DNS and deliberate public HTTPS document GETs with same-origin
CSS and images.
Keep the shell, renderer and script worker offline. No credential transfer,
submissions, downloads, public scripts, fallback or automatic retries.
Preserve privacy defaults. The [later script approval](decisions/272-inline-script-policy.md) leaves M4 static.
Distribution requires S04 and owner approval.
