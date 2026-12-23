# 226 · Font cascade storage

**Offline · 2026-12-23 · M6 · X1, R05–R09, F04, S03, V01–V04**

[Bundled faces](221-bundled-faces.md) added 16 bytes to each ancestor
on Linux x86-64 and a second rule vector for every nonempty sheet
collection. Even pages with no author rules paid for larger entries.
Keep the same font request, source order, masks and limits.

## Inheritance

Preserve all four slots and both requested traits. A physical face can
disagree with its slot, so inheriting the computed font alone would
lose information. In the [container context](../../crates/engine/src/css/container.rs)
group the two width presence flags with the existing booleans. This
recovers the padding around two optional doubles. Keep both widths
independent and pass optional values to calculations. A zero basis
remains definite. An unresolved nearer container still hides its outer
one. This spends flag checks and keeps the [ancestor](../../crates/engine/src/css/resolve.rs)
within the previous 72 bytes without a second stack or numeric sentinel.

## Sheet lifetime

Collect [eligible bodies](../../crates/engine/src/css/cascade/sheet.rs)
by reference as before. During [indexing](../../crates/engine/src/css/cascade.rs)
replace each source with its parsed declarations in the same rule.
Even an earlier shorthand can use the last eligible definition without
repeating a linked lookup. Only fully indexed rules reach matching.
A second scan of sheet text could avoid staging but would repeat the
token and media work. Parsing as each rule arrives loses forward names.

On the pinned 64-bit build the staged entry grows from 40 to 48 bytes,
the size of the finished rule. This removes overlapping rule vectors
but retains geometric spare capacity through matching. Access checks
the body variant. Requested bytes count each resize in full, so neither
a lower request total nor the avoided allocation proves lower peak RSS.
The [paired run](../progress.md#font-cascade-storage) confirmed one
to three fewer calls on pages with rules. It showed no resolved change
in time and no consistent reduction in process peaks.

Borrow already folded [single-token keys](../../crates/engine/src/css/typography/faces.rs)
for lookup. Uppercase names pay for an extra scan before folding.
Joined names still need a buffer. Registration still owns its keys,
and fallback syntax is checked even after a match.

## Rollback

Restore the six CSS files from `dda7541` together and repeat the
[controls](../verification/rendering.md#font-cascade-storage) on a
rebuilt guest. No persisted state, public surface, privilege, dependency
or gate changes. See the [measurements](../progress.md#font-cascade-storage).
