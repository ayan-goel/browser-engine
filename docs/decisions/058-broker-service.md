# 058 · Signed offline broker service

**Test only · 2026-12-22 · M4 · A03, F01–F04, N01–N02, S01–S03**

[ADR 061](061-broker-pictures.md) extends this original build with images,
a separate caller and tab configuration, and service access checks.

[ADR 082](082-broker-stdio.md) extends the child launch and tests an
inheritable writer in the standalone service.

[ADR 090](090-broker-lease.md) extends the original request envelope
with a caller pipe and deadline and supersedes the cancellation and
disposal behavior below.

The [host](../../tests/broker-study/client/main.swift) and
[service](../../tests/broker-study/service/main.swift) have distinct local
identities and only App Sandbox. Apply [ADR 050](050-launch-identity.md)
to both peers before resuming XPC. The caller pins the service identifier
and CDHash. The service pins the caller identifier and signed build UUID.
Before **every** admitted exchange, verify the fixed controlled example's
identifier and CDHash with strict validation and no network access. Only
that tool inherits the service sandbox. Negative builds change one pin each.

Keep [Tab](../../crates/broker/src/ipc/host.rs) in the service and give
it sole ownership of the example's [v2 pipes](047-broker-receipts.md).
Launching in the client would put the broker under the host's sandbox.
Reimplementing the protocol in Swift would duplicate the URL, budget and
failure checks. This design costs another process and a bounded copy.
The service bridges one Rust tab through [three functions](../../tests/broker-study/service/Study.h).
The lock covers creation, exchange and disposal. Only the service provides
the path. Each reply owns its bytes. Invalidation releases the tab and
ends the service. A pending exchange may finish before this cleanup.

One connection takes at most 32 admitted operations for tab 7. The separate
XPC serial includes local denials. Invalid tab, zero generation, duplicate
serial, excess or unknown operation consumes no serial. The Rust tab
checks increasing document generations and controls the pipe sequence.
No XPC request takes a URL, body, path, credentials or descriptor.
Allow 64 URL bytes and 2,048 body bytes per reply, sufficient for the
compiled HTML and CSS. Refuse excess without truncation. Errors carry
no data. Include cold setup and validation in the first five-second wait.
Stop before a fetch and injected cancellation during a synthetic TLS read
both retire the document. There is no concurrent XPC interrupt.

Trust the unchanged temporary build. The original archived reply was
decoded before length checks. [ADR 067](067-bounded-pipes.md#broker-transfer)
replaces both Data arguments with a read end and two lengths.
A build UUID can be copied, and static verification and spawn are separate.
No production identity, launch atomicity, descriptor audit, native access
denial, storage isolation, concurrent tabs or public traffic demonstrated.
[ADR 036](036-broker-authority.md) and all [gates](../gates.md) still apply.
