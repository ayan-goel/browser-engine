# Three replacements for Field Notes

Ayan reviewed the shipped window on 2026-12-24 and said it looks vibe coded.
He is right. This page audits that window and offers three static directions.
Nothing here is built. [ADR 245](../../decisions/245-design-directions.md) is
Proposed until he picks one.

| | Start | Reading | Private | Together |
| --- | --- | --- | --- | --- |
| **A · Document** | [start](a-start.png) | [reading](a-reading.png) | [private](a-private.png) | [sheet](a-sheet.png) |
| **B · Galley** | [start](b-start.png) | [reading](b-reading.png) | [private](b-private.png) | [sheet](b-sheet.png) |
| **C · Running text** | [start](c-start.png) | [reading](c-reading.png) | [private](c-private.png) | [sheet](c-sheet.png) |

**Recommendation: B.** It gives tabs, scrolling and a new tab one idea, the page's own
shape, and nobody needs to know what a line box is to use it. A is the safe choice. C is the boldest and the
easiest to tire of.

## What is wrong now

Every screen uses the same kit: cream, forest green and terracotta, a serif
title, small monospace, hairlines and rounded rectangles. Current critiques
name that set as the second default AI tools reach for once purple gradients
are banned ([Undefault][tells], [LLM UI Smells][smells]).

| Screen | What reads as generated | Why it fails |
| --- | --- | --- |
| [Start](../app-start-light.png) | Flat mountains, pines, sun, birds and a boat fill a third of the window | Stock scenery with no link to a browser engine. It pushes the only useful rows down |
| | OFFLINE COLLECTION in tracked monospace over a 48 pt serif title | An eyebrow that repeats what the title and footer say |
| | 01, 02, 03 with diagonal arrows | The pages are not steps, and ↗ usually means a link that leaves |
| | Three equal rows between four equal hairlines | Nothing ranks. It could be a pricing page |
| | "These pages are stored on this Mac" and "3 pages" | The interface explains itself and counts three visible rows |
| [Reading](../app-reading-light.png) | A dark rail with one ivory rounded card for the selected tab | The card is a button shape. It touches neither the address nor its page |
| | A different outline icon beside every row | Icons decorate labels that are already clear |
| | Mountain logo and "Offline Reader" in the corner | A web app signature. Apple says not to title windows with the app name ([toolbars][toolbars]) |
| | A 232 pt rail holding one tab, TABS and the number 1 | A fifth of the window carries almost nothing |
| | A 52 pt toolbar with Home and a permanent Offline label | A state that never changes needs no badge |
| [Private](../app-private-dark.png) | The same picture recolored, with spectacles twice | Looks like dark mode. The word Private appears twice and still has no weight |
| [Crowded](../app-crowded-light.png) | Pastel page icons numbered 01 to 03, repeating down 16 rows | Three colors and numbers that identify nothing once a page repeats |
| [Drawer](../app-drawer-dark.png) | The desktop rail slides over a dimmed page | A phone pattern in a Mac window |
| [Library](../app-library-dark.png) | Serif title, underlined web tabs, a mint switch, an outlined Done and a filled Open on every row | A settings template. The repeated white buttons outweigh the titles |
| [Settings](../app-settings-light.png) | Icon, bold title and gray sentence on three ruled rows, then a footnote | The feature-list template used for two switches and a button |
| [Find](../app-find-light.png), [draft](../app-address-light.png) | Stacked rounded strips, each with its own border, tint and icon | Four bands compete with the page before it starts |
| [Failure](../app-retry-dark.png) | A full-width brown banner with a circled icon and an ivory button | A stock alert. 72 pt of chrome for one short line and an address |

The deeper fault is that the look came first. Nothing in it came from what
this browser does, so the same skin would fit a journaling app.

## A · Document

*A Mac window whose title bar shows where you came from and where you can go.*

- **The one decision of its own.** Back and Forward are the names of the pages
  they open, on either side of the current title. You never press Back to find
  out. There is no unlabeled pair of arrows to learn.
- **Tabs** share one 28 pt strip and always have equal widths. The selected
  tab is the toolbar's color and joins it. The others sit back.
- **Address** is the centered title: 13/16 semibold, with the address at 11/14.
  Click it or press ⌘L and it becomes a field.
- **New tab** is a Finder-style table of bookmarks and visits in 24 pt rows.
  Typing filters it, and Return opens the selected row.
- **Private** darkens only the chrome, says Private at the trailing edge and
  replaces the missing records with one plain row.
- **Type and color** are San Francisco and system grays. The focus ring would
  follow the person's accent color. Graphite is shown.

**Weakness.** It is easy to respect and easy to forget. The table is dull
until there is real history, long names beside the title must truncate, and
equal tabs truncate past about eight.

## B · Galley

*Printers pulled a long proof to check the setting before cutting pages. This
browser sets its own lines, so it can show the proof.*

- **Tabs** are the whole pages in miniature, painted by the engine at one scale.
  A long page is a long tab. The magenta frame is the part on screen, and
  dragging it scrolls.
- **Address** is one full line of text. When a link has focus, its destination
  appears at the far end, apart from the address and in another color.
- **Measurements** stay outside the page and stay quiet. The ruler shows page
  width and the magenta bar the text column. The margin has one tick per line
  and a number only for the line in focus. Both come from the engine's layout.
- **New tab** hangs the recent pages full length beside one ruler. The magenta
  rule marks where reading stopped, and the caption says it as a percentage. Click any
  paragraph to open the page there.
- **Private** keeps no page pictures, so its tabs are words in a black rail.
  The signal color goes too. The word Private is the largest text in the chrome.
- **Type and color** are Lucida Grande at 11 and 13 pt, the Mac's own interface
  face until 2014 and sturdy at small sizes, on cool gray. Magenta #b3005e
  appears only on a measurement, a position or a link destination.

