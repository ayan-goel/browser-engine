# 125 · Modern RGB literals

**Offline M6 · 2026-12-22 · X1, R05–R06, R08, V01–V02**

## Grammar and storage

Use [CSS Color 4 §4.1](https://www.w3.org/TR/2026/CRD-css-color-4-20261217/#modern-color-syntax)
and [§5.1](https://www.w3.org/TR/2026/CRD-css-color-4-20261217/#rgb-functions)
for the [fixture color parser](../../crates/engine/src/css/color.rs).
A top-level comma selects the legacy grammar for the entire list. Keep
three same-unit channels there. Otherwise require whitespace between
the three literals, allow mixed units and use a slash for optional alpha.
Consume the entire list. Using token boundaries keeps commas in comments
inert and prevents a mixed list from falling through to another grammar.

Bound both lists to 1,024 UTF-8 bytes before the second tokenization,
matching the [edge calculation](085-calculated-edges.md) budget. This
also rejects formerly accepted long comma lists, even when comments
account for the excess. A channel count alone would leave the argument
token buffer unbounded. The outer CSS scan still reads the whole function.

Use existing RGBA8 throughout the cascade and painter. Clamp before
scaling and round once per component, with half steps going up. Keep
the RGB bytes at zero alpha. Higher precision would require changing
the shared style and paint representations. This choice loses sub-byte
precision and cannot preserve missing channels. Leave `none`, expressions,
variables and relative colors unsupported. Reject the entire declaration
instead of inventing defaults or partially resolving expressions.

[ADR 146](146-rgb-calc.md) later adds bounded calculations and updates
the expected outcomes for 34 of the expression rows.

## Evidence and rollback

Extend [ADR 027](027-offline-wpt.md) through the end of the computed
RGB array after its 44 legacy literals. Every additional row uses an
expression or variable. Include the [validity page](../../tests/wpt/color-valid-rgb.html)
at the same pin for its contiguous block of complete literals. It supplies
14 modern inputs and two comma controls. Keep the other groups outside
the [selection](../../tests/wpt/README.md#color-selection).

Check declarations separately. Compare [resolved sRGB](https://www.w3.org/TR/2026/CRD-css-color-4-20261217/#resolving-sRGB-values)
in two documents because inherited red alone also matches lines 96 and
113. Require known gaps to reject the declaration and preserve both prior
colors. A changed outcome in either direction requires review. The extra
document costs another parse and style pass per input. These checks cannot
observe [CSSOM serialization](https://www.w3.org/TR/2026/CRD-css-color-4-20261217/#serializing-sRGB-values)
or the upstream fuzzy comparator. Test paint separately on a local fixture.

Rollback restores the previous comma parser and removes the new byte cap.
Keep the rows and review the 14 modern rejections against the recorded
baseline. No persistent data, privileges, scripting or gate changes.
