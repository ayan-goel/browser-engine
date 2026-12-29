# Rendering and fixture formats

**R05 escapes.** Recognize simple and hexadecimal CSS escapes in RGB, RGBA,
HSL and HSLA function names, `text-align`, `letter-spacing`, `word-spacing`, `text-transform`, `text-indent`, `overflow-wrap`, `word-wrap` and `float` values, supported `list-style-type` keywords and the [table roles](../decisions/172-table-flow.md) alongside display
keywords `flex`, `inline-flex`, `grid`, `inline-grid`, `inline-block`, `flow`, `flow-root`, `block`, `inline`, `run-in`, `list-item`, `contents`,
`ruby`, `ruby-base` and `ruby-text`.
Consume at most one optional whitespace terminator after a hex escape.
Continue to reject unsupported escaped selectors without broadening a match.

**CSS subset.** [Fixture styles](../decisions/009-styles.md) resolve
per element, with a 16 px serif initial font and `normal` line height.
The [computed line height](../decisions/180-line-normal.md) keeps that
keyword distinct from an explicit factor of 1.2. Both use 19.2 px
at the initial size.
Linked sheets use a document-scoped lookup. Ignore missing sheets, imports,
unsupported at-rules and unsupported selector lists. Support solid edges
with one to four border colors and physical side shorthands.
[Uniform rounded corners](../decisions/215-rounded-borders.md) apply
to solid or gradient backgrounds and borders. Accept one nonnegative
px, em, ex, rem or percentage radius with an optional second axis
after a slash. Retain straight inner joins for unequal sides. Box percentages resolve during layout.
Metadata stays hidden even with author display overrides.

**Combined effects.** Clip descendants to the rectangular padding
box after applying any explicit element scroll. Decorate the owner
at its original position, then transform the whole group. Move each
text run with its bounds, including runs with unequal axis scales.
Constrain sticky displacement to the document viewport and ordinary
block ancestors. A clipped or transformed ancestor keeps a sticky
descendant in ordinary flow. A transformed sticky box receives only
its transform. Rounded edges affect the owner's fill, border and hits.
Descendant clips remain rectangular.

**Backgrounds.** Support a [single cardinal gradient](../decisions/211-gradients.md)
over the solid background. The image longhand accepts none or a
two-stop linear gradient. Support currentcolor and custom properties.
The shorthand accepts a solid color, an image or one of each. Reset
omitted components. Use the uncut scaled box as the sample domain.
No image or network lookup is available through this value.

**Screen width.** `css::compute_for_width(doc, linked, policy, width)`
returns the computed map and a Boolean. Supply the logical viewport
width in CSS pixels before layout. Apply [bounded media blocks](../decisions/201-media-width.md)
only for finite, nonnegative widths. A true flag means recompute on
width change, even if no active rule matched. The widthless `compute`
and `compute_with_policy` ignore every media block. HTML media attributes
still accept only missing, empty, all or screen values.

