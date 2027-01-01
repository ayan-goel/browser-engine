# 325 · Keep every sheet and size boxes by all their floats

**2026-12-31 · M4, R02, R05–R06, S03 · Revision 1.88**

Front pages of GitHub, ESPN and Amazon were compared with another browser that
ran no scripts either. Four differences explained most of what was missing.

- **Sheets.** All sheets of a page shared 2 MiB, so a large last one vanished.
  The packet already bounds them together. Charge only repeated uses, which
  are what can multiply a small packet. Each sheet keeps its own limit.
- **Floats.** A box sized by its content measured its widest float. Count all
  that can stand on one line, with the text beside them, until one clears.
  Menus, galleries and carousels are made this way.
- **Layers below zero.** A bar across the top of a page counted as the
  background of the page, and fixed boxes ignored negative levels. Only
  something as tall as the page is its background now.
- **`clip-path: inset()`.** It cuts a box together with its shadow. Rounded
  corners stay square. A box that would vanish stays whole, since pages open
  such boxes by script.

A reply that breaks the renderer's contract now ends the page at once. Before,
it would have been drawn again without pictures like a page that ran out of
fuel ([ADR 324](324-renderer-cost.md)).

Other shapes, and absolute boxes inside a cut one, still show whole.
