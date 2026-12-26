# 252 · Lists and inline text

**Offline fixtures · 2026-12-25 · M6 · R05–R09, X1, S03, V01–V04**

Extends [HTML defaults](247-html-defaults.md), [block list items](145-list-flow.md),
[inline list items](164-inline-list.md) and [quirks](250-foreign-content.md).

## Problem

A plain `<ul>` showed no bullets, because `li` stayed an ordinary block unless
a rule changed it. Struck text, superscripts and subscripts looked like the
text around them. `<center>` centered words but left tables at the side.

## Lists

Make `li` a list item by default. Accept the types disc, circle, square,
decimal, lower and upper alpha or latin, lower and upper roman, and none, with
`list-style-position` and the `list-style` shorthand. Nested bullets go from
disc to circle to square. Honor `type`, `start`, `value` and `reversed`. A
number outside a style's range uses decimal. Refuse marker images, since
styles have no loader.

A marker is painted text that the document does not contain. Search, copying
and link names skip it, like [generated content](242-generated-content.md).
An outside marker waits for the first line of its item, also when that line is
inside a paragraph or a nested list. Hanging it at the content top put it
beside the paragraph's margin.

Counting a reversed list visits each node for one list only, so nested
reversed lists cannot multiply the work.

## Lines along text

Support underline, overline and line-through with a color and a thickness.
Each line keeps the color of the box that drew it, so a red word does not break
a blue line. Lines do not enter controls, atomic boxes, floats or positioned
boxes. Only `solid` is accepted. Double, dotted, dashed and wavy need another
painter, and refusing them keeps an earlier declaration. A stroke is at least
one device pixel and at most one em, which stays inside the ink reach that
clipping already assumes.

## Moved inline boxes

Accept sub, super, text-top, text-bottom, middle, lengths and percentages.
This engine centers every inline box on its line. Store one inherited distance
from that center instead of building a baseline tree. Lines grow only by the
room that moved boxes need. The cost is that `top` and `bottom` on inline
boxes, which depend on the finished line, still act as centered.

## Alignment of boxes

`<center>`, `<div align>` and cell `align` also move child boxes, which CSS
`text-align` never does. Two extra values of the inherited alignment carry
this, so an author's `text-align` replaces it. Automatic margins win.

## Quirks

Without a document type, class and ID selectors ignore ASCII case. Rules are
filed under lowercase names there, so the index stays complete. An item
outside every list keeps its marker inside its text.

## Pinned benchmark counts

The Linux suite at `9411f5d` failed one benchmark that pins display items.
Index and guide each hold three list items, so each page gains three markers
at both widths. Nodes, resize visits and the color page are unchanged. Older
reports keep [their own baselines](../../benchmarks/native.py).

One script test failed too. Its page has no document type, where `.Row` now
finds `row`, as the [DOM Standard](https://dom.spec.whatwg.org/#scope-match-a-selectors-string)
and CSS ask. The page now declares one, and a separate check covers both modes.

## Limits

Compared by eye with Chrome on one page with all of these features. Marker
shapes come from the page font and are slightly smaller. An inside bullet has a
narrower gap. Margins of a first or last child still do not join those of its
parent, [as before](155-flow-root.md), so items that hold paragraphs or
headings stand further apart than in Chrome. [ADR 254](254-joined-margins.md)
closes that gap. No new dependency, permission, resource or limit.
