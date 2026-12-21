# 003 · Build an observable CPU rendering pipeline first

**Proposed · 2026-12-21 · [R01–R09](../../SPEC.md#rendering)**

## Context

A wrong line break can be caused by a malformed tree, an incorrect style, font
metrics or a coordinate conversion. A final screenshot alone rarely identifies
the responsible stage.

## Decision

Start with an in-memory site, pinned fonts and one document owner. Keep tokens,
DOM, styles, fragments and display commands inspectable. Rasterize on the CPU
before introducing a GPU backend. Preserve full recomputation for comparisons
with incremental updates. Use bounded responses and deterministic input replay.

## Alternatives

Starting with public sites would make results depend on network and content
changes. Drawing directly during layout would couple geometry to output and
complicate hit testing. Starting with GPU tiling or parallel style calculation
would add synchronization before any bottleneck is measured.

## Consequences and review

Extra representations consume memory and CPU rendering may miss frame targets.
Measure each stage and peak memory. Introduce acceleration only when a repeatable
profile identifies the limiting stage and the candidate passes the same reference
and interaction tests. Keep the observable intermediate contracts.
