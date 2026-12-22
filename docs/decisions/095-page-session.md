# 095 · One state machine per tab

**Offline · 2026-12-22 · M4 · A01–A03, B06–B09, F02–F03, N01–N05, S01–S03**

[ADR 092](092-page-path.md) places the order of work between an address and
a page in a pure Rust crate. This record fixes the behavior of that crate,
[`session`](../../crates/session/src/lib.rs). It performs no I/O, reads no
clock and starts no thread. The ordinary reader does not link it.

## Identity

A document number comes from one counter shared by every tab in the process.
It is drawn when a load opens and never issued again. Broker operations count
from one within a document because each document has its own broker child.

Renderer operations come from a counter that belongs to the launcher
connection. Page packets v4 (ADR 094)
require a rising number on every call and allow an older document to return,
because scrolling an old tab renders its page again. A tab holds a handle to
that counter and draws a number as it emits the call. The shell must therefore
issue renderer calls from all tabs in the order they were emitted. Assigning
numbers at dispatch would allow priorities between tabs. It would also need
another round trip before a reply could be matched. A gap left by a cancelled
call is harmless.

At most two documents are live in a tab: the committed page and one load.
Each has at most one call running. Late, repeated and unknown replies do
nothing.

## Query history

The [isolation review](109-isolation-matrix.md) identified a discrepancy
between F02 and tab traversal. Keep the exact active address for display,
relative links and Reload. When leaving that document, never transfer a
query-bearing entry into either traversal stack. This includes an empty
query and one introduced by the final redirect. Use the request target
to avoid mistaking a question mark in a fragment or an encoded path for
a query. Clear the active address and both stacks on Close.

Skipping the entry means Back and Forward can pass over a page the person
visited. It avoids replaying sensitive data and avoids turning a redacted
path into a request to a different resource. A successful branch still
clears the old future. Failures and Stop leave the visible page intact.
The one-use Retry described below stays separate from traversal.
The session still writes no visits or restore data.

## Ending a document

*Cancel* is the only release signal. Every opened document gets exactly one,
on stop, replacement, close, failure or when a new page commits over it.
It is emitted whether or not a call is running, so the shell never has to
know. A replacement cancels before it opens. A commit is emitted before the
old page is cancelled, so its pixels can stay up until the new ones exist.
The service clients still enforce their own admission after a stop.

A refused address or link also replaces a pending load. An unavailable Back
or Forward does not.

## Failure

Ten reasons describe what a person can act on. They carry no page or peer
text. The label shows an origin and path without the query or fragment, and
is empty for text that never parsed.

| Reason | Retry offered |
| --- | --- |
| DNS, connection, HTTP status, timeout, renderer, service unavailable | Yes |
| Address, certificate, unsupported content, too large | No |

*Service unavailable* is an addition to the nine reasons in the plan. It
covers a lost service or one that broke its contract, which none of the
others describe truthfully.

A retry number is the failed document's number and works once. It repeats the
original history movement, as in [ADR 078](078-manual-retry.md). Unlike the
fixture reader, scrolling keeps the offer, since reading the preserved page
is not a decision about the failed one. A query is kept in memory for the
repeat but not shown. Every request is a GET. Nothing retries by itself.

A failed sheet or image is left out only when the broker still holds the
document. A timeout, limit or protocol error has already retired the broker
child, so the load fails.

## Bands

A page is painted in bands as wide and tall as the viewport, on a fixed grid
from the top. A view touches at most two. One raster runs at a time and the
next is chosen from the view when it ends, so fast scrolling costs one
obsolete raster. A band that no longer covers the view is released. After a
resize the old frames stay until the first new one, which avoids a flash at
the cost of up to two extra frames of memory. A load whose window changes
paints again before it commits. Offsets from the exact scroll position were
rejected because every small scroll would need a new child.

The first content height reported at a size is final. A renderer that keeps
changing it is treated as failed, which bounds the work a page can demand.
A failed band keeps the page and stops all painting until reload. This gives
up on bands that might have worked and prevents a crash on every scroll.

## Interface

The [C header](../../crates/session/session.h) takes one event, then hands
out effects until none remain. A new event is refused while effects wait.
This bounds the queue without dropping one. Copies have a fixed ceiling
and are never written in part. An unreadable reply fails the
current operation it names, since ignoring it would strand the load.
[ADR 111](111-broker-freshness.md) checks for queued effects and matches
the broker call before reading its buffers.

The first [wire adapter](../../crates/session/src/wire.rs) used v2 and v3.
Those carried no offset, extent or title, so a page was exactly one band
tall. [ADR 101](101-session-v4.md) replaces that adapter with v4 and
requires a style mask on the broker receipt.

## Limits of this record

- Discovery reads at most 64 names. A page with more is refused as too large.
- The v2 broker reports DNS trouble as a protocol error. Only the
  [wire 3 broker](097-broker-service.md#wire-3) can distinguish it.
- Replies carry no anchor positions. Following a fragment changes the
  address and history without moving the view.
- Reopening a closed tab and saving history are not part of the session.
