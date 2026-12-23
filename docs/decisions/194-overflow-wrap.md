# 194 · Emergency text wrapping

**Offline fixtures · 2026-12-23 · M6 · X1, R05–R09, S03, V01–V04**

## Policy and storage

A long identifier can overflow the narrow column after every ordinary
break has been taken. Support the inherited `overflow-wrap` property
and its `word-wrap` alias as one declaration choice. Both use the
[inherited keyword parser](../../crates/engine/src/css/line_keywords.rs)
shared with [text alignment](189-text-align.md). Preserve normal,
anywhere and break-word even when white-space currently prevents a
break. Initial selects normal. Unset, inherit and both rollback keywords
use the parent in the unlayered fixture cascade with no UA declaration.

The [line tag](../../crates/engine/src/css/computed.rs) has three unused
bits above its two unit and three alignment bits. Use two for the
new setting. Keep the temporary choice with the other top-level tags
to avoid padding inside the typography aggregate. The extra decode
preserves the existing style, declaration and temporary storage limits.
An inline retains the effective setting only when wrapping is allowed.
A change in that setting separates otherwise equal text spans, so pair
kerning across that boundary can differ. The two modes can still share
a line. No new font callback, run cache or document state.

## Fitting

Keep [ordinary groups](124-nowrap.md) intact through their first fit
test. If the candidate fails, take the natural break and discard the
separator as usual. Only on a fresh line can the [emergency
fitter](../../crates/engine/src/styled/lines/emergency.rs) split a
group that exceeds the available width. Validate complete runs first.
A nonfinite width stays in the scene for replay rejection, including
offscreen. Splitting before measurement could conceal a 4,097th scalar.

For enabled text, allow a boundary before a new base, including across
eligible styled spans. Use [the shaper's](014-fonts.md) U+0300–036F
mark rule. Keep opening edges with the next cluster and closing edges
with the preceding one. Preserve existing opportunities for whitespace,
tabs, images and explicit breaks. Do not split markers, ruby columns,
replacements or atomic boxes. Reuse the ordinary fragment stack for
decoration, anchors and hits. Leave the last slice open for the next
ordinary word. When a float leaves too little room for one cluster,
clear the obstruction before testing longer prefixes.

[Search](../../crates/engine/src/styled/lines/emergency/cuts.rs) from
one cluster, doubling the step until failure and halving it to refine
the last fit. Advance even if one cluster is too wide. Cloning the
cursor costs constant space. Searching the entire remaining suffix
on each line or measuring every growing prefix can require quadratic
work. For a uniform identifier, trials for a line of k clusters visit
O(k log(k + 1)) bytes. The winning line copies only its own text.
This relies on nondecreasing prefix advances for the pinned Latin
workload. Arbitrary negative inline margins and nonmonotone custom
metrics can hide a later fit. The ordinary joined-word cost and
existing scratch, interpreter, hit, paint and geometry limits remain.

## Intrinsic widths and scope

Only anywhere introduces cuts in the [atomic minimum](171-atomic-flow.md)
and minimum table probe. Measure each such piece separately, retaining
the first and last edges. Leave preferred widths and maximum table
probes intact. Break-word therefore allows an auto inline block to
overflow at its ordinary minimum but can still wrap inside a definite
width. A single Boolean would erase that distinction.

This is the horizontal Latin fixture subset. No Unicode segmentation
beyond the existing mark rule, dictionary breaks, new hyphenation,
bidi, CSSOM, reader UI or gate change. The [authored
matrix](../../tests/compat/overflow_wrap.md) is separate from the pinned
observations. To roll back, remove the choice, tag bits, effective
inline field and emergency fitting together, restore the previous
probe flag and rebuild the guest. Repeat the [checks](../verification/rendering.md#emergency-text-wrapping)
including both fixed paint observations. No stored state changes.
