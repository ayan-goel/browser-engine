# Styled documents and acceptance

## Styled document acceptance

**2026-12-21 · Revision 0.12 · M3 verified for the declared fixture subset**

The combined Linux x86_64 `make check` and Apple Silicon macOS 27.2.1
`make verify` runs passed 358 tests with Rust 1.88 and Swift 6.4.2. The
signed fixture worker matched all 7,372,800 RGBA bytes and return-link
geometry on both the direct and in-memory HTTPS paths. Native debug and
optimized reader, shell, text, shortcut and profile checks passed. The
[case index](../gates.md#m3--styled-documents) links the following results.

- **R3** Cascade, malformed declarations, inheritance and all 90 pinned
  CSS color values matched. No full CSS conformance claim.
- **R4** The pinned page matched authored positions, line breaks and image
  sizes at 320 and 1024 CSS px. Pending image space, fallback text,
  combining marks and missing glyph cases passed. Inline edges wrap.
- **R5** Scroll kept parse counts fixed. Replay and retained DOM edits
  matched full geometry and pixel recomputation. Recolor preserved geometry.
  Zoom and 1×/2× frame changes passed on the Mac. No physical monitor move.
- **R6** Malformed splits, stale handles and HTML ceiling checks passed.
- **N1** Denied destinations never reached a document parse or commit.
  The reader has no network path. One approved read committed once.
  Independent header colors and link edges matched at both widths.

This gate covers the documented Latin, image and normal-flow subsets.
Mixed-size inline text uses centered line boxes, with no shared typographic
baseline. Pending and unavailable images share the fallback path. Broader
compatibility, production isolation and live browsing remain separate.

## Styled fixture geometry

### Pending inline images

**2026-12-21 · Revision 0.6-inline.3 · R07–R08 · Partial M3 R4–R5**

Inline images now keep their declared dimensions with or without pixels.
The fixture lookup has one absent state for pending and failed resources.
Share alt text behavior between them and repeat layout on arrival. With
one specified side, measuring the alt text before placement costs another
local text pass but avoids assuming a ratio. Two specified sides need no
estimate. A transparent fill preserves the linked rectangle while the
pixels are absent. Only a decoded image can emit an image index. Alt
text can overflow a fixed height. No asynchronous loader was introduced.

All three [pending cases](../../crates/engine/src/styled/tests/pending.rs)
first failed. A 70 px reservation vanished, alt text merged into the
following word and the percentage-sized image missed a wrap. With
the fix, the two-axis case keeps following text, anchor and hit geometry
identical on arrival at 320 and 1024 CSS px. The one-axis cases replace
the estimate with the intrinsic ratio on the same DOM.

Linux x86_64 Rust 1.88 passed locked offline engine tests (156 unit,
three integration), the browser color page replay, all-target engine
Clippy with warnings denied and the [color parity check](../verification/renderer.md#offline-raster-worker).
Both child comparisons matched all 7,372,800 RGBA bytes and the return
link. All six offline example checks passed in debug and release.
`sh benchmarks/run.sh 0 1` verified fixture hashes and completed all
six cases through 100,000 nodes on the working tree. This was a
correctness run only. No Mac, paired performance or public testing.
Mixed-font baseline alignment and broader compatibility remain open.

### Inline fragments

**2026-12-21 · Revision 0.6-inline.2 · R06–R08 · Partial M3 R4–R5**

Inline margins and decoration now participate in word fitting. Queue edge
markers with words and keep a stack of open fragments across lines.
Reusing block decoration avoids a second paint tree but moves descendant
items when outer widths become known. Only the first and last fragments
carry side edges. Transparent linked padding emits a transparent fill for
reverse hits. Inline IDs reserve tree order on entry and acquire the first
border-box top after wrapping. Empty IDs retain their flow position.
Images fit with their own edges and align to the bottom of the line.

The first five new [geometry cases](../../crates/engine/src/styled/tests/fragments.rs)
failed on missing edges, a missing image ID and an ID at 10 instead of
38 px. Follow-up cases caught spaces outside their owner's decoration
and a surviving space after a forced break. Retaining edge counts with
the collapsed space costs extra tail measurement but keeps both the
unbroken order and the trimmed wrap. A nested block suspends ancestor
fragments. A separate CPU test checks the outer border, both backgrounds
and foreground ink at 320 and 1024 CSS px.

Linux x86_64 Rust 1.88 passed 17 styled cases plus the added CPU case,
15 paint tests and the browser color page reflow check offline and locked.
Strict engine Clippy and formatting passed. No Mac or public
content. The formatter still centers mixed text heights, uses line height
for text box geometry and can split kerning at decorated or ID boundaries.
Next, reserve declared inline image space before decoding.

### Block image placement

**2026-12-21 · Revision 0.6-inline.1 · R06–R08 · Partial M3 R4**

A block image now participates in normal sibling flow and records its ID
at the top border. Resolve size before opening the block so auto margins
center the actual image and line height cannot enlarge it. Reusing the
block formatter costs a local style copy but keeps margin collapse and
decoration order shared. Missing images retain declared space. Alt text
may overflow a fixed height like other block text.

On Linux x86_64 Rust 1.88, the two new cases first reported a missing ID
and a 40 px advance where 20 px was expected. All nine styled tests,
three CPU replay tests and offline locked all-target engine Clippy with
warnings denied then passed. Checked image centering and hit boundaries
at 320 and 1024 CSS px. No native checks. Next, wrap inline edges and
resolve inline IDs after line breaks.

## Reader acceptance replay

**2026-12-21 · Revision 0.11a · R4–R6, N1**

Added [browser assertions](../../crates/browser/src/reader/acceptance.rs) that
compute header positions from the authored containing width, margins, padding,
line-height and font size. At both 320 and 1024 CSS pixels the real font path
matched expected line breaks, link edges and three independently selected
background pixels. Test-only counters distinguish document parses from commits
without instrumenting the production build. Denied URLs produced neither.
A typed read parsed and committed once. Resizing, scrolling and zoom kept the
parse count fixed and a fragment committed without another parse.

Edited the same DOM for color and text and compared both full scenes and all
pixels against new documents. Recolor retained geometry. The longer paragraph
moved the next line down. Malformed HTML with duplicate attributes, broken
UTF-8 and NUL recovered identically at every split, and four chunkings of
excess depth or attributes produced the expected errors. Linux Rust 1.88
passed all four new tests and strict browser and engine Clippy. No Mac run
in this slice. Inline decoration and pending image placement remain separate.

## Escaped color functions

**2026-12-21 · Revision 0.9c · R05, V02, X1**

The tokenizer consumes escaped function names as borrowed slices and decodes
their characters during comparison. This avoids allocating a string per token.
Unsupported escaped selectors still invalidate the entire list. The two pinned
failures reproduced on Linux, then became unexpected passes after the fix.
Both computed the exact expected RGB channels. Removed both failure allowances
and added direct assertions for the literal spelling, both escaped spellings,
hex length, invalid scalar values and whitespace boundaries.

Rust 1.88 debug and release each matched all 90 selected upstream vectors
with no failures, skips, crashes or timeouts. All 26 CSS tests and strict
engine Clippy passed. No broader CSS compatibility claim. General identifier
escapes and the excluded modern color syntax remain unsupported.

## Offline CSS color vectors

**2026-12-21 · Revision 0.6-wpt.1 · R05, V02, X1 · Partial M6 evidence**

The [manifest](../../tests/wpt/README.md) pins four WPT sources and the license at
`b8217f317aaa5186cfff734334c4620f574481ce`. The Rust runner uses the original
rows as data to avoid transcription drift and script execution. Exact RGBA8
comparison fits the engine API but loses sub-byte precision. For invalid
colors, preserving a previous declaration distinguishes rejection from a
reset or inheritance. See [ADR 027](../decisions/027-offline-wpt.md).

The initial comparison found two failures. Computed RGB lines 49 and 50
both inherited red instead of producing `#003366ff`. The tokenizer rejects
escapes in the function name. The runner retains both as failures and
rejects a changed result, including an unexpected pass.

On Linux x86_64 with Rust 1.88, all five hashes matched. The [offline checks](../verification/rendering.md#offline-css-color-vectors)
in debug and release each completed 90 selected vectors with 88 matches,
2 expected failures, 0 unexpected failures, 0 unexpected passes, 0 skips,
0 crashes and 0 timeouts. All three Rust tests passed in each build.
The 25 existing CSS tests, engine formatting, targeted Clippy, single-engine
guard and documentation checks for 27 documents passed.

No engine changes, macOS run, JS harness, CSSOM or live tests. Escaped
function names remain unsupported. Recheck both cases when tokenizer work
is in scope. M6 still requires M4, M5 and the remaining compatibility checks.
