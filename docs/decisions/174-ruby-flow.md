# 174 · Horizontal ruby

**Offline fixtures · 2026-12-22 · M6 · X1, R04–R09, S03, V01–V04**

## Display roles

[CSS Display 3 §2](https://www.w3.org/TR/css-display-3/#the-display-properties)
gives ruby an inline default and defines internal roles for base and
annotation. Keep those three computed values distinct. An inline alias
would lose both grouping and explicit inheritance. Preserve block and
run-in outer roles as two further variants. Use [root blockification](https://www.w3.org/TR/css-display-3/#transformations)
after inheritance. Internal roles become ordinary blocks at the root.
Keep complete-token rejection for unsupported values, including the two
level container keywords. There is no new field in computed style.

[CSS Ruby 1 §2.1.2](https://www.w3.org/TR/css-ruby-1/#block-ruby) puts
inline ruby inside a principal box for the other outer roles. Reuse the
existing block box or [run-in plan](166-run-in.md) for that outer box.
Only the block variant supplies a block width. Preserve the original
source link and ID owners even when a run-in moves. Keep the same
replacement path for images and leave the separate reader unchanged.

## One annotation per base

Limit [anonymous box generation](https://www.w3.org/TR/css-ruby-1/#box-fixup)
and [pairing](https://www.w3.org/TR/css-ruby-1/#ruby-pairing) to adjacent
nonempty text levels in horizontal flow. An explicit base followed by
an annotation needs no authored wrapper. A direct text node in ruby
can also supply the base. Ignore hidden siblings, comments and inter-level
white space. Repeat for alternating pairs. Compare visible source bytes
before space collapse for [auto-hiding](https://www.w3.org/TR/css-ruby-1/#hiding).
A duplicate contributes no annotation advance, target, link or paint.

Inspect only queued siblings of the same DOM parent. Validate both
[rows](../../crates/engine/src/styled/ruby/source.rs) before consuming
the annotation. Accept ordinary inline and boxless descendants using
collapsed text. Keep preserved spaces, forced base breaks, replaced
content, block and list descendants on ordinary traversal. Unmatched
nodes remain in source order. The fixture model has no spanning or
multi-level pairing, general box repair, block inlinification, bidi,
vertical writing, overhang, distributed CJK spacing or ruby properties.
No UA rules are added for HTML ruby tags. The author supplies each
display value and any smaller font size.

## Geometry and limits

Use one [column](../../crates/engine/src/styled/ruby.rs) inside the word.
An image surrogate would introduce breaks on both sides. Flattening
into the base text would lose annotation geometry. The ordinary
[break opportunities](https://www.w3.org/TR/css-ruby-1/#break-between)
between Latin words remain available. The wider measured row sets
the advance. Center the shorter row, as for non-CJK text without
internal justification opportunities under [space-around](https://www.w3.org/TR/css-ruby-1/#ruby-align-property).

Follow [interlinear stacking](https://www.w3.org/TR/css-ruby-1/#interlinear-layout)
and [line spacing](https://www.w3.org/TR/css-ruby-1/#line-height) with
the fixture engine's vertically centered em boxes. Reserve symmetric
clearance for each row's vertical padding and border. A base contributes
its line height. An annotation uses font size independently of line
height. After fitting, apply the largest shortfall above the bases once
per line, moving surrounding text, images and outside markers together.
This keeps annotations inside the line, a conservative local convention
where CSS permits overflow. Reuse fragment paint and hit geometry for
both rows. Keep link order independent of vertical order.

Only a candidate pair needs temporary traversal and span buffers. The
HTML arena and depth caps bound visits. Stop at nested ruby roles before
entering them. Row paint can therefore call fragment paint once without
recursing through arbitrary document depth. The word fitter can clone
the candidate while checking a join. Keep the full measured runs for
ordinary font and paint rejection even on overflow. No additional
measurement callback, guest import, fuel or memory allowance.

## Review and rollback

Keep the [pinned calls](../../tests/wpt/README.md#display-selection).
Only nine valid and nine computed observations change classification.
Require the [separate geometry and guest controls](../verification/rendering.md#offline-display-vectors).
Rollback removes the five roles and column path together, restores the
18 known failures and rebuilds the guest. No persisted state or safety
gate changes.
