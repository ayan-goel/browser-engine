# 217 · Reuse one layout on fixture traversal

**Offline fixtures · 2026-12-23 · M2, M6 · B06–B10, N01–N02, P01–P04, R05–R09, V01–V04**

## Keep input identity fresh

[ADR 046](046-reader-navigation.md) uses the current root for input and
idle failure checks. Restoring an old root would let a delayed Stop or
failure affect a different visit. Keep a fresh parse and title extraction
in the [worker](../../crates/browser/src/reader/navigation/prepare.rs),
even on a hit. This preserves parser errors, a new root per replacement
and the ordinary queue and probe contracts. Fragments stay local.

Keep at most one [previous layout](../../crates/browser/src/reader/resources/restore.rs)
per reader. Save the outgoing tree, computed values, image store, scene
and CSS width together only when the outgoing document moves into history
and had a positive layout width. Admit only the three known fixture keys
with matching compiled markup. The linked sheet, picture allowlist and
font metrics are fixed within this build. An image decode error excludes
that layout. The missing swatch has no matching bytes and retains its
usual fallback.

## Ownership and eviction

Move the slot to a direct cross-document Back or Forward job once.
Require the requested fixture key and bytes again before reuse. On a
miss, prepare normally. Do not clone or lend the slot to other readers.
Revoked jobs can lose a hit but can never refill the slot or commit on
a different ticket. Redirect hops, new visits and reloads bypass lookup.
Every successful commit evicts any remaining slot. This includes fragment
branches, which can remove Forward without replacing the document.
A reload displaces no history entry and stores nothing.

The slot carries a static key, no supplied fragment, draft, scroll,
focus, painter or profile state. The [Library check](076-history-removal.md)
still sees every retained key through current, Back or Forward. Clear
and removal preserve open readers under the existing rules. Dropping a
reader releases its slot. The [bounded queue](051-native-navigation.md)
still owns any revoked jobs until disposal. Private readers share no
state and cannot enter Reopen. No new input, service or storage path.

## Binding the new document

A completed scene has no DOM handles. On styled hits, walk both trees
together, checking node contents and child counts. Move style and picture
entries onto fresh node IDs. A mismatch discards the candidate. Transfer
the complete [image store](010-image-decoding.md) with those bindings
under single ownership. Never resolve an index against another store.
Plain fixtures have no maps to transfer.

Reuse geometry only at equal CSS width with the same fixture metrics.
Otherwise run [ordinary reflow](202-reader-width.md), including any
dependent cascade, and check width again after ticket validation at
delivery. Restore scroll from history and clamp against current geometry.

Keeping a layout per history entry would grow with browsing. One slot
still costs the prior DOM and scene, including up to 50,448 RGBA bytes
for the current color fixture. A styled hit also walks the tree and
updates hash maps. The [work checks](../verification/shell.md#reader-traversal)
measure avoided stages, leaving elapsed time and peak memory open.
