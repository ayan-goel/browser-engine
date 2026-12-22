# 061 · Image receipts and broker service access

**Test only · 2026-12-22 · M4 · A03, F01–F04, N01–N02, S01–S03**

Extend [ADR 058](058-broker-service.md) to the three images referenced by
[color.html](../../tests/fixtures/color.html). Use fixed actions in the
existing XPC envelope. The service resolves each reference through the
same Rust tab as the stylesheet. Return the media observed in the receipt.
The client compares that status, the complete canonical address and the
complete body against its own signed fixtures. This costs three serials
and three extra fixture copies. It preserves the reply limits and leaves
no caller-controlled resource name, address or content on the request.

The default build still admits only the broker study client on tab 7.
The [page build](../implementation/network.md#signed-offline-broker)
admits only the launcher study client on tab 2 so the broker and renderer
can share an operation identity. Keep UUID checks and both nested signing
identifiers fixed. Accepting both clients at runtime would widen the
service's authority. Separate build switches can drift, so the Swift
service must pass its fixed tab to Rust at startup. A mismatch refuses
the session before the first request.

Reuse the [launcher access checks](049-launch-study.md#external-access-checks)
in both service builds. A separate [driver](../../tests/broker-study/check.py)
owns fresh external files and an IPv4 loopback listener through signing
and execution. Require a successful Swift control first, then six explicit
permission errors in the service before opening the tab. This adds work
to the cold deadline. It establishes denial only for those operations in
the service. The controlled child retains its original entry point and
sandbox inheritance. Direct child access, storage, descriptor and
concurrency checks remain open. [ADR 036](036-broker-authority.md) applies.

## Direct child controls

Revision 0.36 adds a [dedicated example](../../crates/broker/examples/checked-broker.rs)
around the original in-memory peer for the two signed studies. The build
driver supplies its own fresh control directory and loopback port while
compiling. The compiled tool must first succeed on all six operations in
the unsigned control role. The driver observes its connection. The service
then inherits no additional rights and verifies a signed copy of the tool
before launch. Each tool must receive six permission errors before accepting
any document message. A missing endpoint or inconclusive result ends the
process. The driver checks for further connections and file changes.

This costs a per-run build of the wrapper. It keeps the controlled protocol,
the ordinary example and the isolated transport unchanged. No document can
select an endpoint. This test only covers the two external files and IPv4
loopback under the offline sandbox. It cannot qualify a broker carrying an
outbound entitlement.
