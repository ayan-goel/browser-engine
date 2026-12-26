# 210 · Static form controls

**Offline fixtures · 2026-12-23 · M6 · X1, R04–R09, S03**

[ADR 259](259-form-boxes.md) later added static lists, closed choices,
hints and multiline fields.

## Decision

Extend [fixture styles](009-styles.md) and [CPU replay](021-cpu-paint.md)
for a narrow set of HTML controls. This extends [ADR 188](188-box-sizing.md)
with element defaults while retaining its content-box initial value,
edge subtraction and auto sizing rules. Apply background, border and
disabled colors before author matching. A fallback based on a transparent
computed color would incorrectly repaint an explicit transparent override.
Keep computed style storage unchanged. Hide hidden inputs at the same
point as hidden attributes, even under an important display declaration.

Use an inline replacement for a single control. It wraps as a unit,
reserves space without an image lookup and inherits any enclosing link.
Block controls use ordinary box positioning. Flex items use their
allocated content width and a definite or intrinsic height. Field and
button text is one clipped run with an internal gutter. Retain its
advance so neither cutting through a cluster nor a narrow box changes
measurement. Use the item clip for paint and reverse hits. A control
with no enclosing link creates no link of its own.

Use a bounded set of rectangular strips for the check, ring and dot.
Their count stays independent of display size. This costs up to seventeen
mark items per radio and gives stepped edges. A new vector primitive
would require changes to every scene consumer. Keep ordinary item and
hit limits, including refusal of oversized fixture replies.

## Values and lifetime

Use the [static roles](../../crates/engine/src/html/control.rs) and
[fixture sizing rules](../contracts/rendering.md#static-form-controls).
Never pass a password value to a measurement callback, temporary span,
scene, glyph cache, reply or diagnostic. The parsed document still owns
the source attribute. Count normalized Unicode scalars and construct
only bullets at placement. This reveals the length of a short synthetic
value. Keep at most one scalar beyond the font limit so an oversized
visible run still fails measurement and replay. Avoid expanding a long
attribute into an unbounded mask. Do not use personal data.

Keep simple button labels atomic. Traverse richer button subtrees as
ordinary styled content to preserve hidden descendants, images and link
ownership. No claim for specialized table roles, fieldset propagation,
placeholder text, selection, native appearance or accessibility actions.
Keep the [compiled worker](080-offline-page.md) separate. Its property
edits remain in the existing private map. Neither an edit to that map
nor painting a field initiates a submission or creates a new input path.

The inline replacement shares storage with ordinary text spans.
The [compact anchor change](../progress.md#inline-storage) restores
the earlier 88-byte span ceiling on 64-bit hosts while retaining the
complete control value.

## Verification and rollback

Run the [local matrix and guest checks](../../tests/compat/form_paint.md)
and the [regression procedure](../verification/rendering.md#offline-form-paint).
Keep inputs, complete frame comparisons and fixed paint observations
unchanged. The MDN reference now retains the spaces before visible
fields and the submit caption. The active timer reference also includes
the unchanged field on both turns. Revert control defaults, layout,
reference expectations and tests together and rebuild the guest.
No stored data, protocol, privilege, network or gate change.
