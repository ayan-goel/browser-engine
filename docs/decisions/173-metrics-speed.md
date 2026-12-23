# 173 · Carry positioned glyphs across line measurements

**Offline · 2026-12-22 · M6 · R06–R09, S03, V01–V04**

Extends [ADR 165](165-line-speed.md). On the [new baseline](../../benchmarks/metrics-speed.md),
the combining and replacement paragraph spent most executable samples in
positioning and glyph lookup. A single mark or missing character could send
every subsequent join back through the same glyphs. At narrow widths the
first 31 bytes never qualified for reuse, even after several word joins.

[ADR 190](190-short-layout.md) defers key initialization until admission
and revises the standalone measurement loop. The ranges below still apply.

## Decision

Use the same [positioning pass](../../crates/engine/src/font/shape.rs)
for shaping a whole run and for measuring an extension that leaves the
metric tables. Keep the actual last advancing glyph ID after fallback,
composition or a stack of marks. It participates in the next kern even
if no ASCII slot is known. Always scale the total once. The 4,096-scalar
limit bounds the sum of unsigned 16-bit advances and signed 16-bit kerns
well inside the exact integer range of both i64 and f64. Half advances
for centering marks remain fractional.

Only resume at an exact same-face UTF-8 prefix. The current shaper looks
ahead one scalar for Latin composition. If an extension starts with
U+0300–036F, it might replace the last base and change its incoming kern
or need its center. Discard the tentative continuation and position the
whole run instead. Only full runs emit glyphs and cluster offsets. Revisit
this condition before extending [the shaper](014-fonts.md) to other
contextual substitutions. A lookup or outline error still fails the
measurement and cannot replace the prior successful entry.

For 8 through 31 bytes, admit only strings containing an ASCII space.
This heuristic buys reuse early in a narrow line without letting an
interleaved standalone word evict it. The extra search costs at most
31 bytes. Under eight bytes keep ordinary measurement. From 32 through
4,096 bytes keep the previous admission range. Longer strings still
count scalars before positioning, including multibyte inputs that fit.
No new storage, pointer keys, locks, face setup or retained document state.
The callback and its one inline buffer still expire with the layout.

## Costs and alternatives

Repeated extensions starting with marks still pay for the whole run.
A second saved position before the last cluster would complicate long
mark sequences and error recovery. Caching final pixel widths would
lose boundary kerning or add rounding. A separate shaping loop for fast
measurement would duplicate composition, fallback and malformed-glyph
checks. The table probe may still inspect part of a suffix twice.
This does not change line fitting, candidate construction, cancellation,
raster budgets or worker policy.

Repeat the [checks](../verification/rendering.md#joined-text-measurement)
on both hosts and recheck [partial paint](071-paint-checkpoint.md)
after integration. To roll back, restore the ADR 165 prefix admission
and whole-run positioning and its original work count. Rebuild the
guest and repeat those checks. No stored state needs migration.
