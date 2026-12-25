# 242 · Generated content and box effects

**Offline fixtures · 2026-12-24 · M6 · X1, R05–R09, B04–B05, B10, S03, V01–V04**

## Generated boxes

Real pages draw quotes, icons and separators with `::before` and
`::after`, and close floated rows with an empty one. Accept both, in
one or two colons, only after the subject of a selector. Any other
pseudo-element still rejects its whole list.

Compute a generated box [right after its owner](../../crates/engine/src/css/generated.rs)
through the same cascade steps as an element, with no name, attributes
or inline style. Every display role, custom property and inherited value
therefore behaves as it does elsewhere. The alternative of a reduced
second resolver would have drifted from the first.

[Layout](../../crates/engine/src/html/dom/overlay.rs) reads the document
through an overlay that lists each generated box among its owner's
children. Flex, grid, tables, floats and positioned boxes need no new
branch. The document itself never changes. Scripts, structural selectors,
titles and image discovery cannot observe a generated node. A page
without generated content copies nothing and pays one length check per
node lookup. Otherwise the owners' names and attributes are copied for
the duration of a layout.

Handles follow the end of the document's arena. An edit moves that end,
so boxes computed for an earlier tree are dropped together.

## Content

Accept `none`, `normal`, or up to 16 strings and `attr(name)` pieces
with at most 4,096 bytes of literal text. A missing attribute is an
empty string. Reject images, quote keywords, alternative text after a
slash, typed or fallback `attr()` and anything else as a whole
declaration. An empty string still makes a box.

One document holds at most 8,192 generated boxes and 256 KiB of
generated text. Omit later boxes in document order. Charge the source
lengths before copying. Refusing the page would let one decorative rule
hide its content.

Replaced elements and controls without child boxes generate nothing.
`content` has no effect on an element itself.

## Counters

Accept `counter-reset` and `counter-increment` with up to eight names,
each with an optional 32-bit integer, and `counter(name)` as a content
piece in decimal. A counter belongs to the element that resets it, its
descendants and its later siblings. An increment without a counter in
scope opens one there. Boxes with `display: none` neither count nor open
a scope. Values saturate.

[One walk](../../crates/engine/src/css/generated/counters.rs) in document
order assigns every value after the cascade, since a trailing box counts
after its owner's descendants. It runs only if a generated box reads a
counter. Keep at most 64 counters active and ignore further ones, so one
lookup scans a fixed number of names.

Reject `counters()`, other counter styles, `counter-set`, `reversed()`
and `inherit` on both properties. Reject the implicit `list-item`
counter. List markers keep their own numbering, and accepting the name
would write a different number beside them.

## Who may read generated text

Each generated run carries a [mark](../../crates/engine/src/layout/effect.rs)
beside its spacing and case. The mark costs nothing on other runs and
also keeps generated characters from joining an authored run.

| Consumer | Generated text |
| --- | --- |
| Paint, wrapping, hit areas | Included. It takes a click for the link around it. |
| Find, selection, copying | Excluded. A gap is measured against it, so an ornament inside a word does not split the word. |
| Link names | Excluded. A link with nothing else uses its destination. |
| Accessibility | Exposed in reading order as separate static text, following CSS. |

The frame ABI moves to version 5 with one flag per row. List markers
keep their earlier treatment as ordinary text.

## Clearing floats

`display: table` and other independent boxes already contain the floats
before them. Add `clear: both` for ordinary blocks, since an empty block
with it is the other common form. Reject `left`, `right` and the logical
sides. The float edges do not record which side is still open. `clear`
has no effect on floats, tables or inline boxes here.

## Hidden boxes

Inherit `visibility` as visible or hidden. A hidden box keeps its layout
and emits no paint, hit area or text run, so find, copying, links and
accessibility skip it with no rule of their own. A visible descendant
paints as usual. The value takes the free bit of the packed
[line tags](../../crates/engine/src/css/computed.rs), so no element grows.
A hidden cell keeps the width of a collapsed border it won, without its
color. Reject `collapse`, which removes table tracks and flex items.

## Opacity groups

Accept `opacity` as a number or percentage and clamp it to 0–1. Fade an
element with everything it paints as one group. Two inert items
[bracket the group](../../crates/engine/src/styled/group.rs) in the
display list, so decoration, transforms and later stacking move it whole.

The frame is always opaque. [Playback](../../crates/engine/src/paint/group.rs)
copies the area beneath a group, paints the group straight onto the frame
and mixes each pixel with its copy. That gives the same color as an
isolated transparent layer without a second blending mode. The
alternative of multiplying each item's alpha shows a card's background
through its own text and borders.

Bound the area by the visible ink of the items. Check three limits before
copying: 16 open groups, 128 MiB of live copies and 16 frames of mixed
pixels. Past any of them refuse the frame. A group outside the window or
at zero opacity skips its items. Faded links still take hits, and their
text stays readable to find and accessibility, as CSS requires.

Positioned and sticky descendants paint in later layers here. Each fades
as its own group with the combined opacity of its ancestors, so one that
overlaps its faded ancestor shows that ancestor through itself. A faded
element without positioning keeps its place in flow order. Opacity on
rows, cells and other parts of a table has no effect. The table itself
fades.

## Outer shadows

Accept `box-shadow` as none or up to eight layers. Each takes two offsets,
an optional nonnegative blur, an optional signed spread and one color
before or after them. Reject `inset`, percentages and calculations as a
whole declaration. Use the element's color when none is given and drop
transparent layers after the cascade, since utility sheets emit several.
Custom properties work here and in the other three rare properties.

The first layer paints on top, all of them beneath the box. Paint only
outside the border box, so a translucent box does not show its own shadow.
Grow a rounded corner by the spread as CSS Backgrounds defines. A shadow
takes no hit, adds no height and moves with its box. Store offsets, spread
and blur in sixteenths of a pixel, which keeps a display item at its
earlier size. Clamp blur to 128 px.

CSS asks for a Gaussian with half the blur as its deviation. Use
[three box filters](../../crates/engine/src/paint/frame/shadow.rs), each as
wide as the blur, whose combined variance is the same. Their running sum
is a cubic, so a pixel is a short sum over horizontal strips of the
shape. This stores no mask, uses no platform math function and gives the
same pixel in every window. Drawing a mask and filtering it three times
was the alternative. It allocates the whole shape for one visible corner.

Count the visible pixels and strips of a layer before its first pixel and
charge them to one frame budget of 2,621,440 units. Scale the budget with
the square of the paint scale, up to 16 times. A layer past the budget
refuses the frame. A first ceiling of 4,194,304 let the guest exhaust its
fuel before the refusal, at about 140 units of fuel for each unit here. Off-window shadows cost nothing.

A collapsed empty block has no box to decorate, so its shadow does not
paint either. Rows, columns and collapsed table frames have none. Each
line of a wrapped inline box casts its own shadow. Under an uneven scale,
blur and spread follow the vertical factor.

## Limits of this record

`::marker`, `::first-line`, `::first-letter`, `::selection` and nested
pseudo-elements stay unsupported. No reader page uses generated content.
To roll back, remove the overlay, the selector side, the content and
other added properties, the new paint items and the run mark together, return the frame ABI to
version 4 and rebuild the guest. No stored state changes. Repeat the
[checks](../verification/rendering.md#generated-content-and-box-effects).
