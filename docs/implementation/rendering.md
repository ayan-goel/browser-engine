# Style, layout, decoding and paint

## HTML tree

The [builder](../../crates/engine/src/html/tree.rs) feeds each token to the
current insertion mode until one consumes it. [Tags](../../crates/engine/src/html/tree/tag.rs)
turn a name into one byte for scope checks. The [open list](../../crates/engine/src/html/tree/open.rs)
records each element's depth in the tree. [Insertion](../../crates/engine/src/html/tree/insert.rs)
picks the parent, or the place ahead of a table, and applies the limits.
[Document changes](../../crates/engine/src/html/dom/build.rs) report the
siblings they passed, which count as steps. See
[ADR 248](../decisions/248-html-tree.md).

[Foreign rules](../../crates/engine/src/html/tree/foreign.rs) take a token
first while an SVG or MathML element is open. The builder tells the tokenizer
after each token, so CDATA and raw text follow the tree. The
[document type](../../crates/engine/src/html/quirks.rs) selects a mode. Quirk
defaults join the [UA slots](../../crates/engine/src/css/ua/quirks.rs), and
[quirk values](../../crates/engine/src/css/quirks.rs) are rewritten only after
ordinary parsing fails. [Natural sizes](../../crates/engine/src/css/graphic.rs)
feed the same [replaced box](../../crates/engine/src/styled/picture.rs) that
decoded pictures use. See [ADR 250](../decisions/250-foreign-content.md).

## M3 fixture styles

[CSS](../../crates/engine/src/css.rs) collects stylesheets before visiting elements
in parent-first order. The [cascade](../../crates/engine/src/css/cascade.rs) sorts
matches by specificity, preserving document order, then applies inline styles
within each importance level. Only the fixture caller supplies linked CSS.
[Temporary matching storage](../decisions/206-cascade.md) belongs to
one pass. Each element starts with fresh candidate and score lists
while reusing the preceding capacity.
The [sheet collector](../../crates/engine/src/css/cascade/sheet.rs)
applies eligibility checks before lookup and appends matching
[media blocks](../../crates/engine/src/css/cascade/media.rs) in place
when a CSS viewport width is supplied. See [ADR 201](../decisions/201-media-width.md).
[Attribute predicates](../../crates/engine/src/css/selector/attribute.rs)
share the [compound matcher](../../crates/engine/src/css/selector.rs).
When needed, the cascade indexes an arm by a required subject attribute
and checks actual values against the DOM after candidate selection.
[Child predicates](../../crates/engine/src/css/selector/child.rs) read
an optional stack of sibling ordinals and totals. The style traversal
updates it once per element. Ancestor matching reads that same stack
at the depth of the candidate.
The M1 layout path remains separate. See [ADR 009](../decisions/009-styles.md).

Each `Computed` entry contains display and position, font and line height, a whitespace
mode and trim flags, an underline flag, colors, dimensions and edges. Box percentages stay in CSS
units, so `Length::Percent(50.)` means half the relevant basis. Layout resolves
them against the containing block. Border widths already account for suppressed sides.
[Logical margin and padding names](../../crates/engine/src/css/dimensions.rs)
select one physical side or an ordered [pair](../../crates/engine/src/css/edges.rs)
before the cascade. Rollback restores element defaults only on winning
sides. The existing accessors expose all four computed values in
physical order. See [ADR 199](../decisions/199-logical-edges.md).
[Logical sizes](../../crates/engine/src/css/declaration/property.rs)
share the physical dimension and limit slots. [Insets](../../crates/engine/src/css/sticky.rs)
reuse the same side mapping as margins. See [ADR 268](../decisions/268-logical-sizing.md).
[Box sizing](../../crates/engine/src/css/box_sizing.rs) converts declared
dimensions to content dimensions for layout and known query widths.
The [unit tags](../../crates/engine/src/css/lengths.rs) share one byte for
the two axes so the mode fits alongside them. See [ADR 188](../decisions/188-box-sizing.md).
[Box limits](../../crates/engine/src/css/limits.rs) live in the optional
effects and yield one ordered content interval per axis. The
[layout helper](../../crates/engine/src/styled/limits.rs) names the current
pass, so cyclic percentages resolve only on placement. See
[ADR 230](../decisions/230-box-limits.md).
The [whitespace parser](../../crates/engine/src/css/space.rs) packs seven
modes, three independent trim flags and a [float side](../../crates/engine/src/css/float.rs)
in one byte after cascade. The [float formatter](../../crates/engine/src/styled/floats.rs)
keeps per-side boundaries in the current formatting context. The
[line fitter](../../crates/engine/src/styled/lines/fit.rs) checks each
group against the remaining width. See [ADR 183](../decisions/183-float-flow.md).
For documents with [trim rules](../decisions/156-space-trim.md), two
[tree walks](../../crates/engine/src/styled/trim.rs) find the surviving
text slices before line layout. The fixture pass recognizes underline or none and solid or absent
borders. It omits per-side colors.

