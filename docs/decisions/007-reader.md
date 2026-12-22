# 007 · Rust reader behind a native macOS host

**Adopted for M1 · 2026-12-21 · [M1 contract](../../SPEC.md#m1-implementation-contract)**

## Context and choice

The offline reader needs deterministic geometry tests and actual macOS font
metrics. A pure Rust window would require a separate native view bridge for
WebKit later. A Swift host can own both kinds of view and handles AppKit object
lifetimes, focus and menu dispatch directly. Keep all document algorithms in Rust.

Compile the reader as a static library. Each view owns a single opaque reader
handle. Events are synchronous on the UI thread. Measurement borrows a temporary
C string. Rust owns the returned UTF-8 JSON snapshot until the host copies and
releases it. Test null rejection and independent snapshot lifetime. An AppKit
view never receives an address into the DOM. Use one font resolver for measurement
and drawing. Prefer Georgia and Menlo, with a system fallback.

## Alternatives and costs

The alternative Rust bindings would spread native ownership and Objective-C
callbacks through the first executable. A binary buffer protocol could avoid
encoding and copying every run on scroll, but complicates lifetimes. Revisit
JSON when profiling larger documents. Use the platform text rasterizer instead
of shipping another font stack. Exact pixel comparisons must pin OS, font,
appearance and scale. Rust layout tests use fixed advances instead.

The two immutable resources are compiled into the static library. URL parsing
and normalization use the url crate. Only an exact allowlist lookup yields
bytes. No path is opened on disk and no networking is linked into the engine.
This is a controlled fixture design. Keep it separate from arbitrary browsing.
