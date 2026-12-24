# 169 · Embed the interpreter in a paired XPC service

**2026-12-22 · Opt-in offline proof · M4 · A03, R08–R09, S01–S04**

The [page path](092-page-path.md) needs both a known executable and
a fresh disposable worker. The [bound](128-bound-raster.md) and
[ordinary](151-raster-owner.md) services provide different parts of
that contract. For one synthetic operation, remove the second executable
lookup entirely. Let macOS manage an application XPC service containing
the interpreter. Leave both existing paths and all gates unchanged.

## Two signed roles

Build only the [offscreen pair](../../tests/xpc-raster/run.sh).
Give each variant a [fixed UUID](../verification.md#effects-on-the-mac) and
distinct app and service identifiers. Until 2026-12-24 each build was new.
Sign the service first and seal its exact CDHash in the app. Retain
only App Sandbox in each signature. Check each signed role, its direct
links and the paired requirements before starting the client.

Use the [existing builders](../../crates/platform-macos/Renderer/Identity.swift)
with the test identifier compiled in. Install Foundation's
[connection requirement](https://developer.apple.com/documentation/foundation/nsxpcconnection/setcodesigningrequirement(_:))
on each end before resume. The service requires the app identifier
and its signed StudyBuild UUID. The client requires the service
identifier and the complete CDHash from its own signed metadata.
Never take a pin from the message. The macOS 27.2 SDK's public
NSXPCConnection.h describes invalidation for nonmatching messages.
These checks apply to messages and cannot establish kernel selection
before service entry. No launch constraint or mismatch run here.

As in [ADR 161](161-service-seal.md), an exact reverse CDHash would
create a signing cycle. The UUID can be copied and ad hoc signing
does not identify a publisher. Assume a private trusted build unchanged
through execution. No [team identity](168-team-seal.md) or account use.

## One fixed invocation

Use the existing [static bridge](../../crates/isolator/src/host_probe.rs)
and [Wasmi store](../../crates/isolator/src/lib.rs) for v2, tab 1,
document and operation 3. The sole XPC method takes a reply block.
The service constructs the request locally. No client-selected bytes,
paths, descriptors or IDs. The normal isolator graph omits the native
engine. Check that the full release guest occurs once in the service
and never in the client. Wasmi rejects any import before instantiation.
No native fallback, helper lookup or retry.

Reserve the connection and spend the operation before any guest work.
Keep both reservations for the activation even after failure. Verify the
[complete drawing](../../tests/macos/FixtureFrame.swift) independently
at the client. A second call on that connection must return the explicit
spent status, the same activation UUID and zero bytes. The UUID checks
continuity within this trusted fixture only. A transport error or a
freshly activated service cannot satisfy the control. One five-second
monotonic client deadline covers both replies. Foundation decodes the
reply before the client checks its length. Fixed inputs and trusted
peers are essential here.

The separate [development variant](175-signed-xpc.md) adds a
responsible constraint, signed caller check and client preflight.

## Lifecycle limits

The SDK's xpc_main(3), Runtime Management, describes system-managed
inactivity and exit. A reply does not establish exit or readiness of
a fresh worker. The [earlier host experiment](../progress/2026-12-21-launcher.md#one-shot-signed-renderer)
measured 10.06–10.10 s after relaunch, beyond the worker deadline.
No relaunch measurement in this study. A spent service can remain
resident. A timeout abandons the client result without stopping work.

Wasmi fuel and guest memory limits give no evidence of native CPU,
peak memory, file limits, storage confinement, cancellation or terminal
accounting. Keep fresh workers mandatory. Neither this proof nor the
earlier host result satisfies the [shared gates](../gates.md#m4-and-m5--shared-isolation).
See [reproduction](../verification/renderer.md#embedded-xpc-raster) and
[observations](../progress.md#embedded-xpc-raster).
