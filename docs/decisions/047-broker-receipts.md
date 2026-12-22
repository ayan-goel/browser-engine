# 047 · Controlled broker receipts

**Offline M4 component · 2026-12-21 · A03, B06–B09, F01–F04, N01–N02, S01–S03**

Supersedes the wire section of [ADR 042](042-broker-ipc.md). Retain its
per-document launch, private pipe ownership, serial exchanges, teardown
rules and [v1 fixture results](../progress/2026-12-21-pipeline.md#controlled-broker-process).
Use v2 on both ends. Do not negotiate or retry with v1. The old body-only
reply could leave the shell displaying the initial address after a redirect.

## Authority and lifetime

The host parses the initial HTTPS destination before launch. It checks each
reference relative to the accepted final document before sending it. The
child checks the same fixed fixture origin independently and uses its own
scheduler base. Only the document may change that base. A denied reference
uses a host attempt, even when no request crosses the pipe. Advance the wire
sequence only for exchanges. Count bodies independently at each endpoint.
Keep the [S03 ceilings](../../SPEC.md#security) including the 64 attempts.

Validate the entire address, then omit the caller's fragment from the
request. Reject fragment-only fetches and queries, including empty queries.
Dropping a query could silently select different content. Reject a redirect
to a query before the new hop can reach the driver. An accepted redirect
may change paths and its fragment stays out of the GET and receipt. The
receiver reparses the final address before allocating the body. Require
byte-for-byte canonical serialization, no query or fragment, the expected
origin and the fixture restriction. This costs a second parse and keeps one
extra URL in the host. A same-origin path is still a claim by the controlled
peer. The receipt supplies no proof of a redirect chain or authority to load
a page. The shell must check the current generation again before commit.

[ADR 060](060-document-receipts.md) carries receipt checks through both
discovery passes and the final raster in the controlled process driver.

## Wire v2

Keep the [32-byte layout](042-broker-ipc.md#wire-v1) with version byte 2.
All lengths and numbers use little-endian order. Request tags 1, 2 and 3
retain the document, stylesheet and image roles. Only sequence one can be
a document. Reply tags combine the high two bits (1 for document, 2 for
stylesheet, 3 for image) with the following low six bits. Match the locally
pending role even on failure. Reject unknown tags or impossible lengths.

| Code | Meaning | Payload |
| --- | --- | --- |
| 4–8 | HTML, CSS, PNG, JPEG, GIF in order | u16 URL byte count, 1–8192 canonical ASCII URL bytes, then the complete decoded body |
| 10 | Terminal HTTP status | Exactly one u16 in 201–599 except 301, 302, 303, 307 and 308 |
| 9, 11–13 | Denied, policy, limit, cancelled | Empty |
| 14–18 | Timeout, certificate, transport, protocol, stale | Empty |

The header length includes the complete payload. Check the maximum frame
before reading a prefix, then both field sizes before allocation. A success
must have media matching the role. Only the status code crosses on HTTP
failure. Keep 404 as `Missing` for existing callers. Other HTTP failures
carry `HttpStatus(code)`. Network `Protocol` remains distinct from malformed
IPC. No peer diagnostics, headers, certificate data or failed bodies.

Use existing codes 12 and 13 for HTTP budget exhaustion and decoder
cancellation. Reporting all framing errors as protocol failures hid
resource exhaustion from the receiving tab. No extra wire field or
diagnostic is necessary. This keeps the individual exhausted budget
private to the broker. Malformed framing still uses code 17.

A document error always retires the child. Complete subresource denials,
policy, certificate, transport and status failures allow another request.
Other failures, including I/O stalls and both scheduler deadlines, retire
the whole generation even when only an image was pending. This sacrifices
later resources on a stalled child but avoids treating timeouts as omissions.
The host watchdog can still kill and reap a child blocked on a control pipe.
No new privileges, UI changes, public connections or release authority.
[ADR 036](036-broker-authority.md) remains in force.
