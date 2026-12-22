# 039 · Wasmi only inside the signed renderer worker

**Approved by Ayan · 2026-12-21, 21:09 ET · A03, S01–S04**

[The native worker](035-worker-limits.md) cannot grow a file but can leave
an empty name. [ADR 038](038-renderer-storage.md) describes why a fresh PID
does not isolate documents. The owner approved Wasmi as an interpreter for
the project's own Rust renderer. It must perform no HTML, CSS, layout, image
decoding, paint or JavaScript work on the renderer's behalf.

Keep OS launch, deadline, byte limits and the final response validator in
trusted code. Only the build may supply module bytes. Reject every import
before instantiation. No WASI, JIT, host function, host filesystem, environment
or network binding. Allocate fresh linear memory and an interpreter store for
one request. Drop on failure without a native renderer retry. Retain the
signed OS sandbox as a second boundary.

The interpreter and its native wrapper join the trusted code base. A flaw
in either could still expose the worker's container. Check the negative control
with the native probe, verify real denial of guest access and exact pixel and
link parity, then reassess the entire [gate](../gates.md). This approval is
limited to the isolation mechanism. It changes neither broker authority nor
the prohibition on public scripting.
