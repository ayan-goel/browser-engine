# Local CSS and layout corpus

These are original, offline examples of patterns used in navigation,
forms, reading views and action bars. Expected values are calculated
from the markup, CSS and specified viewport geometry. Keep them separate
from the [592 pinned WPT observations](../wpt/README.md#combined-observations).
Nothing here represents measurements of a live site.

| Group | Count | What one observation requires |
| --- | ---: | --- |
| [Attributes](attributes.md) | 48 | Resolve a match, miss or rejected list with an independent subject and a trailing declaration. |
| [Box sizing](box_sizing.md) | 24 | Match all four components of a hand-computed border rectangle. |
| [Text alignment](text_align.md) | 24 | Match every text run's position and advance in order. |
| [Page patterns](#page-patterns) | 12 | Match each styled box, linked text and hit boundaries after resize. |
| [Structural selectors](structural.md) | 48 | Check the exact set of affected siblings or reject the entire invalid list. |
| [Theme colors](hsl.md) | 48 | Check foreground, currentcolor background and recovery width together. |
| [Emergency breaks](overflow_wrap.md) | 24 | Match the ordered lines and total height in a narrow column. |
| [Directory rows](directory.md) | 12 | Match the selected sibling, color, wrapping and link geometry at two widths. |
| [Selector lists](selector_lists.md) | 48 | Match the exact subjects, including invalid and excluded arms. |
| [Font shorthand](font_shorthand.md) | 48 | Match the resolved face, metrics and inheritance as a unit. |
| [Logical edges](logical_edges.md) | 48 | Check both sets of physical edges after the horizontal LTR cascade. |
| [Media widths](media_width.md) | 48 | Match the exact active widths, including invalid and bounded rules. |
| [Variable box values](variable_edges.md) | 48 | Match computed style and the entire scene against an independently specified literal. |
| [Form controls](form_paint.md) | 24 | Check intrinsic size, masked text, hit edges and ownership. |
| [Gradients](gradients.md) | 32 | Match both RGBA samples for the declared layer, axis and cascade. |
| [Rounded corners](rounded_borders.md) | 24 | Match the colored top row and every link hit. |
| [Block overflow](overflow_scroll.md) | 24 | Match mode, geometry and destination after a requested scroll. |
| [Block transforms](basic_transforms.md) | 36 | Check the transformed rectangle or unchanged fallback. |
| [Sticky headers](sticky_flow.md) | 32 | Match the header and underlying content across document scroll. |
| [Bundled font faces](bundled_faces.md) | 48 | Resolve physical font, inheritance, recovery width and fallback. |
| [Box limits](box_limits.md) | 72 | Match an unlimited twin with the hand-computed size written out. |
| [Text spacing](text_spacing.md) | 48 | Match placed runs, breaks and source text at one width. |
| [Table spans, alignment and borders](table_spans.md) | 78 | Match cell, line and border geometry in one table. |
| [Flexible boxes](flex_layout.md) | 99 | Match explicit block geometry, links and order. |
| [Grid tracks](grid_tracks.md) | 107 | Match explicit block geometry, placement and alignment. |
| [Generated content](generated_content.md) | 35 | Match literal markup without exposing generated text to find or copy. |
| [Opacity, shadows and visibility](box_effects.md) | 55 | Match authored pixels, hits and preserved space. |
| [HTML defaults](html_defaults.md) | 60 | Match plain markup with the same page written in explicit CSS. |
| [HTML tree](html_tree.md) | 36 | Match misnested or unclosed markup with its well-formed twin. |
| [Foreign content](foreign_content.md) | 32 | Match SVG, raw text and quirks pages with explicit markup. |
| [Lists and inline text](list_inline.md) | 90 | Match markers, text lines and alignment with explicit boxes or worked positions. |
| [Joined margins](margin_joining.md) | 39 | Place lines and height where margins meet through parents, children and siblings. |
| [Boxes beside floats](beside_floats.md) | 39 | Place words in boxes that must not overlap floats, and after clearing one side. |
| [Table widths](table_widths.md) | 35 | Start each cell where declared, percentage and content widths put it. |
| [Page details](page_details.md) | 60 | Start words where stretched boxes, breaks, baselines, text sizes and form groups put them. |
| Total | 1,585 | Count each input once. |

Use [the verification procedure](../../docs/verification/rendering.md#local-page-patterns).
Run every test in each group. A crash, timeout, missing row, changed
count or mismatch fails the run. Neither host, build profile, additional
width, edit replay nor style mask contributes another observation.

## Page patterns

The [native matrix](../../crates/engine/tests/page_patterns.rs) applies
12 distinct attribute selectors to link containers. Reuse the same
computed map at 320 and 160 CSS px. Text advances eight pixels per
ASCII character. Every box has two-pixel borders and two pixels of
vertical padding. In the default horizontal geometry, the available
interval begins 12 px inside the left border and ends eight pixels
inside the right border. A percentage padding uses the viewport width.
For example, the half-width active tab at 320 px has a 160 px border
box starting at 80 px, 140 px of content and a 32 px link. Its first
linked pixel is at 80 + 12 + (140 − 32) / 2 = 146 px.

| Subject | 320 px box x, width, link x | 160 px box x, width, link x |
| --- | --- | --- |
| Navigation | 0, 320, 138 | 0, 160, 58 |
| Amount | 160, 160, 264 | 80, 80, 104 |
| Active tab | 80, 160, 146 | 40, 80, 66 |
| Floating tag | 240, 80, 280 | 80, 80, 120 |
| Positioned action | 0, 320, 280 | 0, 160, 120 |
| Inline document | 0, 96, 34 | 0, 96, 34 |
| Form action | 32, 240, 232 | 16, 120, 96 |
| Report | 110, 100, 154 | 30, 100, 74 |
| Validation help | 0, 320, 34 | 0, 160, 18 |
| Theme | 0, 320, 140 | 0, 160, 60 |
| Reading status | 0, 160, 110 | 0, 80, 38 |
| Source note | 80, 240, 178 | 40, 120, 78 |

A [separate toolbar check](../../crates/isolator/tests/page_patterns.rs)
uses a 12 px square link and checks every painted pixel against the
destination returned by hit testing. A linked fixture sheet always
sets the base geometry. The style element enables border-box and center
alignment and the attribute requests end alignment. The expected left
edges under the four masks are 58, 74, 32 and 6 px respectively. The
right border ends at 80 or 96 px. Compare complete guest and native
replies first. A shared rendering mistake can pass byte equality alone.
