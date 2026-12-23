# 115 · Container units in line height

**Offline fixtures · 2026-12-22 · M6 · X1, V01–V02, R05–R06**

## Decision

Extend [ADR 110](110-line-calc.md) for line height alone. Parse a
[sum of products](https://drafts.csswg.org/css-values-4/#calc-syntax)
with grouped operands and [sign()](https://drafts.csswg.org/css-values-4/#sign-funcs).
Require compatible summands and a number on at least one side of each
product. A number and a length remain distinct even at zero. Combine
linear coefficients during parsing. Reject overflow in those coefficients.
Keep the original 1,024-byte and 32-term budgets across the whole argument.
Allow 32 nested groups or functions, counting from inside the outer calc.
These limits bound repeated tokenization, expression depth and evaluation.

[Line height](https://drafts.csswg.org/css-inline-3/#line-height-property)
gives percentages a basis of one em. Evaluate the signed argument with
the winning font and container sizes before taking its sign. Preserve
zero explicitly because Rust's signum returns one for positive zero.
For percentages and cqw, multiply before dividing by 100 when finite.
Dividing seven by 100 first makes seven units at a 100 px basis slightly
larger than 7 px, changing the sign at an exact threshold. Do not apply
a tolerance that could erase small differences. Arithmetic still uses
f64 and can lose precision, especially when conversions saturate.
Clamp only the final line height to the nonnegative range. Preserve a
number for multiplication by descendant fonts. Inherit computed pixels
for length and percentage results.

## Available context

Use the nearest [inline-size container](https://drafts.csswg.org/css-conditional-5/#container-type)
among ancestors. In horizontal normal flow, one
[cqw](https://drafts.csswg.org/css-conditional-5/#container-lengths)
is one percent of its [content width](https://drafts.csswg.org/css-conditional-5/#width).
A block's explicit pixel or font-relative width is known after the
cascade. Percentage widths are usable through a chain of known containing
block widths. Non-container inlines leave that block basis unchanged.
Update the ancestor state only after resolving the element's own height,
so a container cannot query itself. Pop the state on leaving its subtree.

[Fixture styles](009-styles.md) have no viewport. Do not substitute the
target width, zero, a more distant container or an assumed viewport.
If a nearer declared container has auto width, an unresolved percentage
or no supported block box, leave the lower cascade choice in place.
Do the same without a container. This deliberately omits the standard's
small viewport fallback. Keep auto sizing in layout, even where a
fixed ancestor could in principle supply all needed inputs. Supporting
viewport-dependent results needs a new reflow and inheritance contract.
No general containment, other axes, container rules or CSSOM support.

Sharing an immutable expression during cascade costs temporary storage
and bounded visits per match. Keeping it on every computed style would
also affect the [storage budget](091-compact-edges.md) and require layout
to revisit inheritance. The map still owns final pixels and supports
reuse on resize. Restyling rebuilds the context from the new rules.

## Compatibility and rollback

Keep the [31 pinned calls](../../tests/wpt/README.md#line-height-selection)
and the [ADR 108](108-line-height.md) keyword skip. Insert only the
controlled target declaration into the computed fixture in memory. Its
100 px container makes 2cqw equal 2 px. The negative sign produces a
factor of 5, a percentage of 5 and a length of 5 px respectively.
At 40 px these require 200, 2 and 5 px. Any mismatch fails.
To roll back, restore ADR 110's parser, inheritance and three exact
failure checks together. No persistent data or gate changes.

[ADR 180](180-line-normal.md) replaces the keyword skip and stores the computed factor or length on the element itself.
