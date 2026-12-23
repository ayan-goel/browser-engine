# 190 · Short line measurement

**Offline · 2026-12-23 · M6 · R06–R09, S03, V01–V04**

The [Apple measurements](../../benchmarks/metrics-speed.md#apple-silicon-comparison)
showed small regressions on ordinary pages after [positioned
prefixes](173-metrics-speed.md). Even a one-letter row created a 4 KiB
key on its first measurement. On index, guide and color the
[Linux profile](../../benchmarks/short-layout.md#profile) also implicated
the ordinary font path used for standalone words and separators.

## Decision

Keep [ADR 173](173-metrics-speed.md)'s admission test in one place.
Give the [callback](../../crates/engine/src/paint/measurement.rs) a
[Prefix](../../crates/engine/src/font/prefix.rs) with an optional inline
key. Check for a standalone measurement before borrowing the key. Only
an eligible run with a valid scale needs it initialized. Short words,
oversized byte strings and zero sizes still cannot replace a growing
line. This saves setup and borrow checks on bypasses. It does not reduce
reserved stack space, change prefix lifetime or share state across layouts.

Let the [standalone loop](../../crates/engine/src/font/ascii.rs) check
printable table membership while summing advances. This avoids an ASCII
scan before measuring tiny inputs. The 95 slots cover exactly space
through tilde. Subtracting space modulo 256 maps lower controls beyond
the table too. Therefore the first out-of-range byte follows only complete
ASCII scalars. Resume mixed measurement there with the exact design
units, last glyph and slot. Never assume a missing entry inside the
table is a usable glyph. A missing glyph, combining mark or failed
lookup still sends the **whole** string through positioning. In particular
a late mark can change a previous glyph and its incoming kerning.

Inline the standalone dispatch and metric loop to make them available
in the calling crate. Keep prefix updates in a separate function.
This trades potential code growth for fewer calls. Compilation and
target architecture can affect the result. The [comparison](../../benchmarks/short-layout.md)
separates callback replay from actual reflow and interpreted work.

## Alternatives and rollback

A shared pen update for every printable byte increased short callback
times. Restarting mixed measurement at zero after a table miss would
repeat the leading ASCII work. A separate cache for spaces or words
would add state and require another lifetime policy. Keep the original
font tables and the single [layout key](165-line-speed.md). No change
to fitting order, geometry, visible output, resource limits or gates.

To roll back, restore the six font and paint files from `070da2c`,
rebuild the guest and repeat the [checks](../verification/rendering.md#short-line-measurement).
No persistent data changes.
