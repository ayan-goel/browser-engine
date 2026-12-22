# 013 · One browser engine

**Adopted by owner direction, 2026-12-21 · G1–G4, M2–M6**

The same Rust pipeline must explain every page. A separate compatibility
renderer reached live browsing sooner but bypassed the algorithms under study.
Retire that executable, its privileges, engine switching and comparison tests.
Keep prior data untouched. Verify against independent fixture expectations and
standards tests. Live browsing is unavailable until the new isolation gate passes.

| We implement | Allowed boundary |
| --- | --- |
| URL processing, resource scheduling, HTTP, TLS 1.3 protocol and record framing | OS sockets. Audited primitives and certificate validation only, initially evaluate ring and webpki. Never implement cryptographic primitives. |
| HTML, DOM, CSS, layout, display lists, hit testing and paint | macOS windows, input and graphics presentation |
| TrueType/OpenType parsing, glyph rasterization, Latin shaping | Complex shaping may use rustybuzz |
| PNG, GIF, JPEG | Optional WebP and AVIF libraries |
| Renderer confinement only | [Wasmi inside the signed worker](039-wasmi.md), no imports, WASI or JIT |
| DOM bindings, events, jobs, timers, forms and fetch | QuickJS with rquickjs |

QuickJS provides per-runtime memory and stack limits plus an interrupt callback.
rquickjs exposes these controls to Rust without making us write a VM or a
general-purpose C interface. A native runtime adds build and memory-safety risk.
Use a separate constrained process and independent watchdog. Revisit Boa if
interruptibility, maintenance or target builds fail verification.

At adoption the reader used platform glyph measurement and drawing, a URL
dependency and JSON snapshot serialization. The [resource crate](016-resource-boundary.md) replaced the URL library.
The [compositor](021-cpu-paint.md) and [frame contract](../../SPEC.md#rendering)
replace native page text rendering and JSON snapshots. No external library may become a substitute HTML, CSS, layout or paint engine.
The [previous decision index](https://github.com/ayan-goel/browser-engine/blob/ff739d5/docs/decisions/README.md)
preserves the original rationale. This decision supersedes the dual-host,
external decoder and platform font choices in 001–005 and 007–008.
