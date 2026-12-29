# 070 · Static response policy review

**Controlled M4 · 2026-12-22 · F02–F04, R01, N2–N3 · Reviewed `777a895`**

Keep public loading blocked. This review covers the [classifier](../../crates/resources/src/policy.rs)
and traces its inputs and consumers. The [broker tests](../../crates/resources/tests/broker/response_policy.rs)
use supplied bytes. The standards linked below were consulted on the review date.

[ADR 314](314-early-hints.md) later permits inert Link-only 103 blocks
for public page requests. This controlled review remains unchanged.

## Response decisions

- [Fetch statuses](https://fetch.spec.whatwg.org/#ok-status) include more
  successes than this reader supports. Only 200 delivers bytes. The five
  [redirect statuses](https://fetch.spec.whatwg.org/#http-redirect-fetch)
  retain the GET role and require a fresh same-origin plan. Keep the stricter
  five-hop limit. After complete framing, all 394 other codes in 200–599
  return only a status, even with Location or policy fields. No content,
  retry, authentication prompt or cache update follows. Informational
  responses and switches fail framing.
- Tighten [ADR 022](022-offline-broker.md). Previously a single Content-Type
  on a redirect escaped value checks, even if empty or combining two types.
  Use the same closed grammar on every supplied declaration before planning
  a hop. This rejects some valid redirect responses such as plain text.
  A sheet can still redirect via an HTML explanation. Matching the discarded
  body's type to the requested role would reject that case for no benefit.
  Require the final response to match the original role every time.
- [Fetch nosniff](https://fetch.spec.whatwg.org/#determine-nosniff) blocks
  non-CSS responses to style requests when set. Always require text/css.
  Scripts have no destination. Disallow ambiguous declarations and type
  inference. The [assembly check](../../crates/protocol/src/assembly.rs)
  compares image signatures before subtype information is lost and requires
  UTF-8 sheets. Decoders still own image validity and expansion limits.
- [HTML](https://html.spec.whatwg.org/multipage/parsing.html#determining-the-character-encoding)
  and [CSS](https://www.w3.org/TR/css-syntax-3/#input-byte-stream) give
  [byte order marks](https://encoding.spec.whatwg.org/#bom-sniff) precedence
  over a transport charset. Reject both UTF-16 marks on decoded text before
  release. The UTF-8 parser could otherwise misread policy markup. Leave
  HTML replacement decoding and image bytes alone. This two-byte check
  avoids adding a second document parser in the broker.
- Keep [ADR 041](041-inert-metadata.md) only while validated values are
  discarded. The [header parser](../../crates/resources/src/response/head.rs)
  preserves duplicate occurrences, normalizes names and restricts text to
  printable ASCII and tab. The classifier rejects repeats and unknown fields
  on both actionable paths. Even report-only CSP and unimplemented policy
  headers fail closed. No policy reports, cookies, validators, referrers or
  cache entries are generated. Reassess before retaining or forwarding fields.

## Subsequent work

Revisions 0.33 and 0.34 now [check the port](../progress.md#blocked-ports)
and [omit unverified stylesheets](../progress.md#integrity-metadata) before
lookup. The list below describes the reviewed snapshot. These changes
still require integrated admission checks.

## Remaining blockers

1. [Main fetch](https://fetch.spec.whatwg.org/#concept-main-fetch) checks
   [bad ports](https://fetch.spec.whatwg.org/#port-blocking) before dispatch.
   The [fixture handoff](../../crates/resources/src/lib.rs) allows only 443.
   At the reviewed revision the general [GET constructor](../../crates/resources/src/request.rs)
   only checks for an HTTPS port. Reject forbidden ports before any lookup
   and test admission independently of the fixture origin.
2. [CSP request](https://www.w3.org/TR/CSP3/#should-block-request) and
   [response checks](https://www.w3.org/TR/CSP3/#should-block-response)
   depend on the initiating policy. Header refusal alone cannot cover
   [meta policy](https://www.w3.org/TR/CSP3/#meta-element).
   [Discovery](../../crates/protocol/src/render/discover.rs) refuses parsed
   base and meta http-equiv elements before emitting names. Verify encoding
   declarations, parser recovery and zero dependent requests in the integrated
   path. At the reviewed revision [stylesheet selection](../../crates/engine/src/css/cascade.rs)
   ignores [link integrity](https://html.spec.whatwg.org/multipage/semantics.html#attr-link-integrity).
   Name-only discovery cannot enforce it. Refuse unsupported integrity
   requirements inside isolated discovery before scheduling.
3. [Mixed Content](https://www.w3.org/TR/mixed-content/#should-block-fetch)
   checks both requests and [responses](https://www.w3.org/TR/mixed-content/#should-block-response).
   The subset refuses HTTP outright, including image redirects. Each accepted
   URL comes from the same-origin HTTPS plan. Verify authenticated transport
   and final URL binding on every integrated hop. A synthetic pin proves
   neither peer identity nor isolation.
4. The [scheduler](../../crates/resources/src/broker/delivery.rs) retires
   failed documents and preserves the accepted base on a failed child.
   The [page driver](../../crates/protocol/src/document.rs) localizes matched
   404s only. Verify policy and media failures, cancellation during decoding,
   cache and log privacy, slot reuse and visible recovery across the full
   path. The [M4 gates](../gates.md#m4--static-browsing) remain open.

## Integrated document admission

Revision 0.35 adds a shared check to the isolated layout, discovery and
raster entry points. Require the supported UTF-8 subset, reject UTF-16
marks and reject unsupported parsed charset declarations, base elements
and meta http-equiv directives. Inspect the whole parsed tree before CSS
lookup, including hidden nodes and declarations after a link. Rechecking
at each entry costs a tree walk. It avoids trusting that a caller always
ran the correct scan on the same bytes.

This conservative policy can reject a document that a full HTML encoding
algorithm would display. It covers the engine's parsed tree only. It
does not implement encoding sniffing, CSP evaluation, integrity digests
or general Fetch behavior. The [process checks](../../crates/protocol/examples/isolated-check/policy.rs)
use only the synthetic broker and local interpreter.
