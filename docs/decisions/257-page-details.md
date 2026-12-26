# 257 · Page details

**Offline fixtures · 2026-12-26 · M6 · R05–R06, R08–R09, X1, S03, V01–V04**

Extends [flex layout](232-flex-layout.md), [HTML defaults](247-html-defaults.md)
and [lists and inline text](252-list-inline.md). Replaces the fixed factor of 1.2 for
normal lines in [ADR 180](180-line-normal.md).

## Problem

Ten realistic pages, such as documentation, a forum, a shop table and a form, were
laid out beside Chrome. Seven had words elsewhere. Most causes were small rules
that nearly every site relies on.

## Rules

- **Lines.** `line-height: normal` comes from the font: ascent, descent and gap,
  each rounded. Text of another font or size shares the baseline. `monospace` alone
  starts from 13 px. Named sizes and print units work, and an unknown font list
  falls back to the default face.
- **Breaks inside words.** A line may break after a hyphen, a dash, `?` or `…`
  before a letter, at `<wbr>` and at a zero width space. A sign stays with its
  number. Soft hyphens leave the text without offering a break yet.
- **Pictures and controls** stand on the baseline and follow `vertical-align`.
  A picture that is missing keeps the shape of its size attributes.
- **Stretched boxes.** A row or grid measures its items first. An item with flexible
  or percentage contents is then formatted again at its final height, so buttons of
  equal cards line up and page shells fill the window. A flex column does the same.
- **Groups and sections.** A legend sits on the border of its group. `details` is a
  block with a triangle, and a closed `dialog` is absent.
- **Controls** start from the sizes, margins and small text of browsers. Radio
  buttons are real circles.
- **Character references.** All 2,125 names of the HTML Standard work, with the
  106 old ones that need no semicolon, and the numbers that old pages wrote for
  quotes. An old name before `=` or a letter stays as written in a link.
- **Attributes** of `font`, `body` and `img` from before CSS apply below author rules.

## Limits

A second pass can contain others and would double at each level. At most six nest,
and a page makes 256 inside others. Beyond that a box still stretches but its
contents stay at the top.

## Known differences

- Closed `details` show their contents. Nothing can open them yet, and hidden text
  would be out of reach.
- Control text uses the default serif face, since no other is on hand, so a field is
  one pixel taller than in Chrome and its width follows that face.
- `select` and `textarea` showed plain contents until [ADR 259](259-form-boxes.md).

## Alternatives

Moving finished items down would avoid the second pass, but a nested centered or
growing box needs its real height. Knowing only common character names would save
24 KB of the renderer, yet a page with any other would show its raw source.

## Cost in the sandbox

Text costs 5% more and plain boxes 4%, from fonts' own line heights, baselines and
the search for breaks. Other pages cost 1–4% more.

## Result

All ten pages match except where listed above. Of 27 smaller ones that isolate one
rule each, only a picture with nothing but an alternative text and a height differs.
[60 original cases](../../tests/compat/page_details.md) are pinned. No new
dependency or permission.
