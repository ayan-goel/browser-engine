# 122 · Offline WPT white-space

**Partial M6 evidence · 2026-12-22 · X1, V01–V02, R05–R06**

## Selection

At the [existing pin](027-offline-wpt.md), take every top-level call in
the [four parsing files](../../tests/wpt/README.md#white-space-selection)
that directly test the validity or computed value of `white-space`.
The three CSS Text 3 files alone would miss the CSS Text 4 combinations
that compute to `normal` or `pre`. Include the complete shorthand file
so those six aliases and the other unsupported combinations stay visible.

Count each shorthand helper invocation once. Its two internal statements
apply to the same literal input and reference. Counting both would give
the helper twice the weight of a direct call. Keep separate calls in
different files, even where they repeat a keyword. The longhand and
`text-wrap` interaction files observe different properties and remain
outside this selection.

## Observation and review

Use literal fields only. Check the reviewed call forms, locations and
canonical references before building any document. The manifest pins
the complete bytes, including argument order. Never evaluate the scripts.

Follow [ADR 116](116-display-vectors.md) with an independent declaration
count and two fresh documents for each call. The [style pass](009-styles.md)
exposes only a Boolean preformatted state. Map false to `normal` and true
to `pre` for this check. Starting only at `normal` would make
a rejected `collapse` indistinguishable from a successful reset to `normal`.
Two passes cost another parse but each accepted keyword must win from
either prior state. Check a following width to catch broken recovery.

A positive input rejected before cascade is a known failure only if both
prior states survive. A parse change, a different computed state or a new
match requires review. Preserve the denominator when extending the engine
and revisit the Boolean comparison before crediting another mode.
No CSSOM serialization, wrapping, layout, scripting or public loading
is exercised. No runtime or gate change.

[ADR 123](123-space-flow.md) subsequently accepts six aliases with
separate layout and pixel checks. Keep the original selection fixed.

[ADR 124](124-nowrap.md) replaces the Boolean with a three-mode value
and extends the same 72 calls to a third prior state for `nowrap`.

[ADR 130](130-text-breaks.md) adds pre-line as a fourth prior state and
reviews five new matches in the same selection.

[ADR 147](147-preserve-wrap.md) adds pre-wrap as a fifth inherited mode
and prior state, with five new matches in the same selection.

[ADR 156](156-space-trim.md) adds a sixth prior control with all three
trim flags, plus scene and frame comparisons for 22 trimming spellings.

[ADR 163](163-space-finish.md) adds break-spaces and preserve-breaks
with nowrap and checks the same selection from eight prior states.
