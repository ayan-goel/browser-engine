# Authored tree construction

Two matrices fix **36** original pairs for
[ADR 248](../../docs/decisions/248-html-tree.md). One side omits or crosses
tags. The other writes out the tree that the HTML Standard gives it.

One observation passes when both sides have equal text runs, fonts, links,
height and pixels at 160 and 640 px. Boxes carry borders and backgrounds, so
a misplaced empty one still shows. A reference that paints nothing fails.
Names and sources must be distinct. No filters or skips. A mismatch or crash
fails the run. No case comes from html5lib-tests or WPT.

| Group | Count | Distinctions |
| --- | ---: | --- |
| [Flow](../../crates/engine/tests/html_tree/flow.rs) | 18 | Lists, definitions, paragraphs, headings, crossed formatting, links, stray tags, late metadata and attributes |
| [Tables](../../crates/engine/tests/html_tree/tables.rs) | 18 | Cells, rows, groups, captions, columns, spans, nesting, content ahead of the table, forms and legacy attributes |

Pixels cannot show every difference in a tree. [Unit cases](../../crates/engine/src/html/tree/tests.rs)
compare 87 pages with trees written by hand, and check that each well-formed
result reads back unchanged. A [page check](../../crates/engine/tests/html_tree/page.rs) compares an
old-style page at three widths and pins four cell positions.
[Guest checks](../../crates/isolator/tests/html_tree.rs) require byte
equality with native replies. None of these adds rows. The
[local total](README.md) excludes this group until it is registered.

## Results

At `6623239` 7 of 18 flow pairs and 2 of 18 table pairs matched on Linux
debug. [Revision 1.03-tree.1](../../docs/progress.md#html-tree-construction)
matched all 36 in debug and release.