**Weakness.** It has more to look at than anyone needs for every page. The
ruler and margin should hide with one shortcut. Page-shaped tabs show about
three long pages at once, so a crowded window needs a cropped form that has not
been drawn. Storing the reading position is a new record that needs consent.

## C · Running text

*Chrome set as a paragraph. Tab titles wrap like words and never truncate.*

- **Tabs** run in 17/24 Helvetica Neue and break onto another line when they
  run out of room. The current one is bold and black.
- **Address** has its own fixed line above. Controls are words, with no icons.
  Address, tabs and page text share one left edge.
- **New tab** is a permuted index, the form old Unix manuals used. Each
  heading appears under every significant word in it. Type a word to narrow it.
- **Private** loses the yellow. The band turns gray, and Private sits in the
  margin where nothing else ever goes.
- **Type and color** are one family in two sizes on flat #f4d24a, closed by a
  darker line. Page content is hard to mistake for trusted chrome.

**Weakness.** The yellow is still loud beside most sites. The band takes 76 pt for
one line of tabs and 24 pt for each line after, and an index of read headings needs new storage.
The shared left edge only holds on pages with this margin.

## Rejected

| Idea | Reason |
| --- | --- |
| Recolor Field Notes | The composition is the problem, not only the palette |
| Copy macOS glass | Imitated system material looks broken, and nothing here needs depth |
| Pages as book spines or side-by-side columns | Rotated titles are hard to read and columns starve the page |
| Address inside the selected tab | The most important text would move with every switch |
| Tint chrome from the page | A page must not style trusted chrome |
| Load timings and byte counts in the toolbar | Numbers nobody can act on. Line widths answer the article's own question |
| Bars standing in for text in B's tabs | They read as a loading placeholder. Real miniatures are recognizable |
| A width beside every line in B | Twenty numbers competed with the article |
| 22 pt tabs on a stronger yellow in C | A poster, tiring in a window used all day |
| First C private window, black with yellow | Near-black plus one loud color is another stock look |
| First B link destination, beside the address | It could be read as the current address |

After each round the question was whether a one-line prompt would produce it.
Round one failed on both private windows and on C, whose chrome ignored the
page margin. Round two failed on A, which had restraint and no idea, and on B,
which needed explaining. The third round is saved here. A's start table is the
most ordinary screen of the nine, and that is a fair mark against it.

## Checks

Contrast was computed from the hex values. The lowest readable text is 5.0:1.
The focus ring in A is at least 3:1 against field and toolbar. B's idle signal
color is 4.9:1 on the rail. Disabled controls are below 4.5:1.

Toolbar buttons are 44 pt wide and 44 pt or more high. B's two private tabs
are 44 pt rows. A's tabs are 28 pt,
which is Apple's default Mac control size ([accessibility][access]). C's tab
lines are 24 pt. Both miss the 44 pt rule in [D01](../../../SPEC.md#design), so
choosing A or C means changing that rule or the row height. Keyboard order,
VoiceOver, Increase Contrast, narrow windows and dark appearance are not drawn.

## How the captures were made

Each is a static 1,052 × 781 pt mockup at 2x, rendered offscreen on macOS 27.2
with its own fonts and SF Symbols. Window buttons are the real AppKit
controls, drawn active from a window that was never shown.
Page pixels, miniatures, line positions, the measured width and the focused link came from
`reader_pixels` and the reader snapshot. Text in
the white miniatures was darkened, since shrinking fades it. Visit times, bookmarks, reading
positions and open tabs are sample data. A borderless system web view laid out
the mockups outside this repository and stored nothing. It is not in the app.

## Sources

- Apple Human Interface Guidelines: [toolbars][toolbars],
  [windows](https://developer.apple.com/design/human-interface-guidelines/windows),
  [typography](https://developer.apple.com/design/human-interface-guidelines/typography)
  (13 pt default, 10 pt minimum), [color](https://developer.apple.com/design/human-interface-guidelines/color)
  and [accessibility][access].
- John Gruber on [Safari 15's tabs](https://daringfireball.net/2021/10/the_tragedy_of_safari_15_quote_unquote_tabs):
  the active tab should pop and belong to the chrome.
- Orion's maintainers on [compact tabs](https://orionfeedback.org/d/7573-improvements-to-compact-tabs?page=4):
  the address should not move.
- Brent Simmons on [stock Mac controls](https://inessential.com/2018/12/06/on_using_stock_user_interface_elements_o.html)
  and [NetNewsWire's timeline](https://inessential.com/2018/10/09/the_design_of_netnewswires_timeline.html):
  equal row heights and no grid lines.
- Linear on [its redesign](https://linear.app/now/how-we-redesigned-the-linear-ui):
  less color in the chrome, more contrast in the text.
- Sublime Text on [using the pixels you have](https://www.sublimetext.com/blog/articles/anatomy-of-a-next-generation-text-editor).
- TidBITS on [readable tab titles](https://tidbits.com/2025/07/03/do-you-use-it-browser-tab-management/).
- *How to Read and Correct Proof*, 1929, on [what a proof is for](https://www.gutenberg.org/cache/epub/79200/pg79200-images.html).
- Friedrich Forssman's [Reclam redesign](https://www.reclam.de/data/media/Die_Welt_in_Gelb.pdf),
  one flat yellow and strict type across a whole series.
- [Undefault][tells] and [LLM UI Smells][smells] on generated design.

[tells]: https://undefaultstudio.com/tells
[smells]: https://gist.github.com/birep/bb865b2799d3f86d55fde62d7911afbb
[toolbars]: https://developer.apple.com/design/human-interface-guidelines/toolbars
[access]: https://developer.apple.com/design/human-interface-guidelines/accessibility
