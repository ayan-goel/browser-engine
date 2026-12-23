# 165 · Carry an exact pen across joined line measurements

**Offline · 2026-12-22 · M6 · R06–R09, S03, V01–V04**

The [normal-flow formatter](../../crates/engine/src/styled/lines.rs)
tests a completed group against the line. A compatible span can be
measured with its separator and again with the word. Each call includes
the whole prefix because kerning can cross either join. [Profiling](../../benchmarks/line-speed.md)
found that revisiting these characters dominated wide, single-style lines.
[ADR 147](147-preserve-wrap.md) identified this cost for joined text.

[ADR 173](173-metrics-speed.md) revises the short-key cutoff and
continuation after composition and fallback. The original decision follows.

## Ownership and validity

Give one synchronous layout call a [measurement closure](../../crates/engine/src/paint/measurement.rs)
from its painter. The native M6 examples and the v2/v4 raster formatter
create it at the call site. Existing callers of `Painter::measure`, reader
selection, script fixtures and custom width functions keep their paths.
The closure borrows one immutable set of faces and owns one inline
[buffer](../../crates/engine/src/font/prefix.rs). It is dropped on return
or unwind. The painter, scene and thread retain no new text. Drop the
callback before painting or replacing the document. No lock or shared
mutable font state is needed.

Keep 32 through 4,096 UTF-8 bytes. Bypassing short measurements prevents
ordinary spaces and small words from evicting a growing candidate. The
lower cutoff is a heuristic, and can miss short repeated prefixes. The
upper bound proves the entire candidate fits the 4,096-scalar ceiling.
Longer inputs still take the existing count and positioning path. A
longer multibyte string can therefore succeed. Size validation runs on
every nonzero measurement, even on an exact hit. A zero size keeps its
existing zero width. Invalid retained advances still fail paint.

Require the same face and compare all prefix bytes. A successful prior
measurement ends at a UTF-8 boundary. Start at that boundary with the
accumulated design units, last glyph ID and optional ASCII pair-table
slot. The [same loop](../../crates/engine/src/font/ascii.rs) adds the
boundary kern and every remaining advance. With at most 4,096 unsigned
16-bit advances and signed 16-bit adjustments, the integer sum is exact
in both i64 and f64. Scale once with the current size. If any character
requires fallback, a combining mark may recompose the previous glyph,
or lookup fails, position the complete original text. Only a successful
table calculation replaces the entry. A speculative line that does not
fit cannot corrupt the next measurement because every key is checked.

## Costs and alternatives

The callback reserves a 4 KiB array plus fixed metadata, even with no
hits. Initialize it only at the first measurement with a nonzero font
size. In the first version, even an empty body paid the setup cost.
Both versions and the original callback with the revised engine missed
the [guest observations](../progress.md#joined-text-measurement).
Deferring initialization alone cannot account for the shift. Keep the
interpreter, its budget, the fixture and both observations unchanged.
Exact comparison still reads the old bytes and styled flow still clones
candidate strings. Neither total bytes touched nor layout work is linear
in the length of an arbitrarily wide line. A cache of every prefix would
amplify those copies. A pointer key fails after in-place edits or address
reuse. Adding pixel widths loses kerning and may change rounding. Changing
the formatter to demand incremental state would also affect opaque
measurement callbacks and whitespace fitting. Keep those contracts intact.

## Review and rollback

Repeat the [native checks](../verification/rendering.md#joined-text-measurement)
and [paired runs](../../benchmarks/line-speed.md#reproduction). Exercise
the unmodified [guest budgets and stop observations](071-paint-checkpoint.md)
again on integration. No gate, scheduling, fuel, font or mask limit change.
To roll back, restore the former per-call closures, remove the one-entry
callback and restore the mixed metric loop. Rebuild the guest and rerun
its fixed controls. No persisted state changes.
