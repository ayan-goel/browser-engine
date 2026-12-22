# 041 · Inert response metadata

**Adopted for controlled M4 N2–N3 · 2026-12-21 · F02–F04, S03**

This extends only the successful response field list in
[ADR 022](022-offline-broker.md). Ordinary static documentation can carry
timestamps and cache directives even when the client stores nothing.
Rejecting all such responses prevents representative offline fixtures.
Ignoring arbitrary extensions risks missing required restrictions. Keep
an explicit grammar and accept the resulting compatibility gaps.

## Accepted values

Apply the [static response limits](../../SPEC.md#networking) after complete
framing. The decoder already requires ASCII, strips outer spaces and tabs
and normalizes field names. Reject duplicates before combining anything.
These are deliberately narrow subsets of [HTTP semantics](https://www.rfc-editor.org/rfc/rfc9110),
[caching](https://www.rfc-editor.org/rfc/rfc9111) and
[Referrer Policy](https://www.w3.org/TR/referrer-policy/).

- Date, Last-Modified and Expires require IMF-fixdate with exact spacing,
  case and GMT. Check Gregorian date and weekday, years 0001–9999,
  hours 00–23 and minutes and seconds 00–59. No legacy dates or leap
  seconds. Never infer freshness or compare dates with a system clock.
- Age and max-age admit 1–10 decimal digits up to 2,147,483,647.
  This avoids overflow recovery or unbounded padding.
- Cache-Control accepts no-store alone or a comma-separated list of
  unique public, private, no-cache, must-revalidate, immutable and
  max-age=N directives. Names ignore ASCII case. Forbid public with
  private, empty items, quoting and extensions. Allow spaces and tabs
  beside commas only. The broker computes no cache policy.
- Server accepts one product with an optional slash and version.
  ETag accepts one double-quoted identifier, optionally preceded by
  uppercase `W/`. Product, version and tag identifiers each require
  one or more ASCII letters, digits, periods, underscores or hyphens.
- Vary admits Accept-Encoding alone, ignoring ASCII case. The serialized
  GET always advertises identity. Reject wildcards and extra fields.
- Referrer-Policy accepts one lowercase no-referrer, same-origin,
  strict-origin or strict-origin-when-cross-origin token. Every
  [GET](../../crates/resources/src/request.rs) omits Referer regardless
  of policy. A response cannot opt into sending it.

For HTML and CSS, accept legacy horizontal whitespace immediately around
the semicolon and equals sign of one UTF-8 charset parameter. Keep the
single encoding and exact quotes to avoid multiple interpretations.
Image types still take no parameters.

## Threat review

The 256-byte bound permits product strings and short directive lists
while limiting temporary parsing work beneath the 64 KiB wire cap.
Malformed data fails before release. A valid field never excuses another
field. Continue to reject unknown names, cookies, unsupported policies
including CSP and HSTS, refresh and attachment instructions. A redirect
can initiate another hop, so the new fields remain forbidden there.
Existing same-origin GET, peer pinning, length and coding checks stand.

An entity tag can identify a client across requests. Keep values inside
the existing framing and policy boundary. No forwarding, logging, storage,
conditional request or cache key. Revisit this decision before introducing
a cache, referrers, redirect metadata, new request fields or access to raw
headers from content. [Broker isolation](036-broker-authority.md) and the
[remaining M4 checks](../gates.md#m4--static-browsing) still block public use.
