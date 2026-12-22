# 077 · Concurrent signed pages

**Test only · 2026-12-22 · M4 · A03, S03, V03**

Extend [ADR 069](069-page-resources.md) in a separate pressure build.
Use exactly two copies of the signed client, each with its own broker,
launcher, build UUID and marker. Distinct UUIDs prevent marker collisions
without creating new sandbox identities. Keep the same ad hoc pins,
entitlements, synthetic endpoints and fixed tab 2 document in each
process. The unchanged [broker](061-broker-pictures.md) still admits
one connection. Sharing one service would change that trust boundary.

## Rendezvous

Start each launcher at the signed stylesheet scan with its own marker.
Each client must have two accepted discovery replies and five accepted
broker deliveries before it writes its host, launcher, broker and two
scan PIDs to its own pipe. Require ten distinct positive PIDs, including
the two hosts the driver launched. Both sets must arrive before release.
The [document worker](042-broker-ipc.md) keeps its original private pipes
from navigation through the sixth request. Neither service nor client
can replace it on a fetch. A valid sixth result on both paths therefore
establishes overlapping document lifetimes without sampling processes
or inferring concurrency from elapsed time.

The [driver](../../tests/page-study/pressure/pair.py) sends one fixed byte
and closes each pipe. On the first pair, release both for the local 404,
exact packet and frame comparisons and checked address and pixel copy.
On the second, release one for the existing cancelled synthetic read
instead of the 404. Require the typed empty failure, terminal page step,
no display and a final two-scan launcher report that removes the marker
and retires the pending raster. Release the other client only after
the stopped client exits successfully. It must finish on its original
services. Keep one five-second outer deadline per pair including startup,
the barrier and both exits. Missing, repeated or malformed results fail.

## Accounting

Use the original five ceilings on each client without averaging. Add
the two successful verdicts for each pair. A sum of per-process peaks
can count shared pages twice and span different instants. Retain each
launcher's largest serial renderer peak. Only parent malloc zones are
sampled. The pressure launcher includes startup and the host starts
at page driver creation. End at the checked Swift copy or retirement.
This omits graphics, captures, coordinator and teardown. Do not compare
these figures with serial presentation costs.

The cancelled case keeps the first five URLs and bodies and both scans.
The sixth reply is empty. Subtract two traversals of the 4,137-byte
request and 7,373,277-byte reply from the full wire count. Subtract
one staging buffer and request, two reply buffers and two pixel copies
from the host count. Pin the remaining 17,238 and 33,185 bytes.

The barrier establishes concurrent broker children. Simultaneous raster
execution, shared-shell tabs, a real user interrupt, sustained load,
live aggregate enforcement and production isolation remain open.
See [verification](../verification/network.md#concurrent-signed-pages).
