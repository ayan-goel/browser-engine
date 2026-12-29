# 316 · Public page typography

**2026-12-29 · R05, R07–R09, P03**

Chrome and the reader were compared at an 880 CSS pixel viewport on
Hacker News. The stylesheet requests a sans-serif fallback and styles
links separately from visited links. Dropping these rules leaves default
blue underlined titles, even after the stylesheet is loaded.

Use [link pseudo-classes](https://www.w3.org/TR/selectors-4/#link) with
class specificity. Treat every HTML anchor or area with href as unvisited.
Keep visited selectors valid so a selector list survives, without any
access to browsing history. Matching cannot authorize a click.

Use four unmodified Liberation Sans faces from the same distribution as
the [original fonts](014-fonts.md). Pin all four in a [separate manifest](../../tests/fixtures/SANS-SHA256SUMS).
The benchmark reports authenticate the original manifest as a whole.
Extending that file would invalidate comparisons with the older reports.
Keep the SIL Open Font License with the browser. Declare the physical face
once on each run and use it for measurement, ink and fallback. This adds
about 1.6 MiB of font data to the isolated renderer and avoids host font
queries. Liberation Sans approximates common sans-serif families. The
[offline alias rules](221-bundled-faces.md) still name only the eight
previously supported files. No font URL acquires a fetch path.

## First use

Parse the same font directories, mapping tables, outlines and metrics
at setup. Initialize each printable advance and kerning cache once on
first measurement of that face. The first line pays for the faces it
uses, and every lookup now checks an initialization flag. Eager setup
also charged a page for every unused style, enough to matter near the
interpreter's fixed limit. No input bytes or glyph positions are cached
in the face. The [prefix](165-line-speed.md) remains local to a layout.
