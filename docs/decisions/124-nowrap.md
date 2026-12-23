# 124 · Collapse whitespace without wrapping

**Offline · 2026-12-22 · M6 · X1, R05–R06, R08–R09, S03, V01–V02**

## Computed mode

[CSS Text 3](https://www.w3.org/TR/css-text-3/#white-space-property)
combines ordinary whitespace collapse with suppressed wrapping for
`nowrap`. [CSS Text 4](https://www.w3.org/TR/css-text-4/#propdef-white-space)
allows `collapse nowrap` and `nowrap collapse` as equivalents. Extend
[ADR 123](123-space-flow.md) by replacing the public `Computed.pre`
flag with `Computed.white_space`. The three variants of
[WhiteSpace](../../crates/engine/src/css.rs) answer separate collapse
and wrap queries. Two mutable flags would also represent an unsupported
fourth mode. Inherit the whole value, including through plain inlines.
Keep the default of `pre` on the HTML pre element and `normal` initially.
No longhands, trimming keywords, other modes or changes to the M1 reader.

## Line boundaries

In the existing ASCII subset, retain one pending collapsed space until
the next content. Preserve the first owner's style and the position
relative to opening and closing edges. [Collapsed characters](https://www.w3.org/TR/css-text-4/#white-space-phase-1)
can still supply a break. If any space allows one, test the next complete
group against the line. Otherwise insert the visible space inside the
group. Clear pending space and image context at forced and block breaks.
Keep preformatted newlines and explicit breaks even on overflowing lines.

[CSS Text line breaking](https://www.w3.org/TR/css-text-4/#line-break-details)
uses the nearest common ancestor for boundaries around atomic inlines.
Record the wrapping mode after text and the parent's mode after an image.
On leaving a wrapping override, restore the parent's mode only if the
subtree contributed content. This costs a counter and a traversal event
on mode changes, avoiding an ancestor walk or a new fragment for an
undecorated span. Keep alternative text under its own computed mode.

Defer measuring a span until its group is complete. Measuring after
every collapsed space would repeatedly scan a growing prefix. The existing
line fit test still measures joined candidates for kerning. An unbreakable
group can retain more spans until a legal break. Keep the existing block
[storage bound](120-layout-storage.md) and font limits. A nonfinite
measurement cannot absorb the next group. Replay refuses invalid geometry.

## Verification and rollback

Extend [ADR 122](122-white-space-vectors.md) to check all three prior
modes. Count the same 72 calls once each. Only valid line 16, computed
line 17 and shorthand lines 23–25 change expectations. Require separate
[layout checks](../../crates/engine/src/styled/tests/nowrap.rs) and
[scene and pixel comparisons](../verification/rendering.md#offline-white-space-vectors).
No general Unicode line breaking, tab positioning or CSSOM claim.
Rollback restores the Boolean API, previous line breaker and two-control
checks together. No persisted state, dependency, permission or gate change.

[ADR 130](130-text-breaks.md) adds a fourth inherited mode for wrapping
text with preserved newlines. The nowrap rules remain unchanged.
