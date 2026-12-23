# 044 · Native Library for bundled pages

**Adopted 2026-12-21 · M2 · B01–B03, B10, D01, P01–P04 · Extends [024](024-offline-profile.md)**

## Authority and lifetime

Ordinary windows share one library. Resolve Application Support and use a
dedicated owner-only `local.browser-engine.rust` directory under it. The
signed app uses its container. The development executable uses its own
unsandboxed Application Support location. No path comes from a document,
argument or retired browser. Initial reads can create empty directories.
Rust checks directory ownership and permissions, controls the format and
validates every edit. Self-tests inject a fresh temporary directory. Private
windows receive no library reference, even if their caller supplies one.

Observe changes of committed reader address. Initial layout, reload of the
same address, reflow, failed loads, tab selection and unsubmitted text do
not create visits. Only exact undecorated bundled pages can be saved. The
sheet shows the full key and checks it again on confirmation. Names come
only from Rename. Disable system search recents and editor substitutions.

[ADR 223](223-bookmark-actions.md) adds keyboard opening of a sole
bookmark result and binds row actions to the active search.

## Choosing what survives

History and saving a window start off independently. Record history keeps
subsequent eligible address changes. Allow saving tabs enables a deliberate
replacement of the ordered list after review. Show at most 16 keys including
duplicates, refuse the whole save on an ineligible tab and keep the last
valid list. Open a selected key through the existing reader in a new tab.
An automatic save at quit could replace an unreviewed list with the start
page or the wrong window. Manual snapshots cost an extra action and omit
changes since the last save. No automatic crash recovery, tab geometry,
form state or AppKit restoration.

## Scheduling

The main actor owns the last acknowledged revision and a serial worker
runs the blocking client calls. A sheet cannot apply an old confirmation
to newer records. Keep at most one active search per sheet and repeat only
for the latest query. Collapse waiting visits by key in last-occurrence
order because history keeps only recency. Clear drops waiting visits and
follows an already dispatched successful write. Do not admit more visits
during a clear. A competing writer or uncertain sync invalidates queued
intents and requires a reload without replay. Quit waits for admitted edits.
This trades some responsiveness during competing edits for explicit
ownership and retains the local-volume assumptions of ADR 024.
