# 118 · Normal flow display aliases

**Offline fixtures · 2026-12-22 · M6 · X1, V01–V02, R05–R06**

[CSS Display](https://www.w3.org/TR/css-display-3/#the-display-properties)
allows an outer display type and an inner layout mode in either order.
An omitted outer type defaults to block for flow. In the existing
[fixture subset](009-styles.md), the inner mode for block and inline
is already flow.

| Input | Existing computed mode |
| --- | --- |
| `flow`, `block flow`, `flow block` | `block` |
| `inline flow`, `flow inline` | `inline` |

Resolve the complete value during [declaration parsing](../../crates/engine/src/css/display.rs).
This keeps cascade, inheritance, layout and paint on the existing paths.
Storing outer and inner types independently would retain distinctions that
these five inputs never need. Revisit that choice before adding any new
layout mode. Discard unsupported declarations in full. Treating a recognized
prefix as a fallback could erase a valid earlier declaration.

Use identifier tokens because raw whitespace splitting loses comment
boundaries and the whitespace consumed by a hexadecimal escape. Keep
escaped identifiers distinct so only supported keywords opt into decoding.
This costs a token variant and leaves escaped selectors, property names
and other value grammars outside this change.

Retain the [ADR 116](116-display-vectors.md) selection and two prior values.
Require the [five pairs](../../tests/wpt/README.md#display-selection) to
parse and compute to their pinned references. Check scenes and CPU frames
separately on an authored fixture. Neither observation covers CSSOM spelling,
position or float adjustments, or new formatting contexts. All gates remain
unchanged.

[ADR 137](137-display-contents.md) moves the parser and adds one separate
box-generation keyword. The five flow aliases and their results are unchanged.

[ADR 155](155-flow-root.md) adds block flow roots and preserves the
independent inner mode in two new computed variants.

[ADR 166](166-run-in.md) adds run-in flow with optional inline markers.
The block flow and flow-root modes retain their existing geometry.