The [font shorthand parser](../../crates/engine/src/css/typography/font_shorthand.rs)
uses the [typography cascade](../../crates/engine/src/css/typography.rs)
for all five fields. It reads the current element name on rollback to
recover UA choices. A line calculation requiring an unavailable width
leaves the entire prior font in place. See [ADR 198](../decisions/198-font-shorthand.md).

[Table spans](../../crates/engine/src/styled/table/span.rs) are placed
after box repair and before cell measurement. A grid with a row span
[settles](../../crates/engine/src/styled/table/settle.rs) row heights once
its last cell closes, moves each cell's scene ranges and paints its
[layers](../../crates/engine/src/styled/table/layers.rs) together. Spacing
and [shared borders](../../crates/engine/src/styled/table/collapse.rs)
use the same path. See
[ADR 233](../decisions/233-table-spans.md).

[HTML defaults](../../crates/engine/src/css/ua.rs) fill an element's cascade
slots before author rules run, and [legacy attributes](../../crates/engine/src/css/ua/hints.rs)
go on top of them. Display, edges and fonts stay name lookups beside the
older defaults, which rollback reads again. The slots keep the UA values of
alignment and sizing for the same purpose. See
[ADR 247](../decisions/247-html-defaults.md).

The [bundled face registry](../../crates/engine/src/css/typography/faces.rs)
collects author aliases before declaration parsing. Its [source parser](../../crates/engine/src/css/typography/faces/descriptors.rs)
maps only eight exact identifiers to existing face traits. The
[inheritance stack](../../crates/engine/src/css/resolve.rs) carries
requested traits independently of the actual file used by layout.
See [ADR 221](../decisions/221-bundled-faces.md).

The [display parser](../../crates/engine/src/css/display.rs)
maps [flow aliases](../decisions/118-display-flow.md) directly to
`Display::Block` or `Display::Inline`. The tokenizer retains escaped
names separately so decoding a display keyword cannot extend selector matching.
After inheritance, adjust [`Display::Contents`](../decisions/137-display-contents.md)
for the root and exceptional tags. The [styled traversal](../../crates/engine/src/styled.rs)
visits the other wrappers for style, wrapping and link context without
opening a block or inline fragment.

[`Display::ListItem`](../decisions/145-list-flow.md) shares block sizing
and query widths. The [marker code](../../crates/engine/src/styled/marker.rs)
tracks numbering in visit order and emits a separate measured text run.
Resolve inherited `list-style-type` even on non-items. The first line
aligns marker ink and hits before the block decoration takes its place.
[Link compaction](../../crates/engine/src/styled/links.rs) includes marker
regions in the same pass as other visible text.

One [preflight scan](../decisions/179-flow-cost.md) of the current
style map selects trimming, source binding, table preparation and atomic
sizing. Each decision expires with the layout. Only the subsequent DOM
walks assign owners and geometry.

