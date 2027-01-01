# 329 · Six files of a page at once

**2027-01-01 · M4, N01–N05, F01–F03, S01–S04 · Revision 1.92**

On a home connection the Guardian's front page took 35 s. For 28 s of them
the browser fetched 120 pictures one after another, mostly waiting.

The session, the service and the pipe still handle one request at a time and
in order. Each request now also names up to five parts of the same kind that
follow it, and the network child begins those early. When the pipe asks for
one, its answer is there or on its way.

**Invariants**

- One scheduler decides for the whole page, as before. S03 already allowed
  eight transfers per document. Six is what browsers use for one site.
- Each transfer resolves, pins, connects and checks its certificate like a
  single one. Policy, redirects, sizes and deadlines are judged for each.
- An announced part that the page may not load is never begun. Its refusal is
  reported when the pipe asks for it.
- Parts begun early count against the 128 that a page may have. Bodies count
  against its total when they are delivered, in the order of the page.
- All transfers end with the page or its owner. The child's confirmed end
  still comes before the first frame.
- The one-page trial and the offline studies ignore the announcements.

Each transfer has its own thread and its own sockets under one authority,
which still cannot be copied. They share the connections that the page keeps.

In the cloud, where one answer takes 40 ms, the Guardian went from 10.4 s to
4.4 s and IKEA from 6.5 s to 3.6 s, with identical pictures. Scripts that only
report a visit no longer add pictures to a page, which freed eleven places.

An event loop in one thread was the alternative. It would have needed a second
form of every step that waits, next to the one that the studies use.
