# Style, layout and paint · 2026-12-21

## Rust frame presentation

**2026-12-21 · Revision 0.7a · A02, R05–R09, N1 · Native integration**

The three bundled pages now use the Rust font and CPU paint pipeline.
The linked color study exercises cascading styles, images and alternative
text. The original pages keep their built-in typography. The bridge replaced
JSON and the platform font callback with versioned C metadata and separately
borrowed RGBA pixels. This removes serialization dependencies and duplicate
text layout. It requires matching C layouts and a copy of each new bitmap
before returning control to AppKit. Mask caches retire with a document.
Generation checks reject stale measurement and paint requests.

The first native color check reported the wrong RGB despite a visually
correct frame. The bitmap was Display P3 while `colorAt` returned generic
calibrated components. Cropping the tagged bitmap and converting through
Core Graphics verified the CSS header within two levels per sRGB channel.
The independent Rust check requires exact bytes. Reviewed both the original
reader and color captures at 2× scale. The signed bundle contained the exact
OFL notice and only App Sandbox.

Linux `make check` and arm64 macOS 27.2.1 `make verify` passed with Rust 1.88,
Swift 6.4.2, all 175 Rust tests, debug and optimized shell and reader tests,
plist lint, signature validation and direct framework checks. Checks include
pixel replay at 1× after 2×, viewport ownership after reader destruction,
zoom and selected-tab state. Physical display switching, broader font scripts,
interactive VoiceOver, public pages and distribution remain unverified.

## Styled fixture

**2026-12-21 · Revision 0.7 · R05–R09, N1 · Portable integration**

The previous main checkpoint `5bf6bcf` passed all 131 Rust tests and the
full Mac suite on arm64 macOS 27.2.1 after the Mac reconnected. The next
fixture initially stayed on the home page. The reader now prepares linked,
embedded and inline styles and typed in-memory assets for The color of a pixel.
Each document retains its decoded images and computed values. This costs
memory but avoids redecoding on resize. Unsupported resources stay local.

Linux Rust 1.88 `make check` passed 132 tests. The styled scene at 320, 1024
and 320 CSS px matched fresh renders. Three image dimensions, a missing
image, suppressed text, CSS colors, address rejection and history passed.
The native host does not yet understand image commands. Keep this fixture
off the home page until the Rust painter and native bridge are connected.

## Image placement

**2026-12-21 · Revision 0.6d · R07–R08 · Partial R4**

Resolve each image from its document handle. Keeping just an index in the
scene avoids copying pixel buffers on reflow but requires the presenter to
hold the matching store. Images break between neighboring fragments and
share reverse hit tests with text. The first geometry test had no image
binding. After wiring, `make check` passed 108 Rust tests on Linux 1.88,
including reflow from alternate text to percentage, height-only and intrinsic
sizes at both reference widths. Browser resource lookup and native drawing
are the next integration step.

## Styled flow

**2026-12-21 · Revision 0.6c · R06–R09 · Partial R4**

The [formatter](../../crates/engine/src/styled.rs) turns the R3 style map into
block backgrounds, borders and lines. An explicit stack avoids nesting layout
calls. Closing a block rotates its decoration before the child paint items.
This costs extra moves for deeply nested colored blocks but avoids a second
tree. Mixed-sign sibling margins, fixed height and inline wrapping have
independent geometry tests. Two regressions caught an empty keyboard target
and a line that fit only when measured in separate pieces. Final visibility
now determines link indices and candidate widths use the joined text.

Linux x86_64 Rust 1.88, locked `make check` passed 84 tests including six
style-to-scene checks and reference widths of 320 and 1024. The formatter
is separate from the baseline reader until a styled page is connected.
Inline edge decoration, baseline alignment across different font sizes,
images and native pixel comparisons are still open.

## M3 fixture styles

### Box and color values

**2026-12-21 · 0.5-css.3 · R05 and R06 styles · R3 verified on synthetic
fixtures** — The computed map includes dimensions, margins, padding, border
widths and colors. Side shorthands parse as a unit before applying each side
so malformed inputs cannot partially erase valid declarations. Separate border
style metadata preserves solid style even at zero width. Layout receives
numeric widths and a shared color. Resolving percentages here would require
geometry, so the map retains CSS percentages.

