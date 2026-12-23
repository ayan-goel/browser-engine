# 207 · Custom properties in box declarations

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, S03, V01–V04**

Extend [the existing custom property pass](154-variable-color.md) to
width, height, box sizing, physical and logical margins and padding,
border widths and border styles. The existing border shorthand and
shared color can already use custom properties. Keep all existing
bounds and the solid or none border subset.

## Resolution

A theme can define a two-value inset on an ancestor and a component
can override one side. The [declaration parser](../../crates/engine/src/css/declaration/parse.rs)
uses the literal path first. For a value that needs substitution,
require a supported property kind that can parse unset. Asking the
property parser checks exact names including side and axis suffixes.
Accepting a name prefix alone could defer an unknown property with
no valid recovery. Require an actual reference and a valid bounded
template. Unsupported literal declarations and malformed references
leave the prior declaration in effect.

Use the computed environment at the declaration's original priority.
An empty but present definition contributes no tokens. A present
value of the wrong type cannot use the reference's fallback. If
[expansion](../../crates/engine/src/css/variables.rs) or parsing
fails, use unset at that priority. A failed pair resets both sides,
leaving the other axis intact. Later declarations still compete
normally. An invalid border width with solid style thus resolves to
medium, while an invalid border style suppresses the visible width.

Pass [expanded edge sums](../../crates/engine/src/css/calc.rs)
to the same 32-term parser as literal sums. Preserve spaces around
operators. A numeric token beside an identifier remains two tokens.
Serializing the result to CSS and scanning again could create a unit
that neither source supplied. The inherited tokens use the consuming
element's font size. Mixed coefficients keep the percentage until
layout, where negative padding clamps to zero and margins stay signed.

## Cost and limits

The new paths add template and expansion work only for candidate
declarations. Invalid functions may require a second parse. No extra
field in a retained style, no new URL handling or namespace lookup.
Keep the [existing limits](154-variable-color.md#bounds-and-rollback)
on components, identifier length, nesting and source bytes. Width
and height retain their single-unit grammar. A whole edge sum can
come from a variable, but nested arithmetic and multiplication
remain outside the additive edge subset. No registration, general
substitution or new stylesheet source.

Repeat the [matrix and frame checks](../verification/rendering.md#variable-box-values)
after changes to declaration recovery. Roll back the property admission
and expanded edge sum support together. Rebuild the guest and rerun
the earlier color and box controls. No stored state changes.

[ADR 230](230-box-limits.md) admits the four minimum and maximum sizes.
