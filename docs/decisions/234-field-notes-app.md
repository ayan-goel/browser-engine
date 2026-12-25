# 234 · Field Notes in the app

> Replaced by [Galley](246-galley.md) on 2026-12-24. Its rules for drafts,
> commits, focus and one owner per control still hold.

**2026-12-23 · M7 · D01, B01–B05, B08–B10, P01–P02**

The owner chose Field Notes on 2026-12-23 after reviewing the
[two layouts](191-reader-chrome.md), the [start screen](196-field-notes.md)
and the [independent tabs](200-study-tabs.md). This decision moves that
direction from the study into the shipping window. It replaces the
horizontal tab strip and the first toolbar. There is no second chrome and
no setting to restore the old one.

The reviewed states are [reading](../design/app-reading-light.png),
[start](../design/app-start-light.png), [crowded tabs](../design/app-crowded-light.png),
[compact drawer](../design/app-drawer-dark.png), [private](../design/app-private-dark.png),
[long draft](../design/app-address-light.png), [Find](../design/app-find-light.png),
[retry](../design/app-retry-dark.png), [Library](../design/app-library-dark.png)
and [Settings](../design/app-settings-light.png).

## Window

Keep a titled AppKit window with its own close, minimize and zoom buttons.
Let the content continue under a transparent title bar. An empty unified
toolbar centers the native buttons in the first 52 pt row. It is hidden in
full screen, where it would become a blank strip. Moving the buttons by
hand was rejected, since AppKit may place them again at any time.

The rail is 232 pt wide. The study used 224 pt, which cut the title "Where
the line breaks" in the selected row once its close control had a full
target. The default window grows to 1,052 × 781 pt so the article keeps
its 820 pt width. Below 900 pt or 480 pt high, or after Hide Tabs, the
same rail opens over the page as a drawer. One rail serves both, so tabs,
selection and closing have a single owner. The choice to hide it lasts as
long as the window and never reaches disk.

## Trusted rows

The address row shows only the committed address, with its scheme and host
emphasized. A draft uses plain text. A pending destination stays in its
own line below. Reload becomes Stop while a page loads. The bookmark
control opens the existing review and never saves by itself.

Every target is at least 44 pt high. A focused field gains a 2 pt edge as
well as a color. Tabs accept Tab and arrow keys without the system's full
keyboard access setting. Increase Contrast strengthens lines and secondary
text. The drawer slides only when the window is visible and Reduce Motion
is off.

Tabs with equal titles add the last part of their committed address. A
page number marks a bundled page. No site icon is requested, and a page
outside the bundled set gets a plain sheet.

## Start page

⌘T, ⌘N and launch open the contents page of the three bundled chapters.
It lies over the tab's own home document, which stays hidden from keys and
assistive clients. The study loaded a separate reader and swapped it in.
Reusing the tab keeps one history, one zoom and one stale-action rule, at
the cost that Back from the first chapter shows the home document rather
than the start page.

The address stays empty while the start page shows, because no document is
on screen. Only a commit in that tab leaves the page. Loading and failure
keep it in place under the usual trusted lines. Find, Reload, Select All
and Bookmark are unavailable there. An opened bookmark goes straight to
its document. Saving a window records an unused new tab as its home page,
which the review lists before anything is written.

Stillwater is drawn from path literals in the browser. A bundled image was
rejected because the packaged and test builds have different resources, and
a second palette needed no second file.

## Library and notices

Keep the sheet, its reviews and its store. A permanent Library column was
rejected in the [earlier review](../progress/2026-12-21-records.md#native-offline-library)
because it crowds out complete addresses. The rail therefore opens the
sheet at a section and shows no saved records itself.

Section tabs, switches and buttons are native controls with custom
drawing. They keep their titles, keyboard equivalents and accessibility
roles. The previous sheet used a system segmented control. It was
replaced because its accent color and shape belong to another product. The
cost is that a future AppKit appearance will not restyle them.

## Menus and settings

The menu bar stays native, with one owner for each shortcut. The page menu
in the address row holds what a compact window has no room for and binds
its entries to that window.

Settings shows only the two preferences that already exist. Appearance
follows the system, because an override would need a new stored record and
would let the chrome disagree with system contrast settings. A separate
preferences window was rejected, since consent would then have two places
with different rules about stale revisions.

## Limits

The page renderer, its colors and its bridge are unchanged. No entitlement,
network path, stored record or default permission changes. The study stays
in the tree as the record of the comparison. [D1](../verification.md#d1--browser-design)
remains open until a person checks the visible window and VoiceOver.
