# 009 · Compute fixture styles independently of layout

**Adopted for M3 fixtures · 2026-12-21 · [R05–R06](../../SPEC.md#rendering)**

## Context and decision

The reader currently chooses styles during traversal. Testing the cascade through
line breaks would conflate parsing, inheritance and font metrics. Expose a Rust
pass over an immutable document. Return owned computed styles keyed by element
handle so tests and future layout can inspect the same values. Keep the M1
reader independent while M3 is under development.

Tokenize CSS in the engine. Resolve linked sheets synchronously through a
caller-supplied lookup of compiled fixture text. The caller owns the allowlist
and any base URL normalization. No CSS syntax triggers another kind of lookup.

[ADR 025](025-raster-ipc.md) extends this lookup to borrowed, driver-supplied
synthetic sheets for the lifetime of one style pass. The reader keeps its
compiled lookup. The offline worker charges each occurrence separately.

## Alternatives and consequences

A third-party parser would move syntax recovery outside the engine. Folding
style matching into layout would save the map but repeat matching during
reflow. Full recomputation uses additional memory and scans rules for each
element. Retain it as an oracle when evaluating incremental updates. Review
matching costs, resource budgets, cancellation and the static lookup contract
before considering inputs beyond controlled fixtures.
