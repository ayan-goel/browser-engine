# 153 · Document and response self-audit

**2026-12-22 · M4 · A03, B06–B09, F01–F04, N01–N02, P01, S02–S04 · Partial**

This [personal review](149-personal-audit.md) starts at the HTTP decoder
and ends at the session's commit. The input is a synthetic response for
an already selected request. The assets at risk are the next request,
the remaining document budget, the visible origin, frame and history,
and the lifetime of private bytes at the shell boundary.

Reviewed base `6b17fe6c9ea629097b3e7848ea93bbed277cd386`. The corrected
`crates` Git tree is `b364d7ad7d2fa7d6855b3bc342aef1b8a699151e`.
The workspace manifest, fixture files, dependency versions and lock
are unchanged. The SHA-256 of Cargo.lock is
`5ee29f1122f90da7b013a822d571c4f2b13f024520666920b38a9a500bf5cd0a`.
The [replay](../verification/network.md#document-and-response-self-audit)
and [results](../progress.md#document-and-response-self-audit) identify
the exact test selection. No new network caller or entitlement.

## Findings at the session boundary

1. **Current broker receipt, fixed locally.** The [C adapter](../../crates/session/src/ffi/input/receipt.rs)
   checked the mask but accepted inconsistent failures. A policy refusal
   with body bytes and an HTTP failure with code zero both allowed
   discovery to continue.
   A PNG reply to a sheet fetch became an omission. A fragment on the
   final sheet URL passed through to the next scan. A sheet could be
   copied up to the packet limit before the manifest rejected its size.
   The [Swift caller](../../crates/platform-macos/Broker/Channel.swift)
   already checks role, lengths and failure fields. The
   [broker reader](../../crates/broker/src/ipc/reply.rs) checks the canonical
   URL. These are independent entry points into a trusted caller contract.
   The tests demonstrate faulty acceptance at the Rust boundary only.

   Derive the expected role from the same [live operation](../../crates/session/src/load.rs)
   that admits the receipt. Check status, media, mask and length before
   parsing or copying. Compare the URL bytes with the canonical document
   key before copying the body. Reject a fragment again in
   [gathering](../../crates/session/src/gather.rs) for direct typed events.
   An inconsistent receipt now fails the load as service loss. Preserve
   the existing too-large result for an oversized HTML success. A valid
   local refusal or wrong image signature still omits one resource.
   This keeps a malformed service message distinct from rejected site
   content. Rechecking costs comparisons and requires keeping the C
   contract aligned with Swift. Trusting the outer checks alone left
   other callers able to advance discovery on an impossible result.

2. **Retired renderer reply, fixed locally.** The [renderer entry](../../crates/session/src/ffi/input.rs)
   returned success for a stale ticket even while Fetch was queued.
   With an empty queue a stale callback left the last scan packet
   available through `session_copy` after accepting the event. This did
   not publish a stale frame. It extended the copy lifetime in the
   calling session. Route both services through [one queue check](../../crates/session/src/ffi/mod.rs).
   Busy preserves the last output. After draining, even an accepted
   stale event releases it before the ticket check. No reply bytes are
   needed on either refusal. Repeating the order separately would allow
   the paths to drift again.

The [ABI regressions](../../crates/session/tests/broker_freshness/receipts.rs)
use valid, disjoint ranges and an exclusive session owner. The allocator
observes only synchronous Rust calls on the test thread. Zero allocations
alone cannot show absence of reads. Source inspection places the borrow
after ticket admission. Nonnull pointers still require readable storage
for the full call. Releasing the copy does not erase allocator memory.

## Trace and decisions

**Response and scheduling · partial.** [Framing](../../crates/resources/src/response/mod.rs)
finishes the declared message and content coding before classification.
[Payload accounting](../../crates/resources/src/response/coding.rs) caps
encoded bytes at 8 MiB. [Decoded charges](../../crates/resources/src/response/budget.rs)
apply before buffering, up to 16 MiB per resource and 64 MiB per document.
Only a complete 200 with matching media yields content. Keep the
[controlled policy](070-static-response-review.md) separate from the
[wire 3 classifier](../../crates/resources/src/policy/public.rs). The latter
discards cookie, preload and reporting fields. Unknown non-X fields,
ambiguous types and unsupported required metadata refuse actionable
responses. The [redirect controls](../../crates/resources/tests/public_policy.rs)
left no pending dispatch after four malformed redirects. Their bodies,
a valid redirect and a cancelled prefix stayed charged. The late suffix
and finish were stale. A fresh sheet succeeded and images stayed blocked.

[Enqueue](../../crates/resources/src/broker/mod.rs) needs the accepted
base, a same-origin plan and the final document's policy before scheduling.
[Delivery](../../crates/resources/src/broker/delivery.rs) binds pushes and
completion to a hop. An allowed redirect requeues the same logical
request with a fresh pin and the original total deadline. CSP drops path
matching after a redirect, while role and origin stay fixed. Only final
HTML installs demands. [Scheduling](../../crates/resources/src/broker/scheduling.rs)
prefers documents over sheets over images among eligible requests.
The [capacity cases](../../crates/resources/tests/broker/scheduling.rs)
fill 16 slots across two origins, check the shared eight-slot ceiling
and recover slots on cancellation. The [time cases](../../crates/resources/tests/broker/timing.rs)
advance an injected clock across the 10 s header and 30 s total limits.
The pure scheduler needs clock advances from its driver. The session
serializes fetches. A synthetic pin exercises no actual resolver or peer.

**Discovery and raster · partial.** [Document admission](../../crates/protocol/src/render.rs)
checks the parsed tree before each pass. A late base, hidden unsupported
charset or meta http-equiv after an eligible link stopped the first scan
before any fetch. A fresh read committed. This relies on what the engine
parsed. It does not prove full HTML recovery or encoding detection.

In the [joined test](../../crates/session/tests/broker_freshness/pipeline.rs),
the session followed a broker-supplied final base with a query. Two final
CSP fields set mask 3. The [first scan](../../crates/protocol/src/render/discover.rs)
skipped an integrity-bearing link. The second used the redirected sheet
to suppress a hidden image while ignoring blocked inline declarations.
Names are local paths, without query syntax, and visibility is based on
display, not intersection with the viewport. The broker refused the first discovered
image before dispatch. A GIF labeled PNG failed [manifest admission](../../crates/protocol/src/assembly/manifest.rs).
The correct GIF appeared once alongside the exact stylesheet. Only the
final raster committed the expected green pixel and address. Literal
GETs, names, bytes, mask and pixel are the controls. The image is the
existing [pattern GIF](../../tests/fixtures/pattern.gif). Both scans and paint
share the same parser and cascade. The test translates receipts itself,
without the production pipe, Swift service or guest.

[Packet tests](../../crates/protocol/tests/page_budget.rs) count omitted
names toward the combined 64 and include the v4 prefix and record
overhead in 1 MiB. An excess record rolled back and remained outstanding
until omission. This differs from the broker's delivered-body budget.
The [raster](../../crates/protocol/src/render/raster.rs) and second scan
charge repeated linked sheet uses against 64 KiB. The native raster
does not run [guest expansion admission](../../crates/protocol/src/render/raster/admission.rs).
Its unit controls cover work and cumulative pixels separately. Repeat
with actual guest fuel, host copies, peak memory and interrupted decode.

**History and recovery · partial.** [Commit](../../crates/session/src/tab/replies.rs)
publishes the final address, title and first frame together. A failed
replacement cancels once and retains the prior page. Only an explicit
eligible retry reuses its movement. [Traversal](../../crates/session/src/history.rs)
excludes query-bearing entries, including empty and redirected queries.
The active address and an eligible retry can retain a query in memory.
Pending and failure labels omit it. Close drops both stacks and the
offer. [Navigation tests](../../crates/session/tests/navigation.rs) cover
Back, Forward, Stop, replacement, reload and close. No profile, persistent
HTTP cache or logging destination participates in the portable session.
Recheck shell diagnostics, persistence, sender identity, actual Stop and
cleanup on the [intended signed path](096-signed-pages.md).

The [public certificate veto](135-status-veto.md) remains in force.
No TLS, OS isolation, signed composition, permissions, browser workflow or
distribution conclusion follows. Keep M4 blocked and repeat these checks
on changes to either service, the guest, receipt contract or session.
