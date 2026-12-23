# 154 · RGB custom properties

**Offline M6 · 2026-12-22 · X1, R05–R06, R08, S03, V01–V04**

## Cascade and substitution

Extend [ADR 146](146-rgb-calc.md) for solid colors. Keep the original
[WPT page](../../tests/wpt/color-computed-rgb.html) intact. Its
[`:root`](https://www.w3.org/TR/selectors-4/#the-root-pseudo) rule
matches the document element with class specificity. Copying the numbers
into a test attribute would bypass the selector, cascade and inheritance.

Follow [CSS Variables 1](https://www.w3.org/TR/css-variables-1/) for this
subset. Decode custom names without case folding. Reuse the existing
author rule and attribute order, including importance. Strip a trailing
priority before storing the value. Compute the winning definitions first
even for forward references. Inherit substituted tokens, so a child
cannot rebind a reference already computed on its parent. Initial removes
the value. Inherit and unset use the parent. An empty value is present.

Keep the [dependency graph](../../crates/engine/src/css/variables.rs)
local to the element. Include references in unused fallbacks. Compute
reachability with one bit per winner. A self-reachable definition is
invalid. Resolve others by increasing number of reachable definitions.
This handles recovery outside a cycle without recursive alias walks or
exponential reevaluation. The bounded graph costs an extra pass on sheets
with definitions. Share unchanged environments on the ancestry stack,
outside the public computed style and layout.

Accept a well-formed reference in a supported color declaration pending
substitution. Include every token after its first comma in the fallback,
allowing further commas and an empty fallback. Use it only for missing
or invalid definitions. A present value of the wrong type invalidates
the consuming declaration. Use the existing property parser on
[substituted components](../../crates/engine/src/css/variables/syntax.rs)
so RGB separators, unit checks, math and rounding stay identical. Text
replacement could turn a number next to a percent sign into one token.
Apply computed failure as unset at the original priority, including all
fields of a border shorthand. Malformed references fail during parsing.

## Bounds and rollback

- Admit 32 different keys per environment including inherited bindings.
  Reserve new keys in cascade encounter order. Ignore further new names,
  while later declarations for admitted names can still win. Each raw
  custom identifier is at most 128 UTF-8 bytes before decoding.
- Limit each input template to 128 components, counting spaces, wrappers,
  references and fallback components. Limit each expansion independently
  to 128 copied components, charging repeats before appending. Keep 34
  nested lists for the RGB wrapper, outer math and 32 [math levels](146-rgb-calc.md).
  Count fallback lists on input. Reject excess source at parse time.
  Excess expansion invalidates that definition or consuming property.
- Keep the 1,024-byte raw RGB argument limit including comments. Apply
  the same ceiling to each group body, function name, argument list and
  borrowed text field in a template. The outer sheet scan still processes
  the source. Expanded tokens have a count limit and no serialized form.
- Keep inline restrictions before parsing, with no new loads or script
  evaluation. No registration, dynamic mutation, general property
  substitution, at-rules or arbitrary CSS blocks. These limits exclude
  some otherwise valid declarations. They bound work per value without
  replacing document, fuel or memory ceilings.

[Checks](../verification/rendering.md#offline-css-color-vectors) cover
exact computed colors and pixels, sibling isolation, invalid values and
budget edges. Rollback removes the selector and substitution pass together
and restores the two known failures and math rejection at the same pin.
No stored data, dependencies, permissions or public gates change.

[ADR 207](207-variable-edges.md) extends substitution to box values
and reuses the same environment and expansion limits.

## No-variable control

On shared Linux 6.8.0-147-generic x86-64 with four logical CPUs and
Rust 1.88.0, compare `6b17fe6` with the engine source tree
`2e5f63483178b7fc4b586a973405ecbe86640d16` from this change.
Build both with `cargo build --offline --locked --release -p engine --example offline`
and retain the first binary separately. Use the
[six existing workloads](../../benchmarks/README.md#workload) with
2,201, 1,040, 1,734, 6,039, 60,039 and 600,039 HTML bytes respectively.
Run `offline CASE 0 1` per process. Each invocation measures one fresh
document at 1024 × 480, scale 1, with no requests. Keep the CSS field
from the sample row after the normal frame and resize checks pass.

For each case start with the old binary and reverse order each pair to
reduce drift. Discard three warm-up pairs, then use 20 measured pairs.
Repeat the complete comparison once because of host load.
The [raw values](../progress/variable-color.csv) list old/new nanoseconds.
Show median ± unscaled median absolute deviation, rounded to nanoseconds.
Compute the last column from within-pair differences to reduce the impact
of unrelated host activity. Fresh processes and shared CPU load make
this a development observation only. No threshold, tail latency, peak
memory or target hardware claim.

| Run | Case | Before | After | Paired change |
| --- | --- | --- | --- | --- |
| 1 | index | 34854 ± 1730 | 32882 ± 1386 | -1775 ± 2165 |
| 1 | guide | 23274 ± 2112 | 21718 ± 1481 | -1548 ± 1680 |
| 1 | color | 108446 ± 12970 | 125098 ± 16220 | 622 ± 20549 |
| 1 | 1000 | 245942 ± 9217 | 277284 ± 43551 | 15720 ± 77492 |
| 1 | 10000 | 2545873 ± 215572 | 2461903 ± 152853 | -984 ± 197100 |
| 1 | 100000 | 34179904 ± 6988843 | 36459839 ± 6580450 | 1531374 ± 4034944 |
| 2 | index | 35944 ± 4962 | 34650 ± 3866 | -4049 ± 5606 |
| 2 | guide | 31182 ± 6790 | 29389 ± 4286 | -3354 ± 6676 |
| 2 | color | 106640 ± 4488 | 110544 ± 10010 | -798 ± 13932 |
| 2 | 1000 | 320710 ± 75938 | 336886 ± 72865 | 5800 ± 91485 |
| 2 | 10000 | 3239674 ± 786043 | 3821258 ± 785780 | 217704 ± 991096 |
| 2 | 100000 | 73808188 ± 45930646 | 51799238 ± 25631760 | -3052706 ± 46875530 |
