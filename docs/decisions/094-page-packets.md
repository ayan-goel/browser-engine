# 094 · Accept any bounded page packet

**In progress · 2026-12-22 · M4 · A03, R08–R09, N01–N02, S01–S03**

The [packaged launcher](083-packaged-renderer.md) could replay three sealed
packets and nothing else. [ADR 092](092-page-path.md) needs it to render a
page nobody has seen before. This record replaces byte comparison with
structural checks at both ends and adds a wire version for real pages. The
[contract](../contracts/isolation.md#page-packets-v4) lists the exact fields
and signatures. No socket, entitlement or public route is added.

## Wire version 4

Keep v1–v3 and their 16 KiB documents unchanged. The studies still use them.
Version 4 carries both scans and the raster for one document. It differs in
its window, length and policy fields. The HTML length is 32 bits wide
with its own ceiling. The raster names a vertical offset. The reply reports the whole content height.

A tall page is a series of frames. Each frame is the same document-space
painting seen through a different window. The painter computes every edge
and baseline at its document position and subtracts the integer offset
only from the final pixel row. Subtracting first, as a scroll does, rounds
at a different magnitude in each frame and could move a half-pixel edge
between neighbors. Hit regions round in document space for the same reason.

An offset past the end is valid and returns a white frame with the true
height, so a shell that resized a page can clamp instead of guessing.

Inert regions exist only to block a link beneath them. Version 4 drops an
inert region that overlaps no earlier link. A dense code listing would
otherwise spend the 1,024 regions on text that cannot be clicked.

## Launcher admission

[ADR 099](099-page-launcher.md) implements this in a separate offline build.
The [sealed package](083-packaged-renderer.md) remains a regression control.

The call carries tab, document, operation, mode, request length, a request
pipe, one absolute deadline and the caller pipe. The launcher reads at most
the declared length, requires EOF and compares magic, version, role, all
three identifiers and the payload length with the call. Only then does it
verify the tool and spawn. It never looks at the payload.

Operation numbers come from one counter for the life of the connection and
must rise on every call. That alone prevents replay, so the launcher needs
no table of documents. A document number may return after a newer one, since
scrolling an older tab renders its page again. Per-document counters were
rejected because the launcher would need to remember each open document.

A receipt states what happened to the child. Any receipt that confirms the
reap leaves the service ready for the next explicit call, however many
stops or failures came before. An unconfirmed child ends the service.

## Inline restrictions

Each v4 request carries a mandatory two-bit mask in a byte supplied by
the trusted caller. Apply it when collecting embedded sheets and when
selecting style attributes, before parsing either. Keeping the DOM intact
preserves hidden nodes, selector matches and link order. Stripping text in
the app would require parsing untrusted markup there. Interpret the bits
on every pass because a direct raster has no evidence of a prior scan.
This costs one byte per request. There is no optional suffix or fallback
to an older v4 layout. Upgrade both peers together. Refuse meta http-equiv
even when both bits are set. Linked resources still need broker approval.

## App ownership

The [native ABI](../../crates/protocol/src/page_abi.rs) borrows a bounded
packet for one call. The Rust reader validates the entire frame or name list.
Only a success publishes a C view. A single owner holds the decoded pixels
and NUL-terminated copies of strings. This costs one bounded pixel copy
but avoids tying image lifetime to a Swift byte buffer or interpreting
wire data in Swift. Releasing the owner never reads mutable length fields
from the caller. The optional feature keeps these symbols out of the guest
and the default reader. The shell still owns stale delivery and sender checks.

## Renderer capacity

Admit up to 64 KiB of v4 HTML in the 1 MiB packet. The
[measurements](../../benchmarks/page-cost.md) include stylesheet and
image discovery, initial paint and a later maximum-size frame. The
128 KiB first frame alone would have hidden fuel exhaustion when scrolling.
A larger fuel grant, native retry or retained renderer would change the
isolation contract. Keep all three out of this path. The original broker and earlier
renderer versions keep their 16 KiB ceilings. [Broker wire 3](097-broker-service.md)
uses the measured 64 KiB limit as of revision 0.67.

Index each selector arm by one required subject name, then restore source
order and recheck full selectors. Deduplicate repeated class names before
expanding matching buckets. Use ASCII delimiter scans only where a byte
cannot split UTF-8. Keep the existing line breaker. A second paragraph
algorithm and a new node hasher would enlarge the behavior and API changes
without being needed for the measured cap.

The painter reuses printable advances and kerning, and caches glyph spans
by face, size and glyph before positioning. This trades bounded storage
for fewer outline decodes. Keep the existing mask limits separate.
Charge a cache hit as a fresh decode, then charge sample writes at the
actual placement. An eviction drops all cached entries, though the
current run can retain its own references until painting ends. Opaque
rows copy in order. [ADR 071](071-paint-checkpoint.md) records the new
fuel calibration for the same two partial-fill observations.

Only the single-threaded, import-free guest uses the small-block allocator.
Its 32 classes are multiples of 16 bytes up to 512. Larger or more aligned
allocations go directly to System. The free lists reuse released storage,
and unused chunk tails and freed blocks still cost linear memory until
the instance ends. Reject an atomic build. No cross-request heap survives.
The host retains the same memory and fuel enforcement even for the study.
