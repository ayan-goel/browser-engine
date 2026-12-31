# 324 · Spend a page's fuel on what it shows

**2026-12-31 · M4, R02–R09, F03, S03 · Revision 1.87**

Large news pages ran out of the sealed renderer's fuel and showed nothing.
A profile of the guest found work that did not depend on the page's size.
The ceilings stay where they are.

- **Inflate.** Codes came one bit at a time and every byte went through a
  call. Read them through a table, copy matches in spans and hand out spans.
  An 800 × 800 photo as PNG costs 1.6 instead of more than 6 billion units.
  The limits, checksums and refusals are the same, and 96 generated files
  decode as in another decoder.
- **Custom properties.** Each element substituted every property that its
  rules declare. Substitute one when something first reads it. A news page
  that sets a theme on every element computes its styles in a fifth of the
  time. Cycles and fallbacks keep their meaning.
- **Tables by hash.** Use one multiplicative hash for the engine's maps.
  Fuel already bounds what a hostile page can spend on collisions.
- **Scaling.** Work out the weights of a row and a column once.
- **Choice of pictures.** Take the candidate of a `srcset` that is just dense
  enough for its stated place. A page asked for photos four times too large.
  Pages with over a megabyte of markup get plain pictures, not dense ones.
  After a resize, any candidate that was fetched will do.
- **Picture budget.** Charge what decoding costs in the guest, by format,
  pixels and bytes. Heavy markup leaves less for pictures. One that does not
  fit keeps its place empty.

**Fallback:** A page that still fails is drawn once more without pictures.
Its text is worth more than an error. This costs one more raster at most and
applies until the page is loaded again.

The longest articles come within a tenth of the ceiling. Every band repeats
the whole style and layout pass, since a renderer keeps nothing.

[ADR 318](318-ordinary-sites.md) sets the ceilings.
