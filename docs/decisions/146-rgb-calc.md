# 146 · Calculated RGB channels

**Offline M6 · 2026-12-22 · X1, R05–R06, R08, S03, V01–V02**

## Grammar

Extend [ADR 125](125-modern-rgb.md) at each component, including alpha.
Keep its list separators and RGBA8 output. Follow the
[CSS Values 4 math grammar](https://www.w3.org/TR/css-values-4/#calc-syntax)
for a bounded subset. The [parser](../../crates/engine/src/css/color/math/parser.rs)
accepts `calc()` and [`sign()`](https://www.w3.org/TR/css-values-4/#sign-funcs).
Both take a single sum. Allow parentheses and either function inside
a sum. Require actual whitespace on each side of binary plus and minus.
Evaluate multiplication and division first, with equal precedence
operators grouped from the left. Compare function names and numeric
keywords after decoding CSS escapes, without changing selector matching.

Limit each component to 32 operands (numbers, dimensions, percentages
or keywords) and 32 nested groups or functions inside the outer function.
Nested calls share the operand budget. These limits bound recursive
tokenization and expression visits. Keep the 1,024-byte limit across
the whole RGB argument list, including all comments and functions.
The outer CSS scan still has to find the end of the list.

## Values and timing

Use the [calculation types](https://www.w3.org/TR/css-values-4/#calc-type-checking)
number, percentage and length. Add and subtract like types only.
Require a number as one factor of a product and as each divisor.
Only `sign()` converts a length to a number. Accept px, em and rem
inside that calculation. Preserve percentage identity through arithmetic
even at zero. In comma syntax, check that all three final RGB types
agree. Alpha has an independent type in either syntax. Unsupported
algebra, units, variables and malformed expressions invalidate the
whole declaration, including a border shorthand.

Accept finite numeric tokens and the [keywords](https://www.w3.org/TR/css-values-4/#calc-keywords)
`pi`, `e`, `infinity`, `-infinity` and `NaN` inside calculations.
Written -0 is positive zero. Preserve arithmetic signed zeros, infinities
and NaN through nested math. At the component boundary convert NaN to
zero and clamp to the ordinary channel range. This preserves the
[RGB rules](https://www.w3.org/TR/css-color-4/#rgb-functions) for both
ordinary and calculated channels at the existing byte precision.
Floating point cancellation can still affect signs and rounding.

Fold constant subexpressions as f64. For em and rem, retain an immutable
expression shared between rule matches only until style computation.
Use the element and root font sizes after the cascade, then compute
foreground, background and border in that order. Inherit resolved bytes.
A parse-time font would give the wrong result for shared rules. Keeping
trees on every computed style would grow the retained map and repeat
work at paint. The [line-height evaluator](115-line-sign.md) uses a
font basis for percentages and saturates intermediate calculations.
Sharing those semantics would lose type distinctions and NaN behavior
here. Keep a separate grammar with the same byte and operand constants.

## Evidence and rollback

Keep the [142 pinned rows](../../tests/wpt/README.md#color-selection)
and both prior colors. Require exact matches for the 16 nonfinite
and 18 font-dependent rows. Only the two variable cases remain known
failures at this revision. [ADR 154](154-variable-color.md) later adds
bounded substitution for those rows. [Verification](../verification/rendering.md#offline-css-color-vectors)
also covers declaration recovery, per-element fonts, pixels and policy.
This measures static computed colors, without CSSOM or script execution.

Rollback restores the literal parser, pre-font color resolution and the
36 original failure checks together. No serialized state, new dependencies,
permissions or gate changes.
