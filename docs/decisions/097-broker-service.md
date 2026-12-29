# 097 · The broker service the app will ship

**Controlled component, offline · 2026-12-22 · M4 · A03, F01–F04, N01–N05, S01–S03**

[ADR 093](093-live-broker.md#what-activation-still-needs) lists what stands
between the network child and a public read. This record covers items 3 to 6:
the parent side of the pipe, page sizes, response headers and a production
Broker.xpc. The service launches a synthetic child. Activation then changes
the child and adds one entitlement, and nothing else. No gate opens here.

## Wire 3

The [contract](../../crates/broker/src/ipc/contract.rs) names two sets of
rules. Wire 2 keeps the fixture origin, 5 s and its original codes, so every
study still tests what it recorded. Wire 3 is the app's. Both ends fix the
contract at launch and refuse the other version. A flag inside a message was
rejected, since a confused peer could then choose the weaker rule.

- **Destination.** The host, the child and the reply reader call one function
  in `resources`. It admits a named HTTPS origin. After the document, only
  that origin is valid, including in a final URL. Queries pass. Fragments
  stay with the app.
- **Time.** One exchange may take 35 s at the parent. The child ends a fetch
  after 10 s without headers or 30 s in total ([S03](../../SPEC.md#security)).
  The other 5 s are the studies' allowance for launch and transfer. A shorter
  limit would kill the child before it could say why. The caller's absolute
  deadline still governs and can only shorten this.
- **DNS.** A name with no address has its own code, valid only for a document.
  A failed lookup for a sheet or image is a transport failure. The page can go
  on without that part, and the session treats only local codes that way.

## Page weight

[`resources::page`](../../crates/resources/src/lib.rs) holds the numbers that
the pipe and the renderer's packet share. Allow 64 KiB of HTML, 64 KiB per
stylesheet and 1 MiB for all delivered bodies. A [test](../../crates/protocol/tests/page_budget.rs)
compares the document ceiling with PageRequest and probes the sheet and
packet ceilings. Revision 0.67 follows the [measured v4 limit](../../benchmarks/page-cost.md).
The original 16 KiB limit still applies to the older studies. The [S03 body ceilings](../../SPEC.md#security) still apply
first, inside the child.

A sheet or image that is too heavy is left out and the page goes on. On wire 2
the same event ends the document, so one large photo would cost the whole
page. The child refuses the body before it crosses the pipe and charges
nothing to the page total. The same code covers one resource above the HTTP
ceilings, because its connection is already closed and the document is intact.
An exhausted document budget still ends the load. A child that sends more than
the ceiling has broken the contract, and the host retires it.

## Capacity

A load above the ceilings of 16 children, or eight for one origin, waits
inside its own deadline. The studies refuse at once, which suits a test. A
person who opens ten pages of one site asked for all ten.

## Static response policy

Wire 2 keeps [ADR 041](041-inert-metadata.md) and the [reviewed checks](070-static-response-review.md).
On wire 3 use a [separate classifier](../../crates/resources/src/policy/public.rs).
Keep strict HTTP framing, redirect type checks, one Location, exact final
type and UTF-8 restrictions. Never infer a type. Refuse ambiguous types,
partial content, Refresh, anything except a single inline disposition,
and unreviewed non-X fields. Only 200 yields a representation. Ignore no
field that could change the meaning or framing of an accepted body.

| Fields discarded after framing | Why that is safe for this subset |
| --- | --- |
| Strict-Transport-Security | [RFC 6797 §8](https://www.rfc-editor.org/rfc/rfc6797#section-8) requires upgrading insecure loads and no TLS bypass. Every destination already requires HTTPS and a valid certificate. No insecure retry or HSTS database. |
| Set-Cookie, including repeats | [RFC 6265 §5.2](https://www.rfc-editor.org/rfc/rfc6265#section-5.2) allows refusing cookies. Neither retain nor echo them, including on redirects. |
| Referrer-Policy, Permissions-Policy, X-Frame-Options | No [referrer](https://www.w3.org/TR/referrer-policy/), [controlled feature](https://www.w3.org/TR/permissions-policy-1/) or [framed navigation](https://html.spec.whatwg.org/multipage/browsers.html#the-x-frame-options-header). |
| Cross-Origin-Resource-Policy, Cross-Origin-Embedder-Policy, Cross-Origin-Opener-Policy, CORS grants | [Fetch](https://fetch.spec.whatwg.org/#cross-origin-resource-policy-check) sees only same-origin subresources, even across redirects. No [opener or embedded contexts](https://html.spec.whatwg.org/multipage/browsers.html#cross-origin-opener-policies). Refuse opaque sandbox documents because they would invalidate this argument. |
| Alt-Svc, Link | Never use [alternative services](https://www.rfc-editor.org/rfc/rfc7838) or follow [links](https://www.rfc-editor.org/rfc/rfc8288) from fields. Preload creates no work. |
| NEL, Report-To, Reporting-Endpoints, report-only policies, Server-Timing | No [reporting](https://www.w3.org/TR/reporting-1/), [network error logging](https://www.w3.org/TR/network-error-logging/) or [script timing interface](https://www.w3.org/TR/server-timing/). |
| Vary, Age, validators, dates, cache controls, Via, Server, Accept-Ranges, Content-Language | No [cache](https://www.rfc-editor.org/rfc/rfc9111), proxy, ranges, conditional requests, language negotiation or forwarding. |
| Cache-Status, CDN-Cache-Control, Cloudflare-CDN-Cache-Control, CF-Ray, CF-Cache-Status | The reader has no shared cache, forwarding or request tracing. Discard [cache diagnostics](https://www.rfc-editor.org/rfc/rfc9211), [CDN directives](https://www.rfc-editor.org/rfc/rfc9213) and [Cloudflare fields](https://developers.cloudflare.com/fundamentals/reference/http-headers/#response-headers). No prefix exception. |
| Unknown X- fields | [HTTP §5.1](https://www.rfc-editor.org/rfc/rfc9110#section-5.1) tells recipients to ignore unrecognized fields. The prefix conveys no authority. Handle X-Content-Type-Options before this rule and require nosniff if present. Retain a closed list elsewhere to flag missing policies for review. |

Revisit these exclusions before introducing a new request mode, opener,
storage, scripts, permissions or reporting. No field text crosses the pipe.
An [Integrity-Policy](https://www.w3.org/TR/sri-2/) blocks every linked
sheet, even for a narrower policy, because this loader verifies no digest.

### CSP

Apply [CSP 3](https://www.w3.org/TR/CSP3/#parse-serialized-policy) to the
final document. Intersect repeated and comma-separated policies. Within each,
use the first occurrence, including empty lists. Apply style-src-elem or
style-src-attr before style-src, and img-src for images. Fall back to
default-src. Check [each request](https://www.w3.org/TR/CSP3/#should-block-request)
before lookup, including redirects, where CSP drops the path constraint.
The response URL is the exact dispatched URL. Accept only matching self,
wildcard, scheme or host sources with simple paths. Unknown expressions
contribute nothing. No base override, script, frame, form or mixed-content
upgrade can grant another destination.

Encode the two inline refusals as a mask, bit 0 for elements, bit 1 for
attributes. Wire 3 document success uses low tag 21 plus that mask, rejecting
the old tag 4 so a missing policy cannot silently become unrestricted.
Only an applicable unsafe-inline without nonce or hash can exempt a
restriction. Passing nonces to the guest was considered. It cannot prove
[nonceability](https://www.w3.org/TR/CSP3/#is-element-nonceable) from this
DOM or verify source hashes, so suppress those styles. This sacrifices
some formatting. Meta http-equiv remains refused before discovery and raster.
Do not enable any public input until every renderer request carries and
enforces the same mask, including redraws.

## Packaged service

Use one [XPC service](../../crates/platform-macos/Broker/Service/BrokerService.swift)
per app with one pinned caller. A second connection cannot acquire an
existing document. Send opens in increasing document order across windows.
The service accepts at most 32 document owners, including queued work and
releases. This permits one waiting group beside 16 slots without permitting
an unlimited queue. A document holds at most one call and one cancellation.
A new generation on that tab follows checked release on its serial queue.
Different tabs use independent queues and one process-wide Rust pool. A
single serial service would allow a stalled image to block another tab.
Separate services would lose global admission. One active exchange per child
is stricter than eight per document. Retain the eight-per-origin limit too.

The host issues a monotonic deadline at most 35 seconds ahead and keeps
the only writer of the cancellation pipe. [Lease polling](090-broker-lease.md)
covers launch admission, slot waits and both directions of child I/O. Pass
one read-only pipe per payload, check lengths and require exact EOF.
Each sender retains at most 16 writers. Closing the lease interrupts work
without queuing behind the exchange. A Stop retires the local callback
first. Its empty failure is **not** evidence of cleanup. Only the separate
release reply acknowledges a checked close. It has its own five-second
deadline and cannot extend response acceptance. Expiry suppresses a reply
even if buffered. An idle document still needs explicit release. The
caller should release after the last fetch so committed tabs need no slot.

The [five-role review](109-isolation-matrix.md) found that checking only
the final callback allowed an already retired call to read a full reply.
Each [call](../../crates/platform-macos/Broker/Receipt.swift) now admits one
reader while still pending. The serial owner retires it before removing
it. The reader checks liveness before pipe configuration, allocation,
each read and constructing a receipt. This adds short lock operations
but keeps pipe waits off the owner queue. A Stop can race an already
admitted nonblocking read. Retain the separate final object identity
check and deadline before publishing anything.

On caller loss, close all remaining owners on their queues. The service
records cleanup failure separately and refuses replacements on a failed
close. An OS failure can still prevent reap under [ADR 087](087-broker-stop.md).
Observing a child gone after caller exit does not reveal its exit status.

The service requires the signed host identifier and build UUID. The host
pins the service identifier and CDHash separately from Launcher. The
service checks its fixed child identifier and CDHash before opening each
document. Only App Sandbox and child inheritance are present. Keep the
unchanged-bundle assumption of [ADR 086](086-production-launch.md). Ad hoc
signatures prove no publisher and a path check is not atomic with spawn.
The default build has no access checks or progress interface. Only the
separate test option substitutes the denial companion and enables notices.
See [the signed run](../verification/network.md#packaged-broker). No live
authority, shell composition or distribution is part of this component.

[ADR 272](272-inline-script-policy.md) records the later public script approval. The static path and existing process grants remain unchanged.
