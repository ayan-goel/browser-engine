# 250 · Foreign content and quirks

**Offline fixtures · 2026-12-25 · M6 · R01–R05, R07–R09, X1, S01, S03, V01–V04**

Extends [ADR 248](248-html-tree.md), which left SVG, MathML, text-only
elements and quirks out.

## Problem

Self-closing SVG shapes nested in one another, so a drawing with about 250 of
them refused the whole page. Text inside a drawing appeared as page text. Its
`style`, `script`, `title` and `a` acted as the HTML elements of those names.
Content of an `iframe` appeared as if it were part of the page. Pages without a
document type, which browsers lay out by older rules, got the current ones.

## Foreign content

Read SVG and MathML by the HTML Standard's
[rules for foreign content](https://html.spec.whatwg.org/multipage/parsing.html#parsing-main-inforeign),
as published on 2026-12-25. Honor `/>`, CDATA, the integration points, the
start tags that close a drawing and the lists of mixed-case names.

Store an element inside `svg` as [its own node kind](../../crates/engine/src/html/dom.rs),
`Foreign`. Every reader that matches HTML elements then skips it without a
check of its own. A drawing's script never runs, its links and titles are not
the page's and nothing inside it loads. A namespace field on each node would
be closer to the DOM but would widen every node, and each existing match on a
name would have to remember to test it.

The outer `svg` stays an ordinary element. So does MathML that a reader should
see, whose text still runs in a line. Inside `math`, `annotation`, nested roots
and any name that HTML also uses are `Foreign`.

## One box for a drawing

Lay out `svg` as one replaced box and paint nothing in it. Drawing shapes
needs its own decision. Its size follows CSS 2.2 §10.3.2:

| Known | Box |
| --- | --- |
| `width` and `height`, as attributes or in a rule | That size |
| One side and `viewBox` | The other side from the ratio |
| Only `viewBox` | The available width, 300 px while sizing a container |
| Nothing | 300×150 |

Style, layout and paint see one element and one item for any number of shapes.
Nodes still count toward 100,000. Nesting inside `svg` stops at the depth limit
and continues side by side, since none of it has a box. MathML and HTML keep
the hard limit.

`Paint::Blank` names the element, and `Document::label` returns the text of its
first `title`, up to 64 words of 64 characters. The Mac app does not read it yet.

## Text-only elements

`iframe`, `noembed`, `noframes`, `xmp` and `plaintext` hold text and no markup.
`noembed` and `noframes` are never displayed. `xmp` and `plaintext` look like
`pre`. An `iframe` is an empty box of its `width` and `height`, 300×150 by
default, with a 2 px border unless `frameborder` is 0. **Nothing in it loads**:
no code reads its `src` or `srcdoc`.

## Quirks

Choose a mode from the document type with the Standard's
[lists of identifiers](../../crates/engine/src/html/quirks.rs). A page without
one is in quirks mode. Follow only quirks that change what the engine already
lays out:

| Quirk | Effect |
| --- | --- |
| Table in a paragraph | A `table` does not end an open `p` |
| Table text | Font size, weight and style, line height, alignment, white space and underline start afresh in a table |
| Table color | A table takes the color of `body` |
| Hashless color | `color`, `background-color` and border colors accept 3 or 6 hexadecimal digits without `#` |
| Unitless length | Sizes, margins, padding, border widths, `top`, `font-size`, `text-indent` and spacing accept a number as px |
| Margins at the edge | The first block in `body` or a cell has no default top margin, and the last `p` in a cell none below. Blank ones drop both |
| Form space | `form` has 1em below |
| Line height around images | A line that holds only images or drawings is as tall as they are. Also in limited-quirks mode |

Left out, with the reason:

- Class and ID names ignoring case. It needs a second rule index.
- Percentage heights through automatic parents, and `html` and `body` filling
  the window. They change definite heights throughout layout.
- Cell heights including padding. One sizing mode serves both axes.
- `nowrap` minimum width and unbreakable images in cells. `nowrap` is not read.
- Empty tables collapsing to nothing, and inline boxes around small text.
- List marker position and `:hover`. Neither exists here.

Quirk values are tried only after ordinary parsing fails, so a standards page
never reaches them. A margin check looks past at most 16 neighbors.

## Rollback of list margins

`margin:revert` on a list inside a list now returns to zero, and the same
record holds margins that a quirk drops.

## Updated fixtures

No assertion was removed or loosened. Fixtures that relied on the absence of
quirks now state `<!doctype html>`.

| Fixture | Change | Reason |
| --- | --- | --- |
| [table_spans](../../crates/engine/tests/table_spans.rs), [table_borders](../../crates/engine/tests/table_borders.rs), [table_align](../../crates/engine/tests/table_align.rs), [html_defaults](../../crates/engine/tests/html_defaults.rs), [html_tree](../../crates/engine/tests/html_tree.rs) | Document type in the shared sheet and three single pages | A table would drop the 20 px line height |
| [text_spacing](../../crates/engine/tests/text_spacing.rs), [sticky_flow](../../crates/engine/tests/sticky_flow.rs), [limits](../../crates/engine/src/css/limits_tests.rs), [boxes](../../crates/engine/src/css/box_tests.rs), [typography](../../crates/engine/src/css/typography_tests.rs) | Document type | They expect a length without a unit to be invalid |
| [nowrap](../../crates/engine/src/styled/tests/nowrap.rs), [pre-wrap](../../crates/engine/src/styled/tests/pre_wrap.rs) | Document type | A line of one image would shrink to it |
| [Hand-written trees](../../crates/engine/src/html/tree/tests.rs) | Document type | A table would stay in a paragraph |
| [Frame fallback](../../crates/engine/src/html/tree/tests/document.rs) | `noframes` stays in the head as text | It is text-only now |
| [Guest markers](../../crates/isolator/tests/page_style.rs), [guest tables](../../crates/isolator/tests/table_spans.rs), [session pixels](../../crates/session/tests/broker_freshness/pipeline.rs) | Document type | A first list, a table and a line of images would move |
| [Script frames](../../crates/script/tests/supervisor/session.rs) | Document type in the reference | The scripted page already has one |

## Limits

- `[viewBox]` in a selector does not match, since selector names are lowercase.
- Sheets inside a drawing no longer apply to the page. A browser applies them.
- Attribute names such as `xlink:href` stay one string.
- Integration points past the depth limit inside a drawing lose their role.
- `width` in `rem` uses 16 px once a rule sets the other size to `auto`.

No UI, dependency, permission, network or persistence change. Scripts inside
drawings stop running in the script fixtures, which narrows what may run.

## Verification and rollback

Run the [pairs, trees and guest checks](../verification/rendering.md#foreign-content).
To roll back, restore the parser and the listed fixtures and rebuild the guest.
No stored state changes.