The [layout entry points](../../crates/engine/src/styled/input.rs)
prepare [table grids](../../crates/engine/src/styled/table.rs) for
explicit CSS roles. [Repair](../../crates/engine/src/styled/table/repair.rs)
records missing structural boxes outside the DOM. Two [width probes](../../crates/engine/src/styled/table/size.rs)
reuse ordinary visits in temporary scenes for automatic layout.
[Fixed layout](../../crates/engine/src/styled/table/fixed.rs) sizes columns
from declarations and the first row, retaining measurements for captions
and atomic descendants. A [table cursor](../../crates/engine/src/styled/table/place.rs)
resumes after each cell to give siblings shared column widths and row
heights. [Column ranges](../../crates/engine/src/styled/table/columns.rs)
constrain shared tracks and place their backgrounds. They remap cell
and column boundaries together when [automatic spans](../decisions/261-automatic-spans.md)
leave empty columns. The
[caption cursor](../../crates/engine/src/styled/table/captions.rs)
suspends the grid while formatting top captions. Inline grids use
the atomic scene queue. See [ADR 172](../decisions/172-table-flow.md)
and [ADR 178](../decisions/178-table-roles.md) for limits.

For [positioned boxes](../decisions/182-position-flow.md), record
static points in the parent scene. [Independent placement](../../crates/engine/src/styled/position.rs)
consumes those points in stack level and source order after normal flow.
A [pending origin](../../crates/engine/src/layout/origin.rs) carries its
nearest relative padding box and applicable clip. The [inset calculation](../../crates/engine/src/styled/position/containing.rs)
uses that geometry or the enclosing independent job.
[Relative blocks](../../crates/engine/src/styled/relative.rs) translate
their finished items before an ancestor can clip them. Eligible layers
join the page sort with no viewport displacement.
[Sticky headers](../../crates/engine/src/styled/sticky.rs) join that
order after their containing block closes. Only ranges with remaining
travel need sticky metadata. See [ADR 214](../decisions/214-sticky-flow.md).
A fixed range
selects viewport coordinates for both paint and reverse hit testing.
[One slot](../decisions/185-scene-storage.md) holds pending origins
during layout or the retained ranges after the work list drains.
The scheme stays internal. Construct scratch scenes with `Scene::default()`.

For [implicit grids](../decisions/177-grid-flow.md) the cascade
blockifies direct items across contents wrappers. The shared intrinsic
pass measures the column. [Row placement](../../crates/engine/src/styled/grid.rs)
collects boxes and rendered text from the ordinary line builder, then
translates the row scenes and paints stretched item boxes behind them.

[Explicit grids](../decisions/243-grid-tracks.md) use a [second cursor](../../crates/engine/src/styled/tracks.rs).
[Areas](../../crates/engine/src/styled/tracks/areas.rs) assign cells,
[axis expansion](../../crates/engine/src/styled/tracks/axis.rs) repeats
the [compressed lists](../../crates/engine/src/css/grid/list.rs), and the
[sizer](../../crates/engine/src/styled/tracks/size.rs) with its
[contribution steps](../../crates/engine/src/styled/tracks/steps.rs) works
on plain numbers. [Items](../../crates/engine/src/styled/tracks/items.rs)
and [rows](../../crates/engine/src/styled/tracks/rows.rs) connect boxes to
it. [Descent](../../crates/engine/src/styled/traversal/descend.rs) picks
the formatter below each opened box.

The [flex cursor](../../crates/engine/src/styled/flex.rs) shares
[box child discovery](../../crates/engine/src/styled/visit.rs) with tables
and intrinsic widths with atomic boxes. It [groups text](../../crates/engine/src/styled/flex/items.rs),
[distributes negative space](../../crates/engine/src/styled/flex/size.rs)
and [paints stretched boxes](../../crates/engine/src/styled/flex/place.rs)
in visual order. The [item order pass](../../crates/engine/src/styled/flex/order.rs)
is shared by both cursors. It keeps text in document order while
retaining each paint item's reference to its own run. [Box decoration](../../crates/engine/src/styled/boxes/decoration.rs)
keeps transparent flex item hits over the whole border box while
ordinary inline links retain their fragment policy. See [ADR 176](../decisions/176-flex-flow.md).