Linux x86_64, Rust 1.88.0, unchanged lock. The [R3 command](../verification/rendering.md#m3-style-reproduction)
passed 25 tests in this revision, including the independent cascade, relative
units, side precedence, missing links and inheritance after a 240-element
subtree. A regression test exposed a comment joining an identifier to a
parenthesis. Function recognition now requires adjacency. Engine formatting,
strict all-target Clippy, local Markdown links and staged whitespace passed.
No external CSS libraries, live loads, native tests, layout checks, or public
input budget review. R4–R6 and integration remain separate work.

### Computed typography

**2026-12-21 · 0.5-css.2 · R05–R06, R3 partial** — The fixture pass resolves
font, line height, whitespace and underline, including heading, link and code
defaults. The same Font type keeps host measurement compatible with M1. The
fixture defaults override its 18 px size. A depth-bounded multiplier stack
preserves unitless inheritance without exposing that metadata to layout.
Length and percentage line heights instead inherit their computed pixels.
Relative products saturate on overflow to avoid nonfinite inherited values.
Two font faces and booleans approximate full font matching and decoration.

Linux x86_64, Rust 1.88.0, unchanged lock, synthetic cases in this revision.
All 15 tests passed with `cargo test --locked -p engine css:: --lib`. Engine
format and strict Clippy checks passed. No native, metrics or geometry checks.
Next, compute dimensions, margin, padding and borders.

### Fixture cascade

**2026-12-21 · 0.5-css.1 · R05, R3 partial** — The independent Rust pass
applies display and colors across embedded, linked and inline rules. See
[ADR 009](../decisions/009-styles.md). A stable sort and two importance passes keep
ties in source order at the cost of sorting per element. Iterative child chains
can retry a higher ancestor without recursive backtracking. Opaque nested CSS
blocks avoid splitting on quoted or nested delimiters. Unsupported selector
lists are rejected intact. Metadata stays hidden under author overrides.

Linux x86_64, Rust 1.88.0, unchanged lock, synthetic cases in this revision.
A nested at-rule initially swallowed the following declaration. Recovery now
resumes after its block. All 10 tests passed with
`cargo test --locked -p engine css:: --lib`, plus `cargo fmt -p engine -- --check`
and `cargo clippy --locked -p engine --all-targets -- -D warnings`. No native
or layout checks. Next, resolve typography, relative units and box properties.

## CPU compositing

**2026-12-21 · Revision 0.6-paint.1 · M3 R07–R09, S03–S04 · Partial R4, R5, N1 and S3**

[CPU paint](../decisions/021-cpu-paint.md) replays fills, borders, images and
text with one CSS-to-device transform. Use opaque white with dark reader
text and blue links so pixels stay independent of system appearance.
Author colors take priority. A translucent background preserves focused
text contrast on white. An inset ring keeps focus visible on opaque images
at the cost of covering edge pixels. A font-relative underline with a
one-pixel minimum keeps the cue visible at low zoom without parsing another
font table. It may cross descenders.

The first test overestimated the top row of a 32 px A by one. The pinned
1352-unit height reaches the last sample in row 13. A separate regression
reproduced a two-row scroll jump as the baseline crossed zero. Ties now
snap toward positive infinity instead of away from zero. Per-run snapping
keeps fractional advances but does not support subpixel origin phases.

On Linux x86_64 Rust 1.88.0, using the font module and regular face from
`34d0e6e` locally, all 15 [paint tests](../verification/rendering.md#m3-cpu-compositing)
passed in debug and release. Cached frames matched fresh output byte for
byte across scroll, focus, scale, resize, recolor and text edits. Cases
include the original reader at 0.5× through 6×, styled PNG placement,
transparent GIF, partial alpha, clip edges, all eight faces, cancelled
frames, cache eviction and frame limit arithmetic. Engine formatting,
strict locked all-target Clippy, single-engine guard and all 12 local
manifest checks passed. The shared OFL notice matches upstream after
whitespace cleanup. Staged whitespace and 20 new local links passed with
the font decision from the same test revision.

Integrate the font module before building this slice. Native presentation,
bundle license inspection, full workspace checks, generation rejection and
peak memory measurement remain open. No network, script or release change.

## Display list

**2026-12-21 · Revision 0.6b · R08 · Partial R4–R5**

Rust emits ordered text and fill items. Each carries document bounds, an
optional effective clip and a link identity. Storing bounds twice adds snapshot
bytes but keeps cursor, focus and reverse hit tests independent of text layout.
A regression covers clipping at the exact edge of a foreground non-link that
covers a link. The old run-only scene lacked this representation.
`make check` passed 36 tests on Linux Rust 1.88. The Mac debug native suite
passed after switching presentation to the list. Styled boxes, images and the
in-repository glyph rasterizer remain to be connected.
