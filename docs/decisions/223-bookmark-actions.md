# 223 · Bookmark actions on the current Library results

**M2 · B10, P01–P04 · 2026-12-23**

Extend the [native Library](044-native-library.md). Keep one record
per bundled key. Command-D on an existing key opens its Rename prompt
with the current label. Saving a new key still requires the original
confirmation. A second activation never deletes or duplicates a saved
page. Preserve the [profile validation](024-offline-profile.md) and
existing store format. Private windows never acquire a Library.

Use Command-1, Command-2 and Command-3 on the visible section picker.
Keep shortcuts scoped to the open panel. Command-Return invokes the
same Open button as pointer input only when the current Bookmarks
result contains one row. Plain Return may submit a search. Never
guess an address when two or more rows match. This costs a narrower
query or a pointer choice in an ambiguous list.

A search or section change can replace buttons without a new profile
revision. Bind each bookmark button to its sheet, result identifier
and query text. Check that the owner still has the same store, no
review is open and the revision is current and idle. The revision
check covers another window's edits. Check query text too because
editing may precede a delayed search callback. On dismissal clear the
review, revision and result identity. Retained buttons cannot confirm
anything after that point. Opening creates a new ordinary tab through
the existing resolver and leaves the previous draft intact.

Revert the Library bindings, shortcut routes and [test cases](../verification/shell.md#bookmark-actions)
together. No migration, new records, app entitlement or automatic
opening. Physical keyboard and assistive technology checks remain
distinct from offscreen dispatch.
