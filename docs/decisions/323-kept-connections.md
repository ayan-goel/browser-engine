# 323 · Keep a connection for the next part of a page

**2026-12-31 · M4, N01–N05, F01, S01–S04 · Revision 1.86**

Every sheet and picture opened a connection of its own, with a lookup, a
handshake and a certificate check. Parts load one after another, so a page
with 95 pictures spent 18 s of 19 s on that.

Ask the server to leave the connection open and send the next request for the
same site over it. The network child still handles one request at a time.
Live servers then answered 100 requests of that page in 2.7 s.

**Invariants**

- A kept connection serves only the origin whose certificate it verified, at
  the address it verified. The address policy runs again for each request.
- It belongs to one document's child and ends with it. No other page, tab or
  later visit can share one, so sites learn nothing new from it.
- Another request follows only a complete HTTP/1.1 response with exactly one
  length or one chunked body, no announced close and no byte after its end.
- A server may close an idle connection at any time. The child asks once more
  on a new connection, only before the first byte of an answer and within the
  same deadlines. A cut answer fails and is never repeated.

At most six connections wait at once. The clock is judged for every request,
but a certificate that expires during a load of some seconds is noticed only
by the next connection. The controlled drivers and the trial child still
close after each response.

[ADR 318](318-ordinary-sites.md) keeps its limits on time, size and count.

[ADR 329](329-side-by-side.md) lets six requests of one page run at once.
