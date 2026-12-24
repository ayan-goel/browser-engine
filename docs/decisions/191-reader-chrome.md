# 191 · Reader chrome

**2026-12-23 · M7 design study · D01, B01–B05, B08–B10**

Start with the window around the existing reader. Compare the same
820 × 725 pt Rust-rendered article in both wide layouts. The document
keeps its colors when the browser changes appearance. Neither the
app target nor its settings, menus, default tab or permissions change.

## References

Review the [Safari and macOS toolbar observations](../progress.md#trusted-retry-controls)
and [Chrome and AppKit Library comparison](../progress/2026-12-21-records.md#native-offline-library)
from the local studies. The former kept the failed destination outside
the address field. The latter showed how a permanent sidebar could
crowd out full keys at minimum width. The existing [address bar](../../crates/platform-macos/ReaderAddress.swift)
protects the start of a long address and disables completion while
editing. Preserve those properties. Use the local light and dark
captures, SDK symbols and bundled pages only. No web references were
loaded during this review.

## Two layouts

- **Field Notes.** A pine sidebar carries the tabs, then links to the
  existing Library sections. An ivory selected row has a close control
  and a heavier title. The small numbered sheet identifies a bundled
  chapter. No external favicon request. Keep the committed location
  in one row with Back, Forward, Reload, Home and the offline indicator.
  The illustrated start concept indexes the three bundled pages. No
  suggested history, search provider or external destinations.
- **Ribbon.** A light horizontal strip keeps the entire content width
  at the cost of another 44 pt row. Its selected tab meets the toolbar
  and carries a rust-colored top rule. All tabs compete for the same
  line, so a long title can displace the next visible document.

Use Field Notes for the first [AppKit study](../../tests/chrome-study/StudyWindow.swift).
At 1,044 pt the 224 pt rail leaves the full reference width. It keeps
the three titles and Library destinations visible together. Keep its
width fixed on wider screens so that extra space goes to the document.
Below 900 pt or 480 pt high, replace the rail with a compact tab selector
and keep private status separate from the location. A hidden rail
must not reserve document space. In ordinary windows use the Library
with its existing explicit recording and saving choices. Private windows
have no Library actions.

The mockups use a mountain and lake motif drawn for the
start page. The existing reader still opens the bundled index. The
study uses AppKit type and symbols, a folded-page number and a mountain
mark. It reserves space for window controls in a borderless offscreen
capture. Actual traffic lights stay under native window management.

## Screenshot comparison

Use the [wide light capture](../design/reading-light.png) and
[compact dark retry](../design/retry-dark.png) as the native references.
They came from the second offscreen run with the same bundled Rust
reader. These are sample states. The side-by-side mockups remain
in the private design study. Keep the private design link out of
application code and published assets.

Visually, the real article lines and stripe samples remained at the
same positions in the wide reading view. The private compact capture
retains both full fixture addresses on separate rows. In the first
crowded capture duplicate titles were difficult to distinguish.
The revision shows local keys under them and reserves the final
visible row for the current document. Identical visits still have
identical labels. Hide the expansion control when the window cannot
fit a sidebar. Recheck both appearances with the [study procedure](../verification/shell.md#reader-chrome-study).

## Interaction boundary

The study exercises width changes and sidebar collapse around an
existing ReaderPage. Other chrome controls show sample states. The
compact failure preserves the committed color article and depicts a
failed navigation to the guide. A visible Retry control is a study
of placement only. Never derive a retry from the string it displays.

Before adopting a real window, verify per-tab drafts, keyboard traversal,
focus indicators, shortcut routing, long addresses, accessibility names,
private disposal and crowded tab selection with the actual controls.
Use the real history and retry owners, including stale-action refusal.
Keep [D1](../verification.md#d1--browser-design) open. Menus, settings,
and the remaining failure states need separate implementation and review.
[ADR 196](196-field-notes.md) extends the study with an illustrated start and local chapter navigation. Removing the study needs no migration.

The owner chose this direction on 2026-12-23. [ADR 234](234-field-notes-app.md) records the app.
