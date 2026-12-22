# 063 · Controlled page host

**M4 experiment · 2026-12-22 · A03, B06–B09, F02, N01–N02, S02**

Combine the [controlled broker](058-broker-service.md) and
[disposable renderer](049-launch-study.md) through a host-only
[test adapter](../../tests/page-study/bridge.rs). Keep its Rust state
behind one synchronous C interface. Build it separately from the browser
to exclude test actions and synthetic receipts from normal use.

A single owner prevents a response from advancing a different connection.
Start with the compiled document action. Alternate resource deliveries
and discovery replies. Require the exact known references before each
fetch. Use [the ordinary receipt validator](060-document-receipts.md)
and preserve tab 2 and document 1 throughout. The fixture has one redirect,
one sheet, three images, one local 404 and a final frame. Accept only the
known media and exact final URLs. Each exchange consumes the previous
expectation. A wrong or repeated action ends the experiment.

A fixed action set lets both services keep URLs and paths out of their
incoming control messages. It also means this test cannot demonstrate
arbitrary links, public transport, browser navigation or production
identity. Check XPC envelopes in the client, verify the complete frame
against the build reference and release the temporary page after use.
The Rust adapter alone cannot establish process isolation or sender identity.
