# 091 · Compact computed edges

**Offline fixtures · 2026-12-22 · M6 · R05–R06, S03, V01–V03**

## Decision

Replace the per-field storage in [ADR 085](085-calculated-edges.md) while
preserving its grammar, precision, cascade and range checks. [ADR 089](089-style-memory.md)
found an 80-byte cost on every style. The [computed box](../../crates/engine/src/css/lengths.rs)
now groups the ten discriminants separately from the aligned payloads.
Width and height each need one f64. The eight sides keep two each. Explicit
tags preserve auto, px, percentage and calculation identity even at zero.
An unsupported calculated axis reaching storage would violate the parser
invariant and is rejected there rather than dropping a coefficient.

Rust callers use `width()`, `height()`, `margin()` and `padding()` in place of
public fields. They get ordinary owned `Length` values, including the original
padding restriction. Only the cascade constructs the stored representation.
A style remains self-contained when cloned or moved out of the document map.
Image layout passes the used dimensions straight to block formatting, avoiding
a clone and mutation of the computed style.

## Alternatives and costs

A document pool would require a checked owner for every lookup and a lifetime
policy for styles moved out of the map. Boxing mixed values would add allocations
and chasing pointers on dense pages. A packed layout would introduce unaligned
fields. Grouping tags retains ordinary Rust alignment and a fixed payload at
all densities, at the cost of rebuilding lengths on access and reserving both
coefficients for every side. No change to declarations, map keys, capacity
policy, worker limits or permissions.

On x86-64 Linux with Rust 1.88.0, `Computed` returned to 232 bytes from 312,
and the map entry to 248 from 328. These are measurements, not a stable ABI.
See the [paired Linux comparison](../../benchmarks/compact-edges.md).
Keep [target worker checks](089-style-memory.md#options-before-expansion) open.
Rollback restores the four fields and their readers together. Styles are
in-memory only and need no migration.

[ADR 180](180-line-normal.md) packs the edge tags to retain a full line-height coefficient within the same computed style budget.

[ADR 211](211-gradients.md) adds optional gradient storage and reuses the existing color and edge representations.

[ADR 269](269-calculated-dimensions.md) adds flat calculations and optional percentage storage for width and height.
