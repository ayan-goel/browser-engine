# 051 · Native fixture replacement

**M2 · B2, B5, A01–A02, N01–N02 · Extends [046](046-reader-navigation.md)**

## Ownership

The main actor keeps input, the current reader, frame borrows, history and
presentation. The [bridge](../../crates/browser/src/bridge/navigation.rs)
hands out one opaque job per replacement. Its Rust load owns the ticket,
compiled inputs and a weak cancellation check. A detached task builds a
fresh painter, prepares the document with the same metrics and returns
ownership before delivery. Swift frees even an unstarted or obsolete job.
Passing the session to a worker would require synchronizing every scroll,
resize and close against preparation.

The reader checks tab, generation and hop before accepting success or
failure. A retired job publishes nothing, including no new frame generation.
A matching failure leaves the old painter, scene and history in place.
Successful delivery replaces the painter with the document, discarding
cached text. If the width changed, the owner lays out again with prepared
assets. Same-document moves need neither a worker nor a new document.
A same-address reload still invalidates earlier input on commit.

## Scheduling and closure

The [queue](../../crates/platform-macos/ReaderQueue.swift) serves all app
windows. Allow two jobs through delivery so one delayed result can coexist
with its replacement. Retain only the newest waiting job per tab and at
most 16 waiting jobs overall, enough for one full saved fixture window.
This is a bound on scheduling, independent of the number of open tabs.
Refuse additional work on its own ticket. An unbounded task per event
could retain obsolete scenes. The bound can delay further work when both
slots are busy. Stop revokes delivery immediately, without waiting for a
running parse or forcibly interrupting it.

The queue references pages weakly. Explicitly stop before removing a tab
or clearing a window. Relying on deallocation would allow a result to reach
a retained reader after reopening. A background delivery can update its own
tab and eligible visit, without changing the selected page or field editor.

This is in-process preparation of trusted fixtures only. Initial home
construction, viewport reflow and bitmap replay remain on the main thread.
This does not establish process containment, preemption, real crash recovery
or permission to handle external bytes.
