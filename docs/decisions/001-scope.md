# 001 · Own the rendering engine and target macOS first

**Proposed · 2026-12-21 · [G1–G4 and scope](../../SPEC.md#goals)**

## Context

The project has two success criteria. An ordinary workday should be possible
in the application, and the project should implement the algorithms that turn
HTML and CSS into an interactive document. Those goals mature at different rates.

## Decision

Build a Rust core and target Apple Silicon macOS first. Use AppKit for native
controls with a narrow boundary around native object ownership. Keep platform
types out of document algorithms. Own parsing, style, layout, display lists,
input and scheduling. Reuse text shaping, raster primitives, TLS and an embedded
JavaScript runtime. Use WebKit for a separate everyday path.

## Alternatives

- A WebKit-only application could reach daily use sooner but would leave the
  document algorithms outside this project.
- Writing a VM, cryptography and font stack would delay readable pages and
  introduce additional maintenance and safety obligations.
- A portable window toolkit could ease a later port. The initial host needs native
  WebKit embedding, menus, accessibility, shortcuts and file dialogs on one OS.

## Consequences and review

Native bindings and packaging need early validation. Before M1, compare a Rust
binding layer with a small native host for focus, ownership and build complexity.
Revisit the host choice if it leaks native types into the engine or a second
platform becomes a goal. No dependency or version is selected by this record.
