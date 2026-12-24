# 196 · Field Notes start screen

**2026-12-23 · M7 offscreen study · D01, B01–B05**

[The chrome comparison](191-reader-chrome.md) left the first screen
open. Use a contents page for the three bundled chapters. A search
box would promise a service this reader cannot provide. Recent history
would need storage and a separate policy for private windows.

## Layout

Keep the controls in the toolbar. The chapter list follows the same
order as the numbered sheets in the rail. Use the original
[Stillwater illustration](../../tests/chrome-study/Stillwater.svg)
at its natural aspect ratio. Only the fixed, local study asset goes
to AppKit. The page renderer never receives this path or gains SVG
support. Number, title and arrow share a single button with an
accessible title. Wide rows also show the fixture key.

In short windows, remove the landscape before removing the eyebrow
and footer. Preserve three nonoverlapping targets at least 44 pt high.
Compact windows use the top right button to close the picker while
the rail is absent. Omit Library in private mode.

## Chapter selection

Keep the current reader hidden while the picker owns the content area.
[Start a separate local reader](../../tests/chrome-study/Navigation.swift)
for the selected chapter. A fresh reader starts at the index, where
ordinary same-document navigation has no delivery ticket. Reload the
index to exercise the same commit boundary as the guide and color page.
This costs one extra fixture render on that path.

Keep the picker visible during delivery. Only the current picker
and reader can publish a successful replacement with the exact
chapter URL. The committed snapshot supplies the address. Clear
callbacks before stopping a dismissed reader because Stop can present
a frame synchronously. Old close buttons and rows cannot target the
next picker. A failure restores the retained page.

## Limits

The [study checks](../verification/shell.md#reader-chrome-study) use
a borderless window kept offscreen. The tab rail is illustrative.
Only the current page survives selection in the original picker comparison.
[ADR 200](200-study-tabs.md) adds a separate run with three retained readers. The address prompt depicts
focus and accepts no input. No user profile, saved visits, live loads,
default tab behavior or production window changes. Keep D1 open for
a design choice, actual tab switching, keyboard and accessibility review.

The owner chose this direction on 2026-12-23. [ADR 234](234-field-notes-app.md) records the app.
