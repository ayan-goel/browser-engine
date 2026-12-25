# 246 · Galley

**Owner decision · 2026-12-24 · M7 · D01, B01–B05, B08–B10, P01–P04, S03**

Ayan chose [option B](245-design-directions.md) at 3:57 PM ET, with one change.
Rulers and measurements stay hidden until he turns them on. His choice also
approves one saved reading position per page, never in private windows.
This replaces the [Field Notes window](234-field-notes-app.md) whole. There is
no setting to restore the old look.

## Miniatures

A tab's picture is a copy of the layout already on screen, painted by our
engine at 116 pt wide. The main thread copies the finished scene. A worker
paints it. Nothing is fetched, parsed or laid out again, so a picture cannot
cause a load or show a different version. Painting from the document again was
rejected for that reason, although it would have avoided the copy.

A copy is refused above 20,000 items, 1 MiB of text or 4 MiB of decoded
images. That tab keeps its title and shows no picture. One picture holds at
most 4 MiB of pixels. Pictures live in memory, go away with their tab and are
never made in a private window.

The new tab page shows the three pages that ship inside the browser. They are
laid out from compiled content by number, never by address, with no request,
history entry or visit.

## Crowding

The column tries three forms in order, and the selected tab always keeps its
own picture:

1. Whole pages at one scale, at most 240 pt tall.
2. The top of each page, once the whole pages no longer fit.
3. Two lines of text in a 44 pt row, once a page top would be under 28 pt.

Only the third form scrolls. Shrinking every picture was rejected, because a
page under 60 pt wide is an unreadable smudge and the target shrinks with it.

## Trusted rows

The address row shows the committed address, with its scheme and host
emphasized. A draft is plain text over a heavier line. When a link has focus,
the far end of the row says where it opens, in the signal color and starting
with a verb. A pending address has its own line. A failure swaps the row's
light and dark, which stays visible without a hue.

Typing lists the bundled pages whose name or address matches, plus bookmark
names already in memory. Down enters the list. Return in the field still opens
exactly what was typed. Suggesting the first match instead was rejected,
because a draft would then open something nobody asked for.

The permanent Offline label and the Home button are gone from the window. The
first never changed, and Home stays in the Document menu.

## Rulers

View, Show Rulers (⌥⌘R) adds a ruler above the page and one tick per line
beside it. The only number beside the page is the width of the focused link's
line. The choice covers every open window and ends with the app. Keeping it
longer would need another stored preference, which nobody has approved.

## Captures

The [drawings](../design/galley/drawings.png) came first, for every state below.
`make design-captures` takes the matching pictures from the built window,
offscreen. That build alone adds one file that draws the native window buttons
as active, because no check puts a window on screen.

## Reading position

Each recorded visit may hold one number from 0 to 1,000, the share of the page
above the bottom of the window when the person left it. A share still means
something at another width, where a pixel offset would not.

It is written on leaving a page, never while scrolling, and only while history
recording is on. It needs an existing visit, so removing a visit or clearing
history removes it in the same commit. Turning recording off keeps it with
the visit it belongs to.

The record moves to version 2. Version 1 files load unchanged and are replaced
whole by the next edit. An earlier browser refuses version 2 and leaves it
alone. Storing positions in a second file was rejected, since clearing would
then need two commits and could fail between them.
