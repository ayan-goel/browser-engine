# 327 · Front pages with their photos and headlines

**2026-12-31 · M4, R02–R09, F03, S03 · Revision 1.90**

The Guardian did not open, TechCrunch had photos without headlines and Wired
had headlines without photos. The ceilings stay where they are.

- **Order of layers.** A box goes beneath a higher one that it overlaps. Where
  that one came earlier in the document, as a closed menu in a page header
  does, this also put a caption beneath its own photo. A box now never goes
  below what it must cover. In such a conflict it stays on top.
- **Cost of that order.** Every pair of layers walked up the whole document.
  Each layer now walks once, and a layer that moves no longer makes the whole
  page be read again. The Guardian's layout fits its fuel.
- **Cost of a page.** The [picture budget](324-renderer-cost.md) charged
  scripts like markup. It now weighs scripts, markup, rules and elements
  apart, fitted to the measured scans of thirty pages. Heavy rules on many
  elements cost the most. Pages with more than half their fuel spoken for ask
  for plain pictures.
- **`picture`.** The first `source` whose type and media query fit replaces
  the set of its image. After a resize, whichever was fetched is shown.
- **Variables in drawings.** `fill`, `stroke` and `stop-color` attributes may
  name a custom property. They rank as inline styles, above author rules,
  where the standard puts them below.
