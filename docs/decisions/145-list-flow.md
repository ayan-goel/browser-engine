# 145 · Block flow list items

**Offline fixtures · 2026-12-22 · M6 · X1, R04–R09, S03, V01–V04**

## Display and inheritance

[CSS Display §2.3](https://www.w3.org/TR/css-display-3/#list-items)
defaults the outer type to block and the inner type to flow.
The [parser](../../crates/engine/src/css/display.rs) accepts one
`list-item` identifier and at most one each of `block` and `flow`, in
any order. Reuse the [flow escape rules](118-display-flow.md).
Keep the distinct computed value through explicit inheritance, block
sizing and query width resolution. A plain block alias would lose the
marker and advance no counter. Reject inline items, run-in, flow-root,
duplicate roles and unsupported combinations in full.
[ADR 155](155-flow-root.md) subsequently adds block flow roots with
optional list markers and keeps the other exclusions.
[ADR 164](164-inline-list.md) later adds inline flow items with inside
markers and shares this numbering model. Its exception applies only to
inline flow. The limits below describe the original block slice.

This slice covers author CSS. Keep the existing styled fixture defaults
for `li` and the [original reader](../../crates/engine/src/layout/tree.rs)
unchanged. Automatically marking all styled `li` elements would change
the [pinned workloads](../../benchmarks/native.py) for index and guide.
A future HTML default change needs separate fixture and benchmark review.
[ADR 247](247-html-defaults.md) adds other HTML defaults and leaves `li` alone.
Use `li { display: list-item }` to select every `li` element in a fixture.

[CSS Lists §§3–4](https://www.w3.org/TR/css-lists-3/) distinguishes
marker contents, position and implicit numbering. Compute the inherited
`list-style-type` on every element, even through boxless wrappers.
Support disc initially and on `ul`, decimal on `ol` and explicit none.
Author declarations can override those defaults. Display remains
non-inherited. Keep [hidden and metadata suppression](137-display-contents.md)
ahead of both numbering and marker generation.

## Numbering

Track one current [counter](../../crates/engine/src/styled/marker.rs)
during the existing iterative traversal. A boxed `ol` or `ul` starts
a scope, saving its predecessor on the visit stack. Restore on exit.
A boxless list can supply a style but cannot reset numbering. Count every
participating list item once, including discs and items with marker type
none. Hidden subtrees and ordinary blocks never advance it.

Without a list reset, instantiate the implicit counter at the first item.
Insert one restoration below the outstanding siblings so later siblings
and their descendants share it. This may shift the remaining visits once
per such sibling group. A document-wide number would leak out of a group.
Recounting previous siblings on each item would be quadratic on flat lists.

Use a complete ASCII-trimmed signed 32-bit decimal for `ol start` and
`li value` within ordered scopes. Ignore malformed and out-of-range
values. A 64-bit next value accommodates every subsequent increment
under the node limit. The longest label needs at most twelve ASCII
bytes including sign and full stop. No counter state survives reflow.

## Outside geometry

[CSS Lists §3.5](https://www.w3.org/TR/css-lists-3/#list-style-position-property)
leaves precise outside placement to the implementation. Use the item's
font, color, line height and current link. Emit a measured bullet or a
decimal with a full stop, separated from the left border by half an em.
Leave the gap unlinked. Do not apply the principal box's underline,
background or border to the marker. The ordinary text painter clips the
result at the viewport. A fixture needs enough left margin or ancestor
padding to see it. Inserting a prefix into the first word instead would
change wrapping, indentation and link ownership.

Place the marker at the content top, centered vertically on the first
direct line when present. Finalize its hit bounds before decorating the
block. Block-first and replaced content retain the top alignment. An
empty marked item reserves one line. A fixed height still governs sibling
placement. Each visible marker adds one run and display item, subject to
existing paint, link reply and interpreter limits.

## Evidence and limits

Keep all [275 selected calls](../../tests/wpt/README.md#display-selection)
and both prior-value controls from [ADR 116](116-display-vectors.md).
Only 11 matched pairs change. Verify actual [layout and replay](../verification/rendering.md#offline-display-vectors)
separately. Recheck the [paint checkpoint](071-paint-checkpoint.md) on
each combined module. No new dependencies, permissions, UI or gate changes.

No inline items, inside markers, marker selectors, image markers, custom
counter styles, general counter properties, list shorthand, HTML type
or reversed numbering, bidi or vertical placement. No CSSOM claim.
Rollback removes the computed variants, traversal and marker handling
together, restores the 22 known failures and rebuilds the guest. No
persistent state requires migration.

[ADR 166](166-run-in.md) adds run-in flow with optional inline markers.
The block flow and flow-root modes retain their existing geometry.