For [run-in flow](../decisions/166-run-in.md), a
[source traversal](../../crates/engine/src/styled/run_in.rs) binds
anchor, link and counter ownership. Its [sequence](../../crates/engine/src/styled/run_in/sequence.rs)
records the deepest following ordinary block or the start of an anonymous
group. The existing layout stack consumes moved visits before the block's
children. Inline markers participate in line breaking.

[Atomic flow roots](../../crates/engine/src/styled/atomic.rs) suspend
the parent line and format children in content coordinates. The
[iterative traversal](../../crates/engine/src/styled/traversal.rs)
can measure all auto widths together before placement. The final
line baseline determines the [translation](../../crates/engine/src/styled/atomic/placement.rs)
of the entire local scene. See [ADR 171](../decisions/171-atomic-flow.md).
[Scene transfer](../decisions/181-nested-cost.md) retains child buffers
when possible, adjusts text indices and preserves final anchor positions.
A single flex item places its layer in the existing display list.

[Custom properties](../../crates/engine/src/css/variables.rs) use the
same ordered declarations. Compute dependencies only on the current element.
Pass inherited values down the traversal stack. [Substitution](../decisions/154-variable-color.md)
keeps nested component lists intact and reuses the ordinary property parser.
The [declaration parser](../../crates/engine/src/css/declaration/parse.rs)
checks the exact destination before deferring [box values](../decisions/207-variable-edges.md).
Expanded edge sums enter the same arithmetic parser as literal values.

The [transform parser](../../crates/engine/src/css/transform.rs) stores
the ordered scale and shifts in the same optional effects as gradients.
A [block scope](../../crates/engine/src/styled/transform.rs) projects
the finished display range, clips and anchor heights. The painter
[resamples glyph columns](../../crates/engine/src/paint/frame/stretch.rs)
only for unequal scales. See [ADR 213](../decisions/213-basic-transforms.md).

The [corner calculation](../../crates/engine/src/layout/curve.rs) returns
up to two spans per y coordinate. Reuse them for canvas pixels, pointer
hits and clipped frame regions. A [palette](../../crates/engine/src/css/border/colors.rs)
preserves four independent colors. See [ADR 215](../decisions/215-rounded-borders.md).

The [background parser](../../crates/engine/src/css/gradient.rs)
shares ordinary color handling. The [style pass](../../crates/engine/src/css/resolve.rs)
resolves the optional image into owned endpoints. Apply them after
the base color and before the border. See [ADR 211](../decisions/211-gradients.md).

The [color parser](../../crates/engine/src/css/color.rs) shares list separators
and alpha handling between [RGB](../decisions/125-modern-rgb.md)
and [HSL](../decisions/193-hsl.md). [HSL conversion](../../crates/engine/src/css/color/hsl.rs)
wraps angles and produces RGBA8 before inheritance.
The [channel evaluator](../../crates/engine/src/css/color/math.rs)
folds constant math during parsing. Resolve [font-dependent signs](../decisions/146-rgb-calc.md)
after typography, before inheritance by descendants. Resolve `currentcolor` on
`color` from the parent, then use the winning foreground for backgrounds
and [borders](../../crates/engine/src/css/border.rs).

