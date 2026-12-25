# Authored HTML defaults

Two matrices fix **60** original pairs for
[ADR 247](../../docs/decisions/247-html-defaults.md). One side uses HTML
elements or legacy attributes. The other uses unknown elements with
every value written as CSS and never names an HTML table element.

One observation passes when both sides have equal text runs, fonts, height
and pixels at 160 and 640 px. A reference that paints nothing fails.
Text advances 10 px per character on 20 px lines. Names and sources must
be distinct. No filters or skips. A mismatch or crash fails the run.

| Group | Count | Distinctions |
| --- | ---: | --- |
| [Elements](../../crates/engine/tests/html_defaults/elements.rs) | 28 | Table roles, alignment through rows and groups, captions, columns, nesting, block and inline defaults, hidden |
| [Attributes](../../crates/engine/tests/html_defaults/attributes.rs) | 32 | Each attribute, its malformed and zero values and an author rule above it |

[Controls](../../crates/engine/tests/html_defaults/controls.rs) check
rollback, a common reset, generated boxes and hostile numbers. A
[page check](../../crates/engine/tests/html_defaults/page.rs) compares a logo table,
three paragraphs, one sheet and one picture with explicit CSS at three widths.
[Guest checks](../../crates/isolator/tests/html_defaults.rs) require byte
equality with native replies. None of these adds rows. The
[local total](README.md) excludes this group until it is registered.

## Results

At `d9d19cb` 2 of 28 element pairs and 0 of 32 attribute pairs matched on
Linux debug. [Revision 1.02-html.1](../../docs/progress.md#html-defaults)
matched all 60 in debug and release.
