# 016 · Offline resource boundary

**Adopted 2026-12-21 · M4 preparation · F01–F03, N03–N05, S03**

[ADR 013](013-one-engine.md) puts resource algorithms in this repository.
Keep them in a dependency-free Rust crate with no I/O. A parsed URL represents
a destination, never permission to read it. The browser retains its exact
fixture allowlist. Live loads still require broker review and isolation.

[ADR 028](028-content-coding.md) supersedes the identity-only response
rule below. The local inflate crate is now shared with PNG. Neither crate
uses external dependencies or I/O.

## Address subset

Accept ASCII URI syntax with well-formed percent escapes. Preserve escaped bytes
and empty query and fragment markers. Resolve directories and whole dot segments
(including escaped dots) without decoding separators. Compare complete canonical
origins, lowercase scheme and host, serialize IPs canonically and omit default
HTTPS port 443. Fixtures have no port. Retain the fragment only for navigation.
Bound raw and resolved URLs to 8 KiB to limit parsing and request-line storage.

Accept multi-label ASCII DNS names without trailing dots, public dotted-decimal
IPv4 and bracketed global IPv6 literals. Deny userinfo, local names, ambiguous
numeric hosts and special address ranges including mapped IPv6 and 6to4.
The restricted language rejects some valid web addresses. Full browser URL
recovery and Unicode host processing need separate compatibility work.
A permissive parser or handing strings to a system URL loader would put a
second interpretation between origin checks and the wire.

## Request plans

Resolve origin policy before DNS. Require a complete set of supplied answers
on each hop for DNS names and use the literal itself for numeric hosts.
Reject any disallowed answer, even if another answer is public. Save a numeric
peer separately from the authority for Host and future TLS identity. This
prevents a second lookup between checking and connecting. Redirects discard
the pin and keep the resource kind and hop budget. This sacrifices fallback
and address racing for a deterministic first peer. The broker must establish
intent and enforce response policy independently.

## Response framing

Accept a strict subset of [HTTP/1.1](https://www.rfc-editor.org/rfc/rfc9112).
Require CRLF, ASCII fields and one explicit body boundary. Exclude interim
responses, protocol switches, close-delimited bodies, repeated lengths,
combined length and transfer coding, non-identity content coding and trailers.
Validate chunk extensions before ignoring them. Accept 204 without framing,
205 with explicit zero length and 304 with optional representation length.
This rejects some valid messages but keeps a truncated connection or late
metadata from silently changing the result.

Keep a partial line and a body buffer, reading payload spans directly without
rescanning earlier input. Count all non-payload bytes against 64 KiB and
cap fields at 100 to bound work on tiny chunks and small field allocations.
Reject declared sizes above the remaining 8 MiB payload budget before copying.
A complete response is only exposed on finish. Buffering costs memory and
delays progressive rendering, but cancellation, truncation or surplus bytes
cannot publish a partial document.

## Review

Before M4, review the address exclusions against current IANA special-purpose
registries and test the actual resolver, peer binding and TLS identity together.
A syntactically valid DNS host says nothing about the addresses it resolves to.

[ADR 052](052-special-addresses.md) records the 2026-12-21 registry review,
four additional exclusions and the renewal procedure. The integrated resolver,
peer and TLS check remains open.