**Font shorthand.** In [offline styles](../decisions/198-font-shorthand.md),
accept optional style and weight in either order, size, optional
`/ line-height`, then a comma-separated family list. Size accepts
nonnegative px, em, rem, percent or unitless zero. Weight accepts
normal, bold or 1 through 1000. Style accepts normal or italic. Use
the first supported family with ASCII case-insensitive matching.
Recognize [bundled aliases](#bundled-faces), serif or Georgia for
serif, monospace or Menlo for mono and the [sans-serif families](../decisions/316-public-type.md) for sans. Validate every
fallback. Require a recognized face and reject unquoted global keywords
or `default` in the list. Preserve [height calculations](#calculated-line-height)
and typed inheritance. For example, `font: italic 700 20px/1.5 Georgia`
gives a 30 px line, then a 15 px line on a 10 px child. Omitting the
slash and height resets the parent to normal and gives 24 and 12 px.
Use only pinned faces. Link style uses href presence and never inspects history.

**HTML attributes.** For the [offline subset](../decisions/187-attributes.md),
match presence and the operators `=`, `~=`, `|=`, `^=` and `$=` inside
ordinary compounds. Use an unescaped identifier or quoted string for
each value. Read content attributes even if inline declarations are
blocked. No reflected properties, URL resolution or new lookup path.

**Structural selectors.** Use [element order](../decisions/192-structural.md)
for first, last, only and nth child tests. Accept ASCII case variants
and signed integer formulas with whitespace around the offset sign.
Reject filters and comments inside arguments. Recompute from the
attached DOM before layout, including elements without boxes.

**Functional selector lists.** Parse [compound alternatives](../decisions/197-selector-lists.md)
with the existing type, universal, ID, class, attribute, root and child
tests. Only outer selectors can use child or descendant combinators.
Use forgiving recovery in positive `:is()` and `:where()`, strict
recovery throughout `:not()` and the [R05 limits](../../SPEC.md#rendering).
Never derive a required candidate key from an optional or negated arm.

**Box sizing.** Read the non-inherited [box-sizing](../decisions/188-box-sizing.md)
mode through `Computed::box_sizing()`. Accept one ASCII case-insensitive
identifier including escapes. Support content-box (initial), border-box,
inherit, initial, unset, revert and revert-layer. Both rollback keywords
select content-box in the unlayered fixture cascade. Preserve the prior
winner and subsequent declarations on invalid input. Keep `width()` and
`height()` unchanged. Apply border-box to definite CSS dimensions and
image attribute hints before deriving a missing image side. Preserve
auto dimensions, margins and intrinsic pixels. Use the containing width
for all percentage padding. Withhold a query width if required padding
cannot yet resolve.

**Box limits.** Read min-width, max-width, min-height and max-height under
[ADR 230](../decisions/230-box-limits.md). Minimums start at auto and
maximums at none. Accept one nonnegative px, em, rem or percentage, unitless
zero, the 32-term additive calc or a [responsive comparison](../decisions/271-responsive-limits.md).
Use the [dimension grammar](#calculated-dimensions) with the same term
and byte budgets. A calculated result clamps at zero
after its percentage resolves. Apply inherit, initial, unset and custom
properties to each side alone. Preserve the prior winner on invalid input.
Convert border-box limits like dimensions, then clamp the used content
size with the minimum winning. Keep `width()` and `height()` unchanged.
Resolve width percentages against the containing width and height
percentages only against a definite containing height. A positive
minimum height separates margins as a definite height does. Scale an
image with two auto sides together. Withhold a query width while either
width limit is unknown.

**Solid sRGB.** For [RGB literals](../decisions/125-modern-rgb.md),
accept finite numbers or percentages with either function name. Separate
the three channels with CSS whitespace and allow optional whitespace
around the alpha slash. Comments alone do not supply whitespace. With
commas, use only numbers or only percentages for the first three channels
and a comma for optional alpha. Clamp numeric RGB to 0–255, numeric alpha
to 0–1 and percentages to 0–100%. Default alpha to opaque. Round to the
nearest byte with ties up. Count all argument bytes including comments
against the 1,024-byte limit. Reject the entire unsupported, malformed
or oversized declaration. Preserve earlier values and following declarations.

For [HSL literals](../decisions/193-hsl.md), use the same separators,
alpha conversion and argument limit. Wrap unitless degrees and unescaped
deg, grad, rad or turn angles. Accept saturation and lightness as
percentages or, only in space syntax, numbers in the same 0–100 range.
Clamp both before converting to straight sRGB. Reject missing components,
relative colors and math in any HSL channel, including alpha.

For [calculated RGB channels](../decisions/146-rgb-calc.md), accept `calc()`
and `sign()` with grouped sums, differences, numeric scaling and division
by numbers. Keep percentages separate from numbers. Permit px, em and
rem in length arguments to `sign()`. Each channel allows 32 operands
and 32 nested groups or functions inside its outer calculation. Resolve
signed zero and nonfinite arithmetic before final clamping. Treat a
final NaN as zero. Missing channels remain unsupported.

For [custom properties](../decisions/154-variable-color.md), match
`:root` with class specificity and preserve the case of decoded names.
Compute definitions per element before using them in `color`, `background`,
`background-color`, `border-color`, `border` and the
[supported box values](../decisions/207-variable-edges.md).
Inherit computed tokens. Resolve edge sums in the consuming element's
font context. Preserve percentages for layout. Invalid computed
shorthands unset all their affected sides together.
Accept a comma fallback, including an empty one, for missing or invalid
variables. Treat cycles as invalid even through an unused fallback.
Reject malformed references before cascade. Invalid computed foreground
inherits, background becomes transparent and border color uses currentcolor.
Reset width and style too for an invalid border shorthand. Keep the
[per-value bounds](../decisions/154-variable-color.md#bounds-and-rollback)
separate from the channel math limits.

**Position.** In [styled fixtures](../decisions/182-position-flow.md),
accept one ASCII case-insensitive identifier, including escapes.
The supported schemes are static, relative, absolute, fixed and sticky. Resolve inherit
explicitly. Initial, unset, revert and revert-layer select static in
the single unlayered author cascade. Preserve the prior value on
invalid input. [Absolute and fixed boxes](../decisions/266-absolute-insets.md)
use the physical inset rules below. With both opposing offsets resolve
automatic dimensions from the remaining space, then distribute any
surplus between automatic margins. A single offset keeps shrink-to-fit
width. Resolve percentages against the nearest supported padding box
or the known viewport width. The API supplies no viewport height. Apply the viewport offset to document ink
and clips only. Keep fixed ink out of scrollable height and call
`Scene::hit_test_scrolled(x, y, scroll)` with a clipped viewport point
in CSS pixels. Use `Scene::link_scroll_target` for keyboard focus
so a fixed link never scrolls unrelated document content. Document
bands still slice one unscrolled painting.

[Relative blocks](../decisions/265-relative-blocks.md) accept signed lengths,
percentages, auto and additive calculations for top, right, bottom and left.
The inset shorthand expands its one to four sides as for margins. Accept
explicit inheritance, reset keywords and variable substitution. Left beats
right and top beats bottom in horizontal LTR flow. An unresolved vertical
percentage acts as auto. The offset affects paint and hits only after the
box and its descendants have finished normal layout.

In [sticky block flow](../decisions/214-sticky-flow.md), retain the
normal size and following sibling position. Apply top to ordinary
non-root blocks under block or flow-root ancestors in page coordinates.
Allow signed px, em and rem, unitless zero or auto. Reserve a positive
bottom margin inside the parent's content edge. Keep the header in front
of ordinary content even at auto. Order positioned siblings by z-index
then source rank, with auto at zero and integral values from zero
through 2,147,483,647. Top and z-index default to auto and require
explicit inheritance. Invalid declarations leave earlier choices intact.
Nested stickiness and separate scrolling containers remain outside
the page constraint.

**Text alignment.** [ADR 189](../decisions/189-text-align.md) accepts
one of start, left, center, right and end. Read the exact inherited
keyword from `Computed::text_align()`. Initial selects start. Inherit,
unset, revert and revert-layer use the parent in this fixture cascade.
Align a line as a unit using the block's value, including wrapped and
forced lines, cell contents and the insides of floated boxes. Measure
tabs before alignment. Hang pre-wrap trailing spaces and tabs at a soft
break without moving earlier break-spaces or losing their link surface.

**Normal flow display.** Match [flow aliases](../decisions/118-display-flow.md)
as ASCII case-insensitive identifiers. Comments can separate two keywords
without spaces. A comment inside one keyword splits it into distinct tokens.
Reject extra tokens, duplicate keywords and unsupported modes as a unit.
Preserve earlier declarations and continue at the next declaration boundary.

For [horizontal floats](../decisions/183-float-flow.md), expose the
non-inherited side through `Computed::float()`. Accept none, left, right
and CSS-wide keywords. Float after blockification, ignoring the side
on the document element, flex and grid items and boxless elements.
Use the full containing width for shrink-to-fit and percentage sizing.
Pack leading margin boxes on their requested sides. Keep following
normal lines between overlapping floats and restore their full width
on expiry. Contain internal floats at independent formatting boundaries.
Finish existing inline content before a later float.

An [atomic flow root](../decisions/171-atomic-flow.md) accepts
`inline-block` alone or `flow-root` with either `inline` or `run-in` and
optional `list-item`, in any order. Fit its entire margin box in the
outer line. Set auto margins to zero. Use the receiving content width
for percentages and shrink auto width between the widest group and
the preferred unwrapped width. Lay out children independently, with
an inside label for marked containers. Include the last child margin
in auto height. Keep fixed-height overflow visible. Align its last
in-flow line baseline or the bottom margin edge if there is no line.
Blockify the document element to ordinary flow with its marker flag.

For [implicit grids](../decisions/177-grid-flow.md), keep three outer
roles and adjust item display through contents wrappers. Place a row
per blockified child and per contiguous group of rendered text. Use
the largest minimum contribution as a floor on the single auto column.
Fit an inline or run-in grid between the minimum and preferred widths
and align to the first row. Resolve item widths against the used track.
Include both margins in each row without adjoining its neighbors.
Share surplus height equally, stretching auto boxes with fixed margins.
Any property below selects explicit tracks instead.

For [single-line flex](../decisions/176-flex-flow.md), accept `flex`
alone or with one outer role in either order. Accept `inline-flex`
alone. Blockify direct box children through contents wrappers. Keep
anonymous text runs together and omit all-whitespace runs. Use the
declared or preferred width as the basis and shrink in proportion
to that width down to the capped content minimum. Share positive
free space among automatic horizontal margins. Stretch auto heights
and keep fixed-height overflow visible. Inline and run-in variants
fit as a unit and align on the first item. A flex item's final width
is unavailable as a query basis during cascade.

[Item order](../decisions/264-item-order.md) takes one signed, unitless
integer value in flex and grid. Clamp to 32 bits, default to zero and
accept explicit inherit and reset keywords. Sort stably after grouping
anonymous text. Visual order controls placement and paint. Text runs and
link indices keep their source order. Positioned children remain separate.

For [flex alignment](../decisions/232-flex-layout.md), `gap` takes one or
two values, row then column. Each is `normal` (zero) or a nonnegative
px, em, rem or percentage length. Resolve a percentage against the
matching content dimension and use zero while it is unknown.
`justify-content` accepts normal, stretch, start, end, left, right,
flex-start, flex-end, center, space-between, space-around and space-evenly.
`align-items` accepts normal, stretch, start, end, self-start, self-end,
flex-start, flex-end, center, baseline and first baseline. `align-self`
adds auto. All are non-inherited, take the CSS-wide and rollback
keywords and accept `var()`. Reject anything else as a whole declaration.

`flex-grow` and `flex-shrink` accept one nonnegative number.
`flex-basis` accepts auto, content or a nonnegative length or percentage.
`flex` accepts none, or one or two adjacent factors and an optional basis
on either side. Omitted parts are 1, 1 and zero. Two factors must
precede a bare zero basis. The basis follows `box-sizing`. Auto reads
the width. An unknown percentage uses the content. Growth and shrinking
stop at the content minimum, capped by a definite width. Table items
flex their slot, not their grid, and ignore the basis.

`flex-direction` accepts row, row-reverse, column and column-reverse.
In a column, gaps, factors and justify-content use the height and the
align properties use the width. A stretched automatic width fills the
container. Other automatic widths fit the content. Left and right act
as start. Baseline alignment acts as start. An automatic container
height leaves no space to distribute. Start and end keep their physical
edge under reversal, while normal, flex-start and flex-end follow it.
Form controls keep their natural height. A child's percentage height
sees a height set by column flexing only if the column's height is
definite and the item has an explicit minimum height and a definite
basis. An item with an automatic minimum exposes its declared height.

`flex-wrap` accepts nowrap, wrap and wrap-reverse. `flex-flow` takes
a direction, a wrap keyword or both in either order and resets the
omitted one. `align-content` accepts the justify-content keywords except
left and right. Break a row before an item whose size, margins and gap
would exceed the width. Size, justify and align each line on its own.
Normal and stretch share a positive remainder of a definite height
equally among lines. The row gap separates lines. In wrap-reverse the
first line is lowest and flex-start, flex-end, normal and stretch use
the swapped edges. Columns compute these values but keep one line.

[Box limits](../decisions/230-box-limits.md) clamp items while factors
resolve. The space they free or claim goes to the other items. An
explicit minimum replaces the content minimum on the main axis. Rows
break by limited sizes. Stretching stops at a maximum. A minimum or
maximum container height counts as definite where it changes the
natural height, so a column can grow, shrink or distribute within it.

End and center can overflow the start edge. The three space modes place
overflowing items from the start. Automatic margins absorb positive free
space on both axes before alignment. An item that is not stretched keeps
its content height. Without a line of text its baseline is the bottom
border edge. An aligned container exposes the shared baseline, or that
of its first item. Table items align inside their existing slot. A
positioned child keeps its static origin at the content start. In an
[implicit grid](../decisions/177-grid-flow.md) the row gap separates rows
before surplus height is shared.

For [grid tracks](../decisions/243-grid-tracks.md), `grid-template-columns`
and `grid-template-rows` accept none or a list of track sizes. A size is a
nonnegative px, em, rem or percentage length, additive calc, a nonnegative
fr, auto, min-content, max-content or `minmax()` without a flexible minimum.
`repeat()` takes a count from 1 to 1,000, auto-fill or auto-fit. One list
may repeat automatically once if every track has a definite side. A list
above 1,000 tracks is invalid. `grid-auto-columns` and `grid-auto-rows`
accept sizes without repeat. `grid-auto-flow` accepts row or column.

`grid-column` and `grid-row` take one or two of auto, a nonzero integer or
span with a positive integer, separated by a slash. An omitted end is auto.
Both have start and end longhands. Lines more than 1,000 tracks from the
first explicit one clamp to that edge. `justify-items` and `justify-self`
accept the align-items keywords, left and right, and the latter auto. All
are non-inherited, take the CSS-wide and rollback keywords and accept
`var()`. Reject names, areas, dense, subgrid, `fit-content()`, the other
shorthands and anything else as a whole declaration.

Place items with both lines first, then those locked to a row, then the
rest sparsely in order-modified sequence. Size columns, format each item once at its
area's width, then size rows. An unknown percentage track acts as auto.
Percentage rows then resolve against the resulting height. Empty auto-fit
tracks and their gaps collapse. `justify-content` and `align-content`
distribute tracks, with normal and stretch enlarging automatic ones.
Percentages on an item use its area. Its height is definite there only if
every row it covers ignores contents, so `minmax(0,1fr)` in a definite
height qualifies and `1fr` does not. Baseline items share the lowest
baseline of their first row. Pictures and controls keep their size unless
stretch is explicit, and controls always keep their natural height.

One budget of 65,536 slots per document and pass pays for explicit tracks,
cells after an item's first and tracks skipped to reach a line. Beyond it
a template becomes implicit and an item takes one automatic cell.

For [block tables](../decisions/172-table-flow.md), retain explicit
CSS roles independently of tag names. Group orphan rows and cells,
including through boxless wrappers. Suppress hidden descendants before
measuring. Use the first header and footer at the visual edges and
keep duplicate groups in normal order. Size non-spanning columns
between their minimum and preferred widths, then place cell contents
with separate borders and the computed spacing and alignment. Count px table,
row and cell heights as minima. Do not resolve table or cell width
as a definite query basis before layout. Keep image and break handling
separate from structural roles.

For [inline and run-in tables](../decisions/178-table-roles.md),
use the receiving width, first row baseline and one indivisible
margin box. Repair orphan roles under inline parents with inline
tables. [Automatic widths](../decisions/256-table-widths.md) account for
column and group declarations after measuring cell content. Empty groups
supply a single track with the declared group width. With explicit columns,
only automatic layout uses the group length for auto-width children. A
group percentage never repeats across explicit columns.
[Automatic spans](../decisions/261-automatic-spans.md) drop unused columns
without a positive width, settle equal spans in column order and distinguish
zero percentage shares from unsized columns. Paint group and column backgrounds under
rows. Exclude ignored descendants from image scans and placement.
Wrap top captions at the table border width and include their minimum
outer width when sizing the table.

For [fixed tables](../decisions/260-fixed-tables.md) with non-auto width,
choose tracks from columns and first-row cells. Distribute space left
after lengths and percentages equally to unspecified tracks. Keep slots
covered by spans within the existing budget, even if no cell starts there.
Respect later rows for placement and row height only once the grid is known.

A [flow run-in](../decisions/166-run-in.md) accepts optional `flow` and
`list-item` once each in any order. Assemble adjacent inline-content
run-ins through hidden siblings, comments and contents wrappers.
Keep intervening whitespace with the sequence. Allow a collapsible
gap before the receiving block and retain its normal text processing.
A preserved gap before a block ends eligibility. Insert the sequence
after the marker of the deepest immediately following ordinary block.
Independent roots, block images and forced breaks end descent.
Start a fresh line group on fallback. Use the source style, link,
counter and ID owner, and the destination width and line geometry.
For a run-in list item, put its label and preserved space inside the
inline box. A nested run-in in the same inline context computes to
the corresponding inline role and keeps its inner mode and marker.
Share the measured marker with ordinary
inline items. Convert block children of plain run-ins to atomic
inlines through ordinary inline and boxless ancestors. Leave the
contents of an independent root in their own context.

**[Horizontal ruby](../decisions/174-ruby-flow.md).** Accept one `ruby`
with optional `inline`, `block` or `run-in` in either order. Use inline
by default and inside a run-in for a nested run-in ruby. Require
`ruby-base` and `ruby-text` alone. Pair an explicit base or a single
text child of a ruby container with the next annotation. Use existing
styles and links inside both levels. Center each row in the wider
advance and keep both in one word. Suppress a duplicate annotation.
Use the base line height and reserve the extra space needed above it
for the annotation's em box. Keep HTML tag defaults and fonts unchanged.

A [block flow root](../decisions/155-flow-root.md) takes one `flow-root`
and optionally one `list-item` and one `block` in any order. Keep the
child margins inside the independent block, even at zero height.
Adjoin its outer margins only to neighboring blocks in the supported
sibling model. A flow root separates the preceding and following
gaps even if empty. An ordinary empty block with zero or auto height,
no vertical border or padding, no visible marker, no line and no child
box allows the gaps to join. Combine the largest positive and most
negative values once. General parent-child collapse remains unsupported.

Accept [`contents`](../decisions/137-display-contents.md) as a standalone
keyword. Adjust the document element to block and the listed exceptional
elements to none before discovery or layout. Keep ordinary wrappers in
the computed map. Pass through the containing block and skip wrapper
edges, sizing, backgrounds, anchor coordinates and hit regions. Preserve
child selectors, inherited text styles, link ownership and boxed targets.
Boxless containers cannot provide a [query width](#calculated-line-height).

**[List items](../decisions/145-list-flow.md).** In styled fixtures,
select items explicitly, for example `li { display: list-item }`.
Choose block, inline or run-in as the outer role and flow or flow-root
as the inner mode of the principal box. Default
`list-style-type` to disc, with decimal on `ol` and disc on `ul`. Inherit
through ordinary and boxless ancestors. Accept none to omit the marker while counting the item.
Boxed `ol` and `ul` restart numbering. Accept complete signed 32-bit
integers for `ol start` and ordered `li value`, ignoring invalid values.
Outside lists, an implicit counter covers the initiating item, its
descendants and following siblings with their descendants. A block marker
uses the item font, color and link with a half-em gap before the left
border. Keep the gap outside hit testing. Preserve the separate M1 reader.

For [inline items](../decisions/164-inline-list.md), specify `inline`
and `list-item`, optionally with `flow`, in any order. Share the counter
with block items. On the root, compute the block list-item mode.
Otherwise measure a separate marker with a preserved trailing space
inside the first fragment. Include the suffix in line fitting and link
hits. Keep an immediately following word with the marker and keep
the marker with a directly marked atomic image. Preserve focus on
marker-only links. Omit the run and its advance for marker type none.

## Text spacing and case

Inherit four [text properties](../decisions/231-text-spacing.md).

| Property | Values | Computed accessor |
| --- | --- | --- |
| letter-spacing | normal or a signed px, em or rem length | `letter_spacing()` in pixels |
| word-spacing | normal or a signed px, em or rem length | `word_spacing()` in pixels |
| text-transform | none, uppercase, lowercase or capitalize | `text_transform()` |
| text-indent | a signed px, em or rem length or a percentage | `text_indent()` |

Accept bare zero as a length. Resolve em against the declaring element's
font and inherit the pixels. Ignore a declaration with any other value,
including `calc()`, `var()`, percentage spacing, several transforms or
the indentation keywords. Form controls start from the initial values
and accept the first three on their own label.

`Run::text` holds source characters. `Run::rendered()` returns the
painted characters. `Run::prefix(end, measure)` returns the advance
before a source byte offset on a scalar boundary. The optional
`Run::effect` is absent when both texts and advances agree. Custom
measurement functions receive rendered text without spacing.

Add letter spacing after every base with its marks, including the last
on a line. Skip zero-width format characters. Add word spacing after
U+0020 and U+00A0. Keep kerning. Clamp a run's advance at zero.
Capitalize the first alphanumeric scalar of each word. Apostrophes,
full stops, underscores, soft hyphens and marks do not end a word, and
inline edges, line cuts and ruby columns do not start one.

Indent the first line that contains content or a forced break. Skip
anonymous lines after a child block. Resolve a percentage against the
containing content width, or zero in an intrinsic pass. The indentation
has no paint or hit of its own.

## Generated content

Accept `::before` and `::after`, or their single-colon forms, at the end
of a selector. Each adds the weight of one type selector. See
[ADR 242](../decisions/242-generated-content.md).

| Property | Values |
| --- | --- |
| content | none, normal, or 1–16 strings, `attr(name)` and `counter(name)` pieces with at most 4,096 literal bytes |
| clear | none or both, on in-flow blocks |
| counter-reset, counter-increment | none, or 1–8 names, each with an optional 32-bit integer |

Decode CSS string escapes, including line continuations. Replace NUL,
surrogates and values past U+10FFFF with U+FFFD. Match attribute names in
lowercase. Match counter names exactly and write values in decimal. An
unknown counter reads zero. Accept custom properties in `content`. A box exists only when
its content is a list and its display is not none.

The computed map holds each generated box under a handle past the end of
the document's own nodes. `Document::get` returns nothing for it. Layout
drops every generated box when the document has gained nodes since.

`Run::generated()` marks text that the document lacks. Leave such runs
out of search, selection, copied text and link names. Expose them as
static text to accessibility. `Effect::generated` is part of the public
effect and false by default.

## Box effects

| Property | Values | Computed accessor |
| --- | --- | --- |
| visibility | visible or hidden, inherited | `hidden()` |
| opacity | a number or percentage, clamped to 0–1 | `opacity()` |
| box-shadow | none or 1–8 outer layers of two offsets, blur, spread and a color | `shadows()` |

A hidden box takes its usual space. It adds no display item, text run,
link or hit area. Visible descendants keep theirs. See
[ADR 242](../decisions/242-generated-content.md#hidden-boxes).

`Paint::Group` and `Paint::GroupEnd` bracket a [faded group](../decisions/242-generated-content.md#opacity-groups).
Both have empty bounds and take no hit. Playback refuses unpaired marks
with `InvalidGeometry` and work past the group limits with `Limit`.

`Paint::Shadow` keeps the casting box as its bounds. The [ink](../decisions/242-generated-content.md#outer-shadows)
lies outside them and `Paint::inert()` excludes it from hits. Lengths are
px, em, rem or bare zero. Blur past 128 px clamps. A frame past the shadow
budget fails with `Limit`.

## Bundled faces

In [eligible sheets](../decisions/221-bundled-faces.md), accept
`@font-face` without a prelude, including inside matching media blocks.

```css
@font-face {
  font-family: "Guide Code";
  src: url("bundled/fonts/LiberationMono-Bold.ttf") format("truetype");
  font-weight: 700;
}
code { font: bold 20px/24px Guide Code, serif }
```

Require one family and one source. Allow a nonblank quoted name
without escapes or a sequence of unescaped identifiers joined with
single spaces. Compare names ignoring ASCII case. Reserve built-in
families and generic names. Exclude unquoted CSS-wide keywords and
`default`. Limit normalized names to 128 UTF-8 bytes, rule bodies to
1,024 bytes and distinct aliases to 64 per pass. Ignore excess names.
Accept a single literal `url()`, optionally quoted, with the exact
prefix `bundled/fonts/`, then `LiberationSerif-` or `LiberationMono-`,
then `Regular.ttf`, `Bold.ttf`, `Italic.ttf` or `BoldItalic.ttf`.
Allow a trailing `format(truetype)` with optional quotes. There is no
path resolution, local font lookup or resource discovery.

Allow one optional weight and one style, both initially normal. Apply
the shorthand thresholds, with bold beginning at 600. Reject the
rule for any other descriptor, duplicate, malformed or unsupported
value. The last valid definition wins each slot. Match the first
available family in either property, preferring matching style over
matching weight. Inherit the requested family and traits, then measure
and paint with the selected physical file.

## Static form controls

In [styled fixtures](../decisions/210-form-paint.md), use the markup
value for text (also missing type), email, search, tel, url, number,
password, button, reset and submit inputs. Strip CR and LF from fields.
For passwords retain only one bullet per remaining Unicode scalar for
display. Only empty non-password text fields show a placeholder.
Use “Submit” and “Reset” for absent values on those buttons. A button
element uses its sole text child or an empty label. Collapse ASCII
whitespace in captions. Leave richer button children in normal flow.
Read checked and disabled by presence. Suppress hidden inputs.

Fields reserve 20 zero advances. Accept an integer size from 1 through
256 in place of 20. Buttons reserve their caption. Both use the larger
of font size and line height for content height. Add 2 px of vertical
padding per side and 3 px horizontally for fields or 7 px for buttons.

[Static choices](../decisions/259-form-boxes.md) use border-box sizing.
A closed choice reserves 16 px beside its widest option and adds 4 px
horizontal and 1 px vertical padding per side. A list adds 2 px per side
horizontally. A size from 2 through 256 makes a list. Multiple choices
always use a list, defaulting to four rows and accepting 1 through 256.
Out-of-range counts use the defaults. A textarea reserves 20 zero advances
and two lines, plus 2 px padding per side. Accept rows and cols from 1
through 1,000 each. Clip all lines and hits to the content area.

Use 11 px square checkbox content and a 13 px radio ring. Center
marks in the largest inscribed square. The radio has transparent
paper and no default border. Give other controls a 1 px solid
#5a646e border with white paper or #eff2f5 for buttons. Disabled
controls default to #646e78 ink and, except for the radio, #a0abb5
edges and #e6eaee paper. Honor author colors, edges, dimensions and
box sizing. Keep the HTML label in normal flow. No live value,
activation, grouping or form transmission follows from painting.

## Logical edges

For [horizontal LTR](../decisions/199-logical-edges.md) use the same
margin or padding slots for physical and logical declarations. Accept
one or two whitespace-separated components for an axis, one for a
longhand and a single CSS-wide keyword for either. The second value
defaults to the first. Use the [edge calculation limits](#calculated-edges)
per component. Accept auto only on margins. An invalid component or
extra value leaves all earlier choices intact.

Inherit copies the corresponding computed side. Initial and unset
select zero. Revert and revert-layer expose that element's built-in
side in this unlayered subset, including font-relative list margins
and the 40 px left list padding. Apply those rules to physical edges
too. The identifier grammar is unchanged. RTL and vertical writing
remain unsupported.

## Calculated edges

Margin and padding shorthands and longhands admit a flat `calc()` of
1–32 signed px, em, rem, ex or percentage terms in at most 1,024 argument
bytes. Require whitespace on both sides of binary `+` and `-`. Reject the
whole declaration for missing units (even zero), other operators, groups,
nested functions, unknown units, nonfinite numbers or coefficient overflow.
Use the [font-relative fallback](https://www.w3.org/TR/css-values-4/#ex)
of half an em for ex because fixture styles receive no x-height metric.
Keep standalone units and other property grammars unchanged.

Resolve font units with the element and root sizes before inheritance.
For edges, retain mixed pixel and percentage contributions through reflow. Allow
signed margins. Apply the padding minimum after resolution, including
after adding the percentage contribution for each containing width.
Continue rejecting negative literal padding. See [ADR 085](../decisions/085-calculated-edges.md).

## Calculated dimensions

Width, height and their logical aliases accept the same flat sums as
[edges](#calculated-edges). Resolve font units once on the declaring
element. A calculation containing a percentage still needs a definite
basis if the coefficient is zero. Preserve that dependence through
inheritance and reflow. Use the containing width or definite height,
then floor at zero and convert border-box dimensions to content sizes.
Keep earlier values for malformed sums and the existing unset behavior
for failed variable substitution. See [ADR 269](../decisions/269-calculated-dimensions.md).

For [comparison functions](../decisions/270-size-comparisons.md),
share the flat sum limits across all comma-separated arguments.
Allow one explicit calc wrapper per argument. Accept one or more
arguments for min or max with at most one percentage-dependent sum.
Clamp takes three arguments, two fixed bounds around a fixed sum
or a single percentage. Compare before applying the zero floor,
with the lower bound winning crossed clamp limits. Preserve the
dependence on a percentage basis through inheritance and reflow.

## Calculated line height

Extend [flat sums](../decisions/110-line-calc.md) for line height with
[typed arithmetic](../decisions/115-line-sign.md). Inside `calc()`, accept
numbers, the edge units above, `cqw`, parentheses, `sign()` and products
with at least one numeric operand. Require compatible summands and the
same additive whitespace. Share 32 literal terms and 1,024 argument bytes
across the expression. Allow 32 nested groups or functions. Reject invalid
or excessive declarations as a unit.

For `container-type`, support `normal` and `inline-size` in horizontal flow.
Resolve `cqw` against the nearest ancestor container's content width when
its block container, including an atomic one, has an explicit length
or a percentage with a known block basis. A percentage depending on
a run-in's destination is unresolved until layout.
Ignore a height requiring an unavailable width, including auto widths and
the absent small viewport fallback. Resolve percentages against the
element's computed font. Evaluate signed operands before clamping the
result to a nonnegative finite value. Inherit numbers as factors and
lengths or percentages as pixels. Container calculations alone do not
require a new style pass on resize. Recompute them with the rest of
the cascade when the screen width flag requires a fresh pass.
Negative literals remain invalid.

## Table spans

Under [ADR 233](../decisions/233-table-spans.md) parse `colspan` and
`rowspan` as HTML non-negative integers on `td` and `th` only. Allow
leading ASCII whitespace, one sign and trailing text.

| Attribute | Range | Zero | Invalid |
| --- | --- | --- | --- |
| colspan | 1–1,000 | 1 | 1 |
| rowspan | 0–65,534 | Rest of the row group | 1 |

Clip rows to the group, then charge columns × rows − 1 to a budget of
65,536 per document in box repair order. A refused cell is
1 × 1 and leaves the budget unchanged. Drop columns where no cell starts
and no column box exists. Overlapping cells both keep their slots.

Read `Computed::vertical_align()` on cells. Accept one of `top`,
`middle`, `bottom` and `baseline`, or a CSS-wide keyword. `initial` and
`unset` mean baseline. `revert`, `revert-layer` and no declaration
mean the [HTML default](#html-defaults). Other values leave the earlier declaration in place.

`border-spacing` takes a horizontal and an optional vertical length in
px, em or rem. One value sets both. `unset` inherits, and so do the
rollback keywords outside an HTML `table`. Reject negative, percentage, nonzero unitless and extra values.

`border-collapse` takes `separate` or `collapse` with the same keywords.
A collapsed grid ignores spacing and the table's padding and radius. A
border of width w covers ⌊w ÷ 2⌋ px before its grid line and the rest
after it. Charge rows × columns to the slot budget. A refused grid uses
separate borders without spacing.

## HTML tree

Under [ADR 248](../decisions/248-html-tree.md) `html::parse` returns the tree
that the HTML Standard gives a document without scripts. `Document::quirks()`
returns the mode its document type selects. `html`,
`head` and `body` always exist, a `table` holds rows only through a group, and
an omitted end tag never nests an item, option, cell or row in the one before.
Handles stay
bound to the document. Child order is reading order, which a handle does not
imply, since misplaced content can move ahead of earlier nodes.

| Exceeded | Error |
| --- | --- |
| 256 ancestors in the tree or 256 open elements | `Limit("nesting")` |
| 100,000 nodes, copies included | `Limit("nodes")` |
| 256 attributes on a tag, or on `html` or `body` after repeats | `Limit("attributes")` |
| 16,777,216 visited entries | `Limit("tree steps")` |
| 4 MiB of copied attributes, at 64 bytes each plus text | `Limit("copied attributes")` |

An error returns no partial tree.

## Foreign content

Under [ADR 250](../decisions/250-foreign-content.md) the outermost `svg` and
`math` are elements. Below `svg` every SVG element is `NodeKind::Foreign`, with
names and attributes in their own case. Below `math`, so are `annotation`,
`annotation-xml`, nested roots and names that HTML also uses. A `Foreign` node
has no style, box, link, script or resource, and neither has anything in it.
Edits refuse it with `NotElement`. It counts toward nodes and depth.

`Paint::Blank` marks the box of a drawing or an `iframe`. It paints only a focus
ring and answers hits for its link. `Document::label` returns the text of a
drawing's first `title`, or nothing.

## HTML defaults

Under [ADR 247](../decisions/247-html-defaults.md) fill these values before
any author rule. Elements not listed keep their earlier defaults.

| Element | Value |
| --- | --- |
| table | `display:table`, border-box sizing, 2 px spacing, separate borders, no text indent |
| thead, tbody, tfoot, tr, td, th, caption, colgroup, col | The matching table role |
| thead, tbody, tfoot and a `tr` directly in a `table` | `vertical-align:middle` |
| Other tr, all td and th | `vertical-align:inherit` |
| td, th | 1 px padding |
| th | Bold. Centered when the parent's `text-align` is `start`, else inherited |
| caption, center | Centered text. `center` is a block |
| dl, figure, dd | Vertical margins of 1em on the first two. 40 px at both sides of a figure and left of `dd` |
| dl, ol, ul inside a dl, ol, ul, dir or menu | No vertical margins |
| dt, figcaption | Block |
| form directly in a table, group or row | Never displayed |
| hr | 1 px solid border in gray `currentcolor`, .5em auto margins |
| fieldset | 2 px solid silver border, .35em .75em .625em padding, 2 px side margins |
| legend | Block with 2 px side padding |
| sub, sup, small | `font-size` ÷ 1.2. The first two also reset `line-height` to `normal` |
| big | `font-size` × 1.2 |
| mark | Black on yellow |
| address, cite, dfn, var | Italic |
| tt | Monospace |
| ins | Underlined |

Read legacy attributes only where this table names them. An author rule for
the same property wins at any specificity, and `revert` drops the attribute
together with that rule.

| Attribute | On | Effect |
| --- | --- | --- |
| width | table, td, th | Nonzero HTML dimension, px or % |
| width | col, hr | HTML dimension, zero included |
| height | td, th | Nonzero HTML dimension, px or % |
| height | table, thead, tbody, tfoot, tr | HTML dimension, zero included |
| cellspacing | table | `border-spacing` in px |
| cellpadding | table | Padding of that table's own cells |
| border | table | Solid border in `currentcolor`. Nonzero also gives cells 1 px. Unreadable means 1 |
| align | table | `left` and `right` float, `center` sets auto side margins |
| align | hr | Side margins |
| align | thead, tbody, tfoot, tr, td, th | `left`, `right`, `center`, `middle` or `absmiddle` text |
| valign | The same six | `top`, `middle`, `bottom` or `baseline` |
| bgcolor | table and the same six | HTML legacy color |

Clamp each number to 16,777,216. Find a cell's table within three ancestors
that are rows, groups or the table. Truncate a legacy color to 128
characters. Ignore one that is a plain word outside the supported names.

## Fixture rendering

**Fixture compositor.** [ADR 021](../decisions/021-cpu-paint.md) defines the
CPU frame. Pin twelve Liberation Serif, Sans and Mono faces. Center ascent and descent
in each line. Replay items against their own document images, clipping at pixel
centers. Composite onto white. Return opaque top-down RGBA8. The painter's
text masks and [glyph geometry](../../crates/engine/src/font/shapes.rs)
expire with the document. Reserve at most 4,096 shapes and 131,072 spans
in the geometry cache. Charge per-run outline, segment, crossing and write
limits even on reuse. Resolve winding before translating fractional x
positions to the 4×4 sample grid.
[Skip box intersection](../decisions/138-paint-work.md) only after
projection checks. Clip text by its ink and decorations independently
of the fill and image visibility test.
Reuse the [physical viewport](../decisions/157-paint-index.md) for one
frame only. Project and intersect explicit item clips in display order.

**Frame transfer.** The offline bridge copies a versioned, owned metadata
snapshot and presents an opaque RGBA viewport produced in Rust. The native
view supplies physical dimensions and backing scale. Use the same bundled
face for prefix widths, wrapping and glyph masks. Refuse paint and measurement
requests for stale generations. Version 5 adds one flag per text row for
[generated text](#generated-content). This in-process ABI is limited to fixtures,
never public renderer IPC.

**Font subset.** [ADR 014](../decisions/014-fonts.md) defines the pinned
TrueType fixture. Support Unicode cmap 4/12, horizontal metrics, legacy kerning,
simple and compound outlines, Latin clusters, approximate combining marks
and unhinted 4×4 coverage. Never execute font bytecode. A cancelled operation
cannot publish a partial mask.

For already positioned text see [supplied RTL runs](#supplied-rtl-runs).

For [joined candidates](../decisions/165-line-speed.md), v2/v4 raster
layout and the native M6 examples use one exact design-unit prefix per
layout pass. [Positioned extensions](../decisions/173-metrics-speed.md)
keep the last advancing glyph for kerning and restart the whole run on
a leading mark. Keep custom measurement functions independent of this state.
For [standalone words](../decisions/190-short-layout.md) defer the
key borrow and initialization until admission. A printable prefix can
continue into mixed text only at a scalar boundary. A combining mark
still requires whole-run positioning.

**Styled fixture.** `fixture://reader/color.html` adds a third document,
with one linked stylesheet and three compiled images. Each resource class
has its own exact allowlist. Keep decoded images with their scene.
On [reader traversal](../decisions/217-reader-restore.md) only, transfer
the complete store with its picture bindings to a fresh parse of the
identical compiled fixture.
Keep computed styles across resizes unless [the cascade depends on
viewport width](../decisions/202-reader-width.md). In that case prepare
referenced bundled images even under hidden ancestors and let current
layout determine visibility. A failed resource cannot grant a new
document destination.

**Styled flow.** Use the CSS viewport as the initial containing block.
Resolve percentage widths, margins and padding against the content width.
An indefinite containing height makes percentage height auto. Collapse only
adjacent vertical block margins. Inline content creates anonymous lines.
Inherit [one of seven modes](../decisions/163-space-finish.md) through `Computed::white_space()`.

| Mode | ASCII whitespace | Soft wrapping |
| --- | --- | --- |
| normal | Collapse | Allow |
| pre | Preserve, breaking at newlines | Suppress |
| [nowrap](../decisions/124-nowrap.md) | Collapse | Suppress |
| [pre-line](../decisions/130-text-breaks.md) | Collapse spaces and tabs, breaking at newlines | Allow |
| pre-wrap | Preserve, breaking at newlines | Allow after each sequence of spaces or tabs |
| break-spaces | Preserve, breaking at newlines | Allow after every space or tab |
| preserve-breaks nowrap | Collapse spaces and tabs, breaking at newlines | Suppress |

Keep the [normal and pre aliases](../decisions/123-space-flow.md).
For pre-line, accept `preserve-breaks` alone or with `wrap` in either order.
Pair it with `nowrap` in either order to suppress soft breaks. In both
modes each normalized LF ends a line, including an empty one. A final LF
creates no extra line after it. Remove adjacent collapsible spaces and
tabs even across inline boundaries. Keep preserved spaces in pre children.

For pre-wrap, accept `preserve` alone or with `wrap` in either order.
Keep trailing spaces and tabs in the scene even when they hang past
the available width. Exclude them from fit while retaining inline edges.
For break-spaces, accept the bare keyword and either order with `wrap`.
Keep the first separator with its word, include all advances in line
fit and retain every trailing space and tab in the scene.
In all three preserving modes, use eight-space tab stops from the block content
edge. Skip a stop less than half a ch away. Keep source tabs in the DOM
and use a blank run with the actual advance in the scene.

Read [trim flags](../decisions/156-space-trim.md) through
`Computed::white_space_trim()`. The mode inherits by default. The flags
reset to none unless specified or explicitly inherited. The shorthand
resets both independently, including under `unset`. Accept a single
trim group containing `none` or a permutation of distinct
`discard-before`, `discard-after` and `discard-inner` keywords.
Use it by itself or with the supported collapse and wrapping components.
Apply `white-space-trim` independently in cascade order.

Remove outside collapsible spaces, tabs and unpreserved newlines at
the selected edges before measuring text. Discard all inner edge
whitespace on inlines. On blocks cut through the last leading LF and
from the first trailing LF, retaining spaces and tabs on content lines.
Explicit breaks, images and child blocks interrupt a whitespace sequence.
Boxless wrappers supply no trim boundary. Hidden content is absent.

Unsupported combinations leave the prior mode and flags intact. Trim collapsed
spaces at line edges. Keep the first space's style and any soft break
in a collapsed sequence. Use the nearest common ancestor's wrapping
mode at inline image boundaries. Keep visible `br` breaks in every mode.
Normal overflow-wrap allows the group to overflow its container.
Under [ADR 194](../decisions/194-overflow-wrap.md), anywhere and
break-word can split an overflowing group between Latin clusters
after taking available ordinary breaks. Preserve U+0300–036F marks
with their base. Honor nowrap, pre and preserve-breaks nowrap.
Only anywhere contributes emergency breaks to minimum widths.
Validate complete font runs before splitting. Keep the last fragment
available to subsequent content.

No clipping at a fixed-height block unless a separate clip applies.
Include horizontal inline margins, padding and borders when choosing breaks.
Keep the left edge on the first fragment and the right on the last. Paint
each fragment's background and solid borders before its contents. Vertical
padding and borders on text extend outside the centered line-height box
without changing the advance. Use the first rendered fragment for inline
IDs after wrapping, retaining the first matching ID in document order.

**R07 placement.** Keep images document-local. Resolve a declared size from
CSS before HTML attributes, compute the missing side from intrinsic ratio
and keep both intrinsic dimensions when neither side is supplied. Reflow
from the same DOM when an image becomes available. Missing images expose
alt text. Size a block image against its parent before resolving auto margins.
Its content box uses the resolved dimensions without an anonymous line.
Reserve declared block dimensions during fallback and lay out alt text inside.
Paint inline images as indivisible fragments with their own hit bounds.
Before decoding, reserve each specified dimension and use the alt text
to size any unknown side. Once available, the intrinsic ratio replaces
that estimate. With no declared dimensions or pixels, flow alt text normally.

### Preferred aspect ratios

[Preferred ratios](../decisions/263-aspect-ratio.md) accept a nonnegative
number or two separated by a slash. Allow one auto keyword before or
after the ratio, or alone. Zero terms and nonfinite quotients act as
auto. Ignore negative terms, units, extra tokens and incomplete ratios.
Support initial, unset, inherit and rollback. An omitted declaration
keeps HTML dimension hints. Use the box-sizing edge for a plain ratio
and the content edge for a fallback. Two definite dimensions win.

### Image fitting

[ADR 262](../decisions/262-image-fitting.md) fits a decoded picture
inside its used content area. Fill stretches both dimensions. Contain
uses the smaller scale and cover the larger. None uses the intrinsic
size. Scale-down chooses contain without enlarging the source.

Both properties start fresh on every element. Fill and centered placement
are the defaults. Support explicit inherit, initial and unset. A lone length
or percentage sets x, a vertical keyword sets y and the other axis centers.
Accept horizontal then vertical components, two keywords in either valid
order or two edge-offset pairs in either axis order. Positions use signed
CSS lengths in the existing simple units and percentages. Clamp lengths
after conversion and percentage values before division to ±16,777,216
to bound extreme offsets. Reject malformed combinations, three components
and calculated offsets as a whole. Clip to the content box and every
ancestor clip. Keep its whole clickable area and focus ring.
Use single precision for the local bitmap destination only. A fitted
image index outside the 32-bit range cannot address a stored image.

**JPEG subset.** Decode one 8-bit baseline Huffman scan in grayscale or
YCbCr (4:4:4, 4:2:2 or 4:2:0). Check restart markers and require a complete
scan and end marker. See [ADR 015](../decisions/015-baseline-jpeg.md).

For [progressive JPEG](../decisions/220-progressive-jpeg.md), follow the
[SOF2 limits](../../SPEC.md#rendering). Require 1×1 grayscale or numeric
component IDs 1, 2, 3 in YCbCr order with 1×1 or 2×2 luma and 1×1
chroma. Send all DC scans in frame order. Allow Huffman table IDs 0 and 1,
8-bit quantizers 0–3 and approximation indices 0–10. Between scans accept
only Huffman table definitions. Reject nonzero restart intervals, arithmetic
coding, missing coefficients, skipped refinement levels and trailing bytes.
Publish only the final frame. Ignore orientation and color profiles.

**GIF subset.** In the document store decode the first GIF87a or GIF89a
image with interlacing, palette selection, offsets and transparency.
Require exact LZW output and a terminated stream. Do not follow later
frames. The separate native
[offline selector](#gif-selection) has no reader or guest entry point.

**External still frames.** [The offline decoder study](../decisions/225-local-codecs.md)
imports only complete RGBA8 frames with checked dimensions and no row padding.
The ordinary encoded-image entry points never delegate to a native codec.

**PNG subset.** The [document store](../decisions/010-image-decoding.md)
accepts noninterlaced grayscale and indexed PNG at depths 1, 2, 4 and 8.
RGB, grayscale with alpha and RGBA require depth 8. Validate chunks, CRC,
zlib and DEFLATE in one dependency-free Rust decoder with bounded history
and a fallible streaming sink. For [packed samples](../decisions/216-packed-png.md)
require one filter byte plus the ceiling of width times depth divided by
eight per row. Filter at a byte distance of one, retain the low padding bits
for prediction and expand only the declared samples, most significant first.

Forbid PLTE on grayscale. Require a nonempty indexed palette before IDAT.
Limit RGB triples to 2, 4, 16 or 256 at the respective depths. Each
visible index must exist. An optional indexed tRNS follows PLTE before
IDAT. It supplies at least one alpha byte and at most one per entry.
Remaining entries are opaque. A grayscale tRNS is a two-byte big-endian
value in the sample range. Compare before scaling to the full byte range.
Publish straight RGBA8 only after all checks. Limit axes to 16,384
pixels and stored images to 100,000 per document in addition to S03.

## Supplied RTL runs

The [offline Rust method](../decisions/227-positioned-glyphs.md) accepts
one nonempty horizontal run in visual order. Each `PositionedGlyph`
has a nonzero `u32` glyph ID within the face and a `u32` cluster byte
offset strictly below the source length. Require an original UTF-8
scalar boundary. Successive offsets may stay equal or decrease.
Start the horizontal pen at zero. For each glyph, add the signed
`i32` design-unit offsets to the current baseline position, positive
right and up. Then move the pen by the signed `i32` horizontal advance.
The caller must reject any nonzero vertical advance.

Return a single [mask](../../crates/engine/src/font/raster.rs) with
signed pixel offsets right and down and the scaled final pen as
advance, including any blank glyphs. Empty input, invalid IDs or
clusters give `Malformed`. Exceeding [S03](../../SPEC.md#security)
gives `Limit`. Keep the face and size errors and `Cancelled` behavior.
Never substitute another glyph or return a partial mask.

## GIF selection

For native offline fixtures only, call `image::gif_frame(bytes, selection)`
with `GifSelection::Index(usize)` or `GifSelection::Centiseconds(u64)`.
Return one straight RGBA8 image at logical screen size before disposal.
Return `Ok(None)` for a missing zero-based index in a valid pass. Reject
invalid sequences even after that index. Apply the [sequence limits](../decisions/222-gif-frames.md)
before decoding or allocating the screen.

Start each pass transparent. Use each frame's local palette when present,
otherwise the global palette. A transparent index leaves underlying
pixels intact. Apply graphic control once to the next image. Disposal
0 and 1 retain its pixels. Disposal 2 resets the whole rectangle to
the global background color, or transparent black for a frame with
transparency or no global table. Disposal 3 restores the prior pixels.
Reject invalid background indices in a supplied global table, reserved
bits and disposal values, duplicate or dangling controls, extra bytes
after the trailer and missing images. Skip comments and unrelated
application data. Plain text, unknown extension labels and controls
waiting for user input are unsupported.

Use half-open intervals in centiseconds. Give each missing or zero
delay one tick so every frame can be sampled. Without loop metadata
play one pass. Accept a single NETSCAPE2.0 or ANIMEXTS1.0 loop block
before the images. A positive little-endian count gives additional
passes and zero repeats indefinitely. Hold the last display after
finite playback. Resolve repeats arithmetically without scheduling
work or observing a clock.
