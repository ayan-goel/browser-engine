# 245 · Replacing the Field Notes look

**Accepted, option B · 2026-12-24 · M7 · D01, B01–B05, P01–P02**

The owner reviewed the shipped window on 2026-12-24 and said it looks vibe
coded. The [audit](../design/directions/README.md#what-is-wrong-now) agrees.
At 3:57 PM ET he took the recommendation, with rulers and measurements hidden
until he turns them on. His choice also approves one saved reading position,
never in private windows. [ADR 246](246-galley.md) records the result.

## Options

| | A · Document | B · Galley | C · Running text |
| --- | --- | --- | --- |
| Tabs | Equal strip joined to the toolbar | Whole pages in miniature, in a rail | Titles that wrap as text |
| Address | The window title, between named Back and Forward | One line, with link destinations apart | A fixed line above the tabs |
| New tab | Table of bookmarks and visits | Full pages, marked where reading stopped | Permuted index of headings |
| Private | Dark chrome, records row replaced | No page pictures, black rail | Color removed, name in the margin |
| Type | San Francisco 13 and 11 | Lucida Grande 13 and 11 | Helvetica Neue 17 and 13 |

## Recommendation

Choose B. Its tabs, scroll position and new tab all show the page's own
shape, so the look has a reason that a palette cannot supply. A is the fallback if the window
should disappear. C needs the most tolerance for color and chrome height.

## What a choice would require

- **All** replace the palette, Stillwater, the logo and the start page, and
  redraw Library, Settings, Find and failure states before building.
- **A** needs a 28 pt tab height, which D01's 44 pt rule forbids today.
- **B** needs one bounded miniature per open tab, a way to hide the
  measurements, and a crowded rail. Marking a reading position would add a
  stored record under P03–P04 and is not approved here.
- **C** needs a 24 pt tab line under the same rule, and stored headings.

In every option the page supplies only text, pixels and geometry to trusted chrome.
Titles, headings, miniatures and link destinations stay bounded and inert. Private windows
write none of them. The reasons for rejected ideas and each option's weakness
are in the [comparison](../design/directions/README.md#rejected).
