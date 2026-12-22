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

## Combined client

Keep [the broker](061-broker-pictures.md) and
[launcher](062-renderer-requests.md) as sibling XPC bundles with
independent CDHash pins in the test client. Each service verifies
the client build and its own tool separately. Share only the fixture
tab and document numbers and the external denial controls. The broker
never receives renderer packets. The renderer never sees URLs from
the service or requests a fetch.

Build the client separately from the smaller launcher study. It adds
a Rust static library and a second signed service but keeps the original
negative controls intact. Compare each outbound packet to the signed
fixture only after assembling it. The drawing and link bytes must match
before the final receipt is accepted. There is no fallback to playing
the stored request when assembly fails.

The portable test loads the two adapters in one trusted Python process.
It checks the same C interfaces and uses real disposable Rust children.
This costs two additional library builds and cannot reproduce XPC,
macOS signing, timing or App Sandbox. Do not use it as Mac evidence.

## Presentation

Retain the checked URL and raster as one Rust value. Expose only
immutable slices after final acceptance and retire them together before
the next exchange. A serial host must copy them before returning the
owner or making another call. Keeping the owner alive costs a full
frame during this handoff but avoids a second interpretation of raw
wire bytes in platform code. Only the signed page study archive links
the browser library with the adapter.
