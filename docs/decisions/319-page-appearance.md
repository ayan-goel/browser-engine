# 319 · Draw pages the way their authors style them

**2026-12-30 · M4, B06–B09, R02–R09, S03 · Revision 1.76**

[Ordinary sites](318-ordinary-sites.md) opened, but most lost their layout,
icons and pictures. Current sites depend on selectors, functions and layers
that this engine rejected as whole declarations. Compare against Chrome on
the same pages and support what they use, inside the existing sealed renderer.

## What changed

- **Cascade.** Add relational and logical selectors, nesting, cascade layers,
  `@supports` and full media queries. Read rule bodies on their first match.
  Substitute variables in every property, including text.
- **Values.** Reduce `calc()`, `min()`, `max()`, `clamp()` and window units
  before a property reads them. Accept them on margins and padding. A
  percentage that cancels out still depends on its container.
- **Backgrounds.** Paint layers of pictures and gradients with position, size
  and repetition. Paint a mask as its color through the picture's ink. Hide a
  masked box until its picture arrives.
- **Drawings.** Read SVG shapes, strokes, gradients, clips and reuse. Paint
  from outlines at the final size. Text, filters and patterns inside a drawing
  stay blank.
- **Layout.** Add named grid lines and areas, content widths, ellipses, line
  limits, positioned transforms and layers beneath their surroundings.
- **Pictures.** Decode only those in the current band. Average when shrinking
  and mix neighbors when growing.

## New dependency

Add `image-webp` 0.2.5 with `byteorder-lite` and `quick-error`, inside the
approved category for WebP. It is Rust without unsafe code and performs no
I/O. Bound the frame before it allocates, and run it only in the renderer. An
own decoder would cost weeks without improving the boundary.

## Limits

A document may style 20,000 parts of drawings. A drawing holds 400,000 points
and 40,000 elements. Backgrounds hold 32 layers. One pass may spend 96 MiB of
decoder work, counted as one filtered PNG byte. Fuel still bounds all of it.

## Alternatives and costs

Rasterizing drawings once at their natural size was smaller but blurred every
icon. Rejecting unknown parts of a declaration remains correct for CSS, so
approximations are explicit: a turn is dropped from a transform, one curve
serves all corners, and text through its background takes one color.

Web fonts, scripts, animation, filters and AVIF stay unsupported. The page
still cannot name a host operation. Network, broker and sandbox rules do not
change. The signed Mac build has not run with this revision.
