# 206 · Cascade matching storage

**Offline · 2026-12-23 · M6 · X1, R05–R06, R08–R09, S03, V01–V04**

The [baseline profile and sibling test](../../benchmarks/cascade.md#baseline)
showed repeated selector work on the themed document and per-item
allocation on identical matches. Index and guide have no active author
rules. Keep both as controls for the ordinary traversal.

## Decision

Keep the [selector index](094-page-packets.md#renderer-capacity). Its
[rule collection](../../crates/engine/src/css/cascade.rs) now owns two
temporary vectors for one synchronous style pass. Clear candidates
before copying the universal and eligible subject buckets. Sort and
deduplicate indices in source order. Clear matches before scoring
every candidate against the current element and its ancestors. Store
the maximum matching specificity and rule index, then sort stably by
specificity. Resolve the index only against this pass's immutable list.
This avoids borrowing declarations across elements and preserves both
importance passes, inline precedence and the custom property order.
With no rules or inline text, inherit the variable environment directly.

Skip the class scan when no selector uses a class key. Hold the first
matching token by reference. Expand its bucket once and use a local
set for other matching tokens. Unmatched tokens allocate nothing and
untrusted repeats cannot grow the candidate vector beyond the sum of
the indexed arms. Keep full predicate checks and the existing sibling
positions. The index only narrows the search.

## Tradeoffs and rollback

Two vector headers and the largest capacities stay live until the end
of the pass. Distinct elements can set the two peaks. Stable sorting
large lists may allocate, and a second distinct class can still allocate
a set. Retaining that set across elements could repeatedly clear a large
table after one unusually long attribute. Reusing computed values would
also need keys for ancestors, sibling positions, policies, variables and
width. The [width-aware pass](201-media-width.md) continues to recompute
every value and repeat every authorized lookup.

Revert the two engine sources together and remove the sibling allocation
expectation when restoring allocating behavior. Rebuild the guest and
repeat the [checks](../verification/rendering.md#cascade-costs). No
retained style, limit, dependency, permission, packet or gate change.
