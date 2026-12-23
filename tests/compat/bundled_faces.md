# Bundled font faces

The [authored matrix](../../crates/engine/tests/bundled_faces.rs)
checks 48 distinct descriptor bodies in source order. It measures the
[offline subset](../../docs/decisions/221-bundled-faces.md) separately
from the [pinned WPT calls](../wpt/README.md#combined-observations).
Each test page declares the family list before the face. Count a row
once when the 20 px parent and inherited child both use the expected
physical family, weight and slant and the next rule sets a 37 px width.
Duplicate or missing rows, mismatches, crashes, skips or timeouts fail
the group. Controls, profiles and masks add no observations.

| Rows | Input | Expected physical result |
| --- | --- | --- |
| 1–4 | Book bound to LiberationSerif Regular, Bold, Italic, BoldItalic in turn | Each named serif file, despite the mono fallback and a normal request |
| 5–8 | Same four LiberationMono files in order | Each named mono file over the serif fallback |
| 9–12 | Quoted names and sources, case folding, quoted and bare TrueType hints, reversed descriptor order | Regular mono |
| 13–16 | Weights 1, 599.5, bold with italic, 1000 | The sole file is regular mono even when the requested slot is absent |
| 17–22 | Empty body, missing family or source, empty values, family list | Regular serif fallback |
| 23–30 | Bare string, bare filename, absolute path, traversal, HTTPS, file, data, local lookup | Regular serif fallback |
| 31–34 | Fragment, query, changed filename case, unpinned family | Regular serif fallback |
| 35–40 | Wrong format, technology hint, source list, important, repeated source or family | Regular serif fallback |
| 41–48 | Oblique, inherit, weights 0 and 1001, range, relative weight, coverage restriction, malformed descriptor | Regular serif fallback |

## Independent controls

[Native controls](../../crates/engine/tests/bundled_faces/controls.rs)
check the requested traits after fallback, changed traits on descendants,
shorthand rollback, priority and family order. They also cover missing
and ineligible sheets, a resize in both directions, blocked elements,
non-sheet rules, reserved names and the three bounds. In a 44 px
column the four 20 px serif digits occupy 40 px. A mono digit uses
1,229 of 2,048 units per em. Three fit at just over 36 px and the
last wraps. Compare complete scenes and RGBA against direct mono
selection and require different ink from the serif control.

The [v4 guest](../../crates/isolator/tests/bundled_faces.rs) uses the
same widths and two 24 px lines. A linked sheet binds Book to regular
and bold serif. The style element replaces those two slots with italic
and bold italic mono. The attribute requests bold. Bit 0 blocks the
element and bit 1 blocks the attribute. The source list returned for
styles must contain only the linked sheet. Image discovery must be empty,
including for the unsupported HTTPS source.

| Mask | Direct reference | Linked widths in pixels | Height |
| --- | --- | --- | ---: |
| 0 | Bold italic mono | 36 then 12 | 48 |
| 1 | Bold serif | 40 | 24 |
| 2 | Italic mono | 36 then 12 | 48 |
| 3 | Regular serif | 40 | 24 |

Compare native and guest scan replies and the entire page packet.
Compare the page again with a native document using the indicated
built-in face directly. Check every hit in the 44 × 48 window and
require four distinct, nonblank RGBA buffers.
See [reproduction](../../docs/verification/rendering.md#bundled-faces).
