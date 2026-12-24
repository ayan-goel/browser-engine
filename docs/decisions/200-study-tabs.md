# 200 · Independent readers in the Field Notes rail

**2026-12-23 · M7 offscreen study · D01, B01–B05**

Extend the expanded [Field Notes comparison](191-reader-chrome.md)
and its [chapter picker](196-field-notes.md) with real local reader
selection. Follow the earlier Safari and Chrome observations there.
Keep the visible labels, native symbols and selected sheet in the
same positions as the wide study. Use the same rail for ordinary
and private comparisons. The latter omits the Library.

## Ownership

Reuse one [ReaderPage](../../crates/platform-macos/ReaderPage.swift)
per committed tab. Switching by reopening a URL would lose zoom,
scroll, document identity and history. Two pages visiting the same
chapter still require independent state. As in the
[existing window](../../crates/platform-macos/ReaderWindow.swift),
only the selected page stays attached. Closing selects the following
reader if present, otherwise the last one left.

Only the [current buttons](../../tests/chrome-study/StudyTabs.swift)
index the current reader array. Replacing the rail retires its controls.
Keep the close target outside the selection target. Clear the callback
and stop pending work before removing the old view. Never keep a
reopen record in this study.

On delivery, recompute the displayed location from the selected
reader while updating all chapter titles. A background completion
can change its own title. It cannot replace the selected page. Watch
the committed URL separately for fragment changes. Reacting to every
frame would also rebuild controls during scrolling and resizing.
While the picker is pending, selecting an existing tab cancels the
preview before returning to the selected reader.

## Scope

Limit interaction to three readers in the expanded window. The
[crowded and compact captures](../verification/shell.md#reader-chrome-study)
remain layout comparisons. Leave the last reader open so no test
asks AppKit to close or activate a window. Only bundled fixtures
run. No history recording, storage, profile, live URL or production
tab changes. Actual key handling, focus, accessible traversal,
overflow selection and last-tab behavior need their own verification
before adopting this design. D1 stays open.

The owner chose this direction on 2026-12-23. [ADR 234](234-field-notes-app.md) records the app.