The [edge parser](../../crates/engine/src/css/calc.rs) collects flat sums.
The [dimension parser](../../crates/engine/src/css/dimensions/axis.rs)
distinguishes sums with percentage terms before their coefficients can
cancel. [Axis tags](../../crates/engine/src/css/lengths/axes.rs) recover
the second coefficient from an optional pair after the cascade. See
[ADR 269](../decisions/269-calculated-dimensions.md).
For [comparisons](../../crates/engine/src/css/dimensions/compare.rs)
the cascade reduces fixed arguments first. The [owned length](../../crates/engine/src/css/length.rs)
then needs only the current containing size. See [ADR 270](../decisions/270-size-comparisons.md).
The [line parser](../../crates/engine/src/css/line_calc/parser.rs) checks
types and precedence with bounded nesting. [Container state](../../crates/engine/src/css/container.rs)
travels with the inheritance stack. [Typography](../../crates/engine/src/css/typography.rs)
resolves [line height](../decisions/115-line-sign.md) with the final font
size and the ancestor query width. Read the inherited keyword, factor
or pixel length from [computed_line_height()](../../crates/engine/src/css/computed.rs).
Layout still reads used pixels from `line_height`. The [line tag](../decisions/180-line-normal.md)
shares a byte with [text alignment](../decisions/189-text-align.md)
and [overflow-wrap](../decisions/194-overflow-wrap.md).
[Generated boxes](../../crates/engine/src/css/generated.rs) pass through
the same resolver after their owner. A [layout overlay](../../crates/engine/src/html/dom/overlay.rs)
places them among its children, and [rare box values](../../crates/engine/src/css/extra.rs)
share one optional pointer. [Opacity groups](../../crates/engine/src/paint/group.rs)
mix painted pixels with a copy of what lay beneath. [Shadows](../../crates/engine/src/paint/frame/shadow.rs) evaluate
each pixel in closed form. See [ADR 242](../decisions/242-generated-content.md).
[Text spacing and case](../decisions/231-text-spacing.md) share one
[optional value](../../crates/engine/src/css/text_spacing.rs) in the
style extension. [Inline spans](../../crates/engine/src/styled/spacing.rs)
borrow it and scene runs own a small [effect](../../crates/engine/src/layout/effect.rs)
that derives rendered text and advances from the source. The
[shaper](../../crates/engine/src/font/spacing.rs) moves glyph pens after
kerning. A [leading span](../../crates/engine/src/styled/lines/indent.rs)
holds the first-line indentation.
Expression trees expire with the cascade. The [line builder](../../crates/engine/src/styled/lines.rs)
tracks pending and committed pre-wrap suffix lengths. The
[fragment emitter](../../crates/engine/src/styled/fragments.rs) shifts
the common origin after intersecting the final float bands.

For edges, [dimensions](../../crates/engine/src/css/dimensions.rs)
resolve font units before inheritance. When a percentage contribution remains,
`Length::Calc` carries the pixel offset, percentage and padding restriction
to layout. The [computed box](../../crates/engine/src/css/lengths.rs)
groups unit tags and keeps both coefficients inline. Read the owned lengths
with `width()`, `height()`, `margin()` and `padding()` on `Computed`.
[ADR 091](../decisions/091-compact-edges.md) explains the storage cost.
The [shared length resolver](../../crates/engine/src/styled/boxes.rs)
serves blocks, inline fragments and images. See [ADR 085](../decisions/085-calculated-edges.md).

