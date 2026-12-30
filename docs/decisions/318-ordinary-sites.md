# 318 · Load ordinary sites

**2026-12-30 · M4, F01–F04, R01, S03 · Revision 1.75**

A trial of 32 well-known sites through the shipping loader found four that
opened. The rest were refused before layout. The first public page needed a
closed list of everything it could contain. A reusable browser needs the
opposite rule: ignore what has no effect here, and refuse only what this
engine would otherwise get wrong.

## What changed

- **TLS.** Accept session tickets that arrive before the request, as RFC 8446
  §4.6.1 allows. Still refuse response bytes before the request is sent.
- **End of a message.** A complete HTTP message inside authenticated records
  is complete. Do not wait for the peer's socket, which may stay open or
  reset. A body without a length ends only at an authenticated close, so a cut
  connection still loses the page.
- **Fields.** Unknown response fields ask for nothing. Attachments are still
  refused. CSP and integrity policies still apply. Fixtures keep the closed
  list and all earlier limits.
- **Request.** Add one fixed user agent, Accept and language. Send no
  cookies, referrer or device detail.
- **Moves.** A document redirect to another origin ends its network worker.
  The owner opens the new address in a fresh worker, at most six times. A
  reply can therefore never choose the address another site's bytes are shown
  under. The alternative, following inside one worker, is simpler but trusts
  the first site's worker to name the second.
- **Parts.** Sheets and images may come from other public HTTPS hosts. Each
  hop passes the same port, name, address, pin, certificate and page policy
  checks. This tells those hosts that some browser wanted their file, as any
  browser does. Losing one part in any way costs only that part.
- **Names.** Repair references as the URL Standard does. `http` always becomes
  `https`. Nothing is sent in the clear.
- **Encodings.** The network worker converts UTF-16 and Windows-1252 pages to
  UTF-8, so no later parser can disagree about where a tag starts.
- **Page metadata.** Honor the first `base` and a policy in a meta tag. Every
  other pragma, including refresh, has no effect. The renderer never learns
  the document's address and returns names relative to its origin.

## Limits

Pages may hold 2 MiB of HTML, 2 MiB of CSS and 12 MiB in total, with 128
parts. The sealed renderer may spend 6 billion fuel units. These bound one
page's cost. They are not a trust boundary, which remains the import-free
guest, its 192 MiB memory and the process limits. One drawing may use ten
CPU seconds and 384 MiB within twelve seconds. A part has 5 s to start and
10 s in total, a third of what the document has. Wasmi now selects its
tail-call dispatch in optimized builds. On one 422 KB article the same
interpreter took 2.0 s instead of 7.5 s.

## Costs

A page can look incomplete where it was refused before. Nonce and hash style
exceptions, integrity metadata, NTLM-era encodings and downloads remain
unsupported. A full same-origin address under a meta policy that names only
`'self'` is left out, because the renderer cannot recognize it.
