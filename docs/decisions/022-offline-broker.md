# 022 · Offline static resource broker

**Adopted 2026-12-21 · M4 preparation · F01–F04, N01–N05, S03**

## Narrow static response contract

Build on [ADR 016](016-resource-boundary.md). The HTTP parser still accepts
arbitrary syntactically valid fields and preserves wire order. Keep static
policy separate so a framed message alone never becomes a usable document.
Classify only on finish to prevent surplus data or framing errors from
triggering another request. Buffering the entire hop delays rejection.

[ADR 041](041-inert-metadata.md) extends the original field list below for
controlled 200 responses only. [ADR 070](070-static-response-review.md)
subsequently tightened redirect media declarations and text encoding checks.

Admit only the framing fields the parser checks, optional Connection close,
optional X-Content-Type-Options nosniff, Content-Type and a redirect-only
Location. Reject repeats and all other fields, even on a redirect. This
deliberately excludes ordinary server headers as well as unsupported
restrictions, cookies and downloads. A denylist could miss a required
policy. No response fields reach a cache, profile or document consumer.

Accept only the [specified types and statuses](../../SPEC.md#networking).
Allow one optional UTF-8 charset parameter on text, quoted or unquoted.
Never infer a media type from a filename. An image declaration still needs
the decoder's own validation and pixel limits. Discard redirect bodies,
use the same GET kind and resolve against the current hop. The fresh plan
has no peer. Other statuses are terminal and never trigger fallback.

This controlled subset does not implement general Fetch, HTML policy
metadata or CSP. Live content remains gated on those reviews, isolation,
verified transport and the other [M4 prerequisites](../../SPEC.md#milestones).

## Scheduling and lifetime

Use one shared, single-owner broker for all documents in a controlled run.
Separate dispatch from pinning to count stalled peer selection against
the same slot and header deadline as a stalled response. Supply monotonic
elapsed time, complete answer sets and wire bytes from the trusted driver.
A threaded transport would add real authority and nondeterministic races.
Manual ticks allow exact boundary checks but require the driver to keep
ticking during stalls. There is no live transport mode.

Use opaque process-wide, non-wrapping request serials. The root request
also names the document generation. Pair the request with the GET hop
number for every transport event. This costs an atomic allocation per
request but prevents accidental reuse even across broker instances.
In-process identities do not authenticate an IPC sender. Never persist
them or accept caller labels as proof of authority across a process boundary.

Dispatch in [priority order](../../SPEC.md#networking) with a bounded scan.
The origin ceiling lets one same-origin document fill its eight slots
but limits all tabs at that site to half the global slots. Bounding
unfinished work to 256 allows sixteen full dispatch batches. The 64
context limit also bounds idle base URLs. These are initial offline
choices. A linear scan avoids synchronizing separate queues and counters
at the cost of extra comparisons. Under continued higher-priority work
a pending image may reach its total deadline.

Retain only the final accepted document GET and cumulative HTTP byte count.
Release the slot on every terminal result or redirect. A redirect joins the
tail of its priority class and retains the total deadline. A failed document
never unlocked children, so discard its context. A failed child cannot
invalidate the accepted document. Dropping broker work invalidates its
tickets but cannot recall bytes already handed to a trusted driver.
The shell must recheck identity before committing prepared content, and
a future transport must also stop its underlying work on cancellation.
