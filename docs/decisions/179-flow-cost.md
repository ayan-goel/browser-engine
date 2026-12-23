# 179 · Styled layout setup

**Offline · 2026-12-23 · M6 · R05–R09, S03, V01–V04**

## Decision

At `67d91f5`, even ordinary pages scanned the entire computed map once
for [trim](156-space-trim.md) and again for [source order](166-run-in.md).
Only a positive source-order check enabled further searches for atomic
and table roles, with one more auto-width search for atomic documents.
The [profile](../../benchmarks/flow-cost.md) found measurable setup cost
on large trees and little room to change whole-layout latency.

[Inspect](../../crates/engine/src/styled/input.rs) the supplied computed
values once per layout. Combine trim and source-order detection. Only
source-order roles need finer classification for [table preparation](172-table-flow.md)
and [atomic sizing](171-atomic-flow.md). A table role or an atomic box
alone needs the plan even in the absence of run-ins. Keep any atomic box
distinct from an auto-width one. A cell needs the first flag for its
intrinsic pass, even with a definite or percentage width. Only the
second enables the document probe.

The flags say which passes to run. Hash iteration cannot decide visible
content, link indices, numbering, anchor ownership or paint order. Keep
the two source trim walks first, then bind owners on the DOM, measure
grids inside out, probe auto widths and place content. Retain hidden
entries in the scan and check handles, missing styles and suppression on
the same traversals. Ruby pairing stays local to those traversals.

The integrated [implicit grid](177-grid-flow.md) needs a document
probe even with a fixed width because an overflowing track can widen
its contents. [Inline tables](178-table-roles.md) already have both
intrinsic bounds. They require source binding and table preparation
without independently turning on the flow-root sizing pass.

## Costs and rollback

The fixed flags expire on return. Attaching a summary to the cascade
would require invalidation for caller edits, changed masks and replacement
maps. Caching by address risks stale results. A single pass can visit
more entries on dense mixed pages where all the previous searches ended
early. Updating run-in and table flags on every style was slower
on one large control in the [first trial](../../benchmarks/flow-cost.md#first-trial).
Keep new role decisions at this boundary and their measurement work in
the owning formatter. No new CSS roles, policy, limits or retained state.

Repeat the [native, guest and timing checks](../verification/rendering.md#styled-layout-setup).
To roll back, restore the separate checks in input, trim, run-in and
table preparation together, rebuild the guest and repeat both fixed
observations. There is no persisted state to migrate.
