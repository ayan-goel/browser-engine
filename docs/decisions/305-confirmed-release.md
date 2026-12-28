# 305 · Require a positive broker release before drawing

**2026-12-28 · M4 · A03, S02–S03, N01–N02, V01**

The [page driver](096-signed-pages.md#sequencing) checks the result
of the broker's release before asking for pixels. The asynchronous
[window integration](244-live-path-app.md) waited for the reply but
discarded its outcome. Closing the broker after a failed release
prevents further fetches. It cannot stop a render already queued.

## Decision

Create one receipt for each admitted document. Bind it to the tab.
The [broker client](../../crates/platform-macos/Broker/Client.swift)
serializes completion and takes a release out of its table before
calling back. Only that callback can publish a positive result. It
writes once before leaving the dispatch group. Every reader waits
successfully before reading the result. No group is reused.

The [painting queue](../../crates/platform-macos/LivePath/LiveHub.swift)
still processes operations in their original order. Scans discover
resources while the broker is active. Before each raster, require a
matching receipt with a clean outcome. Refuse a missing or wrong-tab
receipt, negative reply or wait exceeding the five-second cleanup
budget. Report service unavailability through the existing session
ticket. This cannot trigger the renderer's lower-density fallback.
An unconfirmed broker reply still invalidates the client.

Keep the receipt through scroll, resize and additional bands without
holding a broker slot. A pending document and the displayed one can
coexist. Cancellation drops the receipt from the lookup table and
stops any queued lease. A queued operation retains its own receipt
until it exits. The session discards obsolete replies.

Treating a missing record as success would conflate a later repaint
with missing confirmation. Starting each render from its own completion
could reorder operations across tabs. The cost of the retained result
is one small object per active document. No addresses or pixels are
stored in it.

See [the signed regression](../verification/shell.md#trial-app-checks)
and [results](../progress.md#confirmed-broker-release). No new grant,
automatic retry or change to the [trial stop](../trial-day.md#stop-here-today).
