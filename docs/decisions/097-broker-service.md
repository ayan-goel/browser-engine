# 097 · The broker service the app will ship

**In progress, offline · 2026-12-22 · M4 · A03, F01–F04, N01–N05, S01–S03**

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
the pipe and the renderer's packet share: 512 KiB of HTML, 64 KiB per
stylesheet and 1 MiB for all delivered bodies. A [test](../../crates/protocol/tests/page_budget.rs)
probes the sheet and packet ceilings of the existing renderer. The HTML
number follows the measurements for ADR 094 and is provisional until that
record is final. The [S03 body ceilings](../../SPEC.md#security) still apply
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
