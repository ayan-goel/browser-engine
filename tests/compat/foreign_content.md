# Authored foreign content and quirks

Two matrices fix **32** original pairs for
[ADR 250](../../docs/decisions/250-foreign-content.md). One side uses a
drawing, a formula, a frame or quirks mode. The other writes the same boxes as
standards markup.

One observation passes when both sides have equal text runs, fonts, links,
height and pixels at 240 and 640 px. A reference that paints nothing fails.
Names and sources must be distinct. No filters or skips. A mismatch or crash
fails the run. No case comes from html5lib-tests or WPT.

| Group | Count | Distinctions |
| --- | ---: | --- |
| [Graphics](../../crates/engine/tests/foreign_content/graphics.rs) | 18 | Sizes from attributes, rules, ratio and defaults, hidden content, flex, cells, floats, frames and a formula |
| [Quirks](../../crates/engine/tests/foreign_content/quirks.rs) | 14 | Each named quirk and two cases that must not change |

A control repeats the quirk cases with a document type and requires twelve to
differ. [Other controls](../../crates/engine/tests/foreign_content/controls.rs)
cover cost, links, labels and hostile sizes. [Unit cases](../../crates/engine/src/html/tree/tests/foreign.rs)
compare trees written by hand. [Guest checks](../../crates/isolator/tests/foreign_content.rs)
require byte equality with native replies. None of these adds rows. The
[local total](README.md) excludes this group until it is registered.

## Results

At `d346e20` 1 of 18 graphics and 2 of 14 quirk pairs matched on Linux
debug. [Revision 1.03-tree.2](../../docs/progress.md#foreign-content-and-quirks)
matched all 32 in debug and release.
