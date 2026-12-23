# 192 · Structural selectors

**Offline fixtures · 2026-12-23 · M6 · X1, R03, R05–R06, R08–R09, S03, V01–V04**

## Decision

Extend the [compound matcher](../../crates/engine/src/css/selector.rs)
with four child predicates. Use the same candidate buckets, independent
attribute limit and maximum matching specificity as [ADR 187](187-attributes.md).
Keep a required attribute key even if a child predicate precedes it.
Each occurrence adds one class, so `:only-child` has less weight than
`:first-child:last-child`. A rejected arm invalidates its entire list.
No change to the query API, linked lookup, inline policy or DOM.

Count all element children of the same parent in source order, including
metadata, hidden elements and boxless wrappers. Skip comments, text and
the doctype. The document element has position one. Anonymous table
boxes, visual row reordering and list marker numbers have no effect.
Use the current tree after each edit. Detached subtrees remain outside
the [style pass](009-styles.md).

The [preorder pass](../../crates/engine/src/css.rs) already visits every
element with the parent stack aligned. Enable a parallel vector only
when an accepted selector needs positions. On first descent count that
parent's element children once. Advance the ordinal on subsequent
siblings, truncating deeper groups. A child chain and each ancestor retry
carry their distance from the subject, so they can read the corresponding
pair without changing the path. A fresh pass drops all previous counts.

A sibling search per candidate could revisit a wide list quadratically.
A node map would reserve entries for the whole document. The vector adds
one linear scan over the child lists of parents with elements, with
two 32-bit counts per active level and ordinary vector capacity growth.
It expires after the cascade and never changes retained styles. An
unmatched structural rule still enables that work. Selector candidates
and ancestor retries keep their existing costs. There is no total CSS
work guarantee beyond existing document and guest limits.

## Grammar and bounds

Use the [existing function token](../../crates/engine/src/css/token.rs)
for balanced grouping. Parse its [raw argument](../../crates/engine/src/css/selector/child.rs)
as an integer formula once, since floating-point tokens erase decimal
and exponent spelling. Names, odd, even and n ignore ASCII case. Allow
outer CSS whitespace and whitespace on either side of the offset sign.
Keep the leading sign, coefficient and n adjacent. An omitted coefficient
has magnitude one. An omitted offset is zero. Zero step selects the
offset alone. Otherwise the difference between position and offset
must be an exact multiple of the step with nonnegative quotient.
This avoids iteration or multiplication even with a negative step.

Allow 16 structural predicates in each arm across all compounds, separately
from the 16 attribute tests. This bounds extra comparisons while permitting
multiple positional constraints at each end of a chain. Allow 64 UTF-8
bytes per argument including whitespace, enough for signed decimal pairs
with padding. Limit both magnitudes to 1,000,000, ten times the arena
ceiling. The signed difference and quotient fit in 32 bits. Reject larger
values, escapes, comments inside the formula, nested expressions, selector
filters, other pseudo-classes beyond the existing `:root`, and malformed
lists. A balanced rejection keeps the next rule. An unclosed function
can consume the rest of the sheet.

Repeat the [local matrix](../../tests/compat/structural.md) and
[verification checks](../verification/rendering.md#structural-selectors)
after matcher changes. Roll back child parsing, predicate storage and
preorder counting together, rebuild the guest and repeat the existing
controls. No persisted data, dependencies, permission or gate changes.

[ADR 197](197-selector-lists.md) extends compound matching. It refines
invalid argument recovery inside positive forgiving lists and shares
the existing per-arm test count across nested alternatives.