The [overflow choice](../../crates/engine/src/css/overflow.rs) shares the
optional visual storage with gradients. Read it with `Computed::overflow()`.
Use `styled::with_scroll_offsets` with the same five inputs as
`styled::with_images` and a borrowed `HashMap<NodeId, styled::ScrollOffset>`.
The [block close](../../crates/engine/src/styled/traversal/overflow.rs)
bounds each request, shifts descendants and intersects their clips
before adding the owner's stationary decoration. See the [scope and
limitations](../decisions/212-overflow.md#limits-and-rollback).

The [line breaker](../../crates/engine/src/styled/lines.rs) retains edge
markers until each unbreakable group fits. The [inline content pass](../../crates/engine/src/styled/lines/content.rs)
combines words and images across suppressed breaks before measurement.
The [preserved text pass](../../crates/engine/src/styled/lines/preserved.rs)
distinguishes a hanging pre-wrap sequence from [break-spaces](../decisions/163-space-finish.md),
which counts each separator against the available width.
The [emergency fitter](../../crates/engine/src/styled/lines/emergency.rs)
tries cluster boundaries only for valid overflowing groups on fresh lines.
It shares the same boundaries with the anywhere minimum-width probe.
On line completion the [fragment stack](../../crates/engine/src/styled/fragments.rs)
places each background and border ahead of its contents. Continuations
reuse the same computed style without duplicating horizontal edges.
Both reverse hits and fragment navigation use the resulting geometry.
At a [block boundary](../../crates/engine/src/styled/lines/blocks.rs)
the formatter finishes the line and swaps the pending and active edges.
The next context can reuse the two drained span buffers within the
[capacity bound](../decisions/120-layout-storage.md).

The [form formatter](../../crates/engine/src/styled/form.rs) shares
[HTML roles](../../crates/engine/src/html/control.rs) with CSS defaults.
It keeps password lengths separate from borrowed field strings. The
[inline replacement](../../crates/engine/src/styled/replacement.rs),
block entry and flex cursor supply final content rectangles. Existing
text clips and [mark fills](../../crates/engine/src/styled/form/marks.rs)
use the same link owner. [Choice layout](../../crates/engine/src/styled/form/choice.rs)
measures every option and [textareas](../../crates/engine/src/styled/form/area.rs)
clip a local scene. Their [text defaults](../../crates/engine/src/css/typography/defaults.rs)
apply before author styles. See [ADR 210](../decisions/210-form-paint.md)
and [ADR 259](../decisions/259-form-boxes.md).

The [image formatter](../../crates/engine/src/styled/picture.rs) resolves CSS
and HTML dimensions against the containing block before applying intrinsic
ratio. A block image uses the ordinary box formatter, with alt text laid
out inside its declared dimensions when decoding fails. A sized
[inline image](../../crates/engine/src/styled/replacement.rs) uses the same
outer fragment for pixels and fallback. When one axis is unknown, a local
pass measures the alternative text before placing the fragment.

The [ratio parser](../../crates/engine/src/css/aspect.rs) distinguishes
a forced ratio from a fallback. [Size transfer](../../crates/engine/src/styled/aspect.rs)
is shared by ordinary block placement and margin inspection, image
reservation and final graphic sizing.

The [position parser](../../crates/engine/src/css/object.rs) resolves font
units during style computation. [Image placement](../../crates/engine/src/styled/picture/fit.rs)
computes a local destination for inline, block, flex and grid content.
The [sampler](../../crates/engine/src/paint/frame/image.rs) sees that full
destination even when only a narrow band of it reaches the frame.

## Fixture image decoding

[Images](../../crates/engine/src/image.rs) owns each document's pixel budget and
stores complete frames. [PNG](../../crates/engine/src/image/png.rs) validates
the container and dimensions. [DEFLATE](../../crates/inflate/src/lib.rs)
streams into [row reconstruction](../../crates/engine/src/image/png/rows.rs).
[Packed PNG](../decisions/216-packed-png.md) uses the same filter and
checksum path. Only a complete row is unpacked into the RGBA output.
The [asset table](../../crates/browser/src/reader/resources.rs) retains images
across reflow and binds them to the owning document. It uses
`compute_for_width` with the default inline policy for the styled reader.
[Traversal](../../crates/browser/src/reader/resources/restore.rs)
rebinds the saved style and picture maps in child order after a fresh
parse of the same fixture. The store moves with the picture map.
Only a width-dependent result requires preparing hidden images and
repeating the cascade on a width change. See [ADR 202](../decisions/202-reader-width.md)
for reflow and focus, [ADR 010](../decisions/010-image-decoding.md) for ownership and
[ADR 065](../decisions/065-image-costs.md) for overlapping buffers and
the independent interpreter limits. The [wasm32 raster](../../crates/protocol/src/render/raster.rs)
uses `Images::decode_if` to apply [ADR 068](../decisions/068-image-admission.md)
to validated dimensions and expansion counts. The reader and native worker
continue to use `Images::decode`.

The M3 [GIF decoder](../../crates/engine/src/image/gif.rs) parses the screen,
extensions and first image. Its [LZW reader](../../crates/engine/src/image/gif/lzw.rs)
streams palette indices into frame order. [Calibration](../verification/rendering.md#gif-calibration)
covers decoding independently of placement. The native
[GIF selector](../../crates/engine/src/image/gif/sequence.rs) uses a
[bounded plan](../../crates/engine/src/image/gif/sequence/plan.rs)
to resolve delays and disposal before streaming into a single canvas.
It shares screen, descriptor and LZW validation with the first-frame
path. See [ADR 222](../decisions/222-gif-frames.md).

The [JPEG decoder](../../crates/engine/src/image/jpeg.rs) combines a
[marker and table parser](../../crates/engine/src/image/jpeg/header.rs),
[entropy reader](../../crates/engine/src/image/jpeg/entropy.rs) and
[integer pixel transform](../../crates/engine/src/image/jpeg/transform.rs).
[ADR 015](../decisions/015-baseline-jpeg.md) explains its memory bounds
and scan restrictions. For [SOF2](../decisions/220-progressive-jpeg.md),
the [scan parser](../../crates/engine/src/image/jpeg/progressive/plan.rs)
binds borrowed tables to each scan before admission. The
[progressive decoder](../../crates/engine/src/image/jpeg/progressive.rs)
accumulates DC and [AC bands](../../crates/engine/src/image/jpeg/progressive/ac.rs)
in padded unit order and feeds the same transform and pixel writer.

## TrueType fonts

[Font parsing and Latin positioning](../../crates/engine/src/font.rs) run independently
of the host. [ADR 014](../decisions/014-fonts.md) records the pinned face and license.
[Outline decoding](../../crates/engine/src/font/outline.rs) expands contours before
measuring control bounds. [Run rasterization](../../crates/engine/src/font/raster.rs)
uses [quadratic subdivision](../../crates/engine/src/font/curve.rs) and
[scan conversion](../../crates/engine/src/font/scan.rs).

For R07, reuse `engine::font::Font::bundled()?`. Use `measure(text, px)?` for
the advance and `shape(text, px)?` for glyph IDs, UTF-8 cluster starts and pen
positions. Obtain the ascent with `metrics(px)?.ascent`. At the target pixel
size, call `rasterize(text, px)?` and add `left` and `top` to the baseline
origin. Composite `alpha` as coverage with a stride of `width` bytes. A blank
mask still has an advance. Propagate errors without committing partial ink.

For the offline [RTL study](../decisions/227-positioned-glyphs.md), call
`font.rasterize_rtl(text, px, &glyphs, cancelled)?` with a slice of
[`engine::font::PositionedGlyph`](../../crates/engine/src/font/positioned.rs).
Keep the shaper's visual order and original cluster indices. The fields
are `id`, `cluster`, `x_offset`, `y_offset` and `x_advance`. Use the same
baseline and mask conventions as above. Keep this separate from layout
measurement and the painter cache. The [shaper comparison](../decisions/229-pinned-shaper.md)
is the only caller that uses an external library, and only in its own test.

For repeated measurements during one styled pass, supply
`&painter.line_measure()` to `styled::with_images`. The [callback](../../crates/engine/src/paint/measurement.rs)
borrows the faces and keeps [one exact prefix](../decisions/165-line-speed.md).
[Positioned extensions](../decisions/173-metrics-speed.md) use the same
glyph selection as full shaping. The prefix expires at the end of the
call. Continue using `measure` for independent widths.

## M3 CPU paint

[Painter](../../crates/engine/src/paint.rs) parses the eight pinned faces at
creation. Pass its `measure` callback to reader or styled layout. Supply
`render` with the resulting scene, matching image store and a `View` holding
physical width and height, zoom times backing scale, CSS scroll and optional
focused link index. The [frame](../../crates/engine/src/paint/frame.rs) returns
opaque top-down RGBA8, four bytes per pixel with no row padding.
Its [physical clip](../decisions/157-paint-index.md) belongs to one
render call, including when the caller requests a band.

[Text](../../crates/engine/src/paint/text.rs) selects the face for both paths.
The [cache](../../crates/engine/src/paint/masks.rs) retains uncolored coverage
and original text. Keep the painter document-local. See
[ADR 021](../decisions/021-cpu-paint.md) for cancellation, limits and licensing.

## Offline measurement

The opt-in [example](../../crates/engine/examples/offline/pipeline.rs) calls
the public engine APIs directly with compiled and generated inputs.
[Collection](../../benchmarks/README.md) runs separately from the browser,
so timing, memory reporting and correctness checks add no app code.
