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

## Component profile

Pin [Wasmi 2.0.6](https://docs.rs/wasmi/2.0.6/wasmi/) (MIT or Apache-2.0)
and the Cargo lock. Use portable interpretation, validation, extra checks
and B-tree collections. Exclude WAT parsing, memory64, SIMD and WASI. Review
Wasmi core, IR, collections, wasmparser, bitflags, spin and libm on upgrades.
The macOS binding to Darwin resource controls uses libc. No claim of an
independent audit of this release. Review advisories before deployment.

A single module can grow to 192 MiB of private memory. The remaining margin
under the worker's 256 MiB sampled ceiling is for interpreter, executable
and copies. A workload that exceeds either budget fails. A separate
500 million unit fuel ceiling bounds guest computation. It is a provisional
cutoff that admits the controlled color page, not a time measurement. The
existing OS CPU and parent wall budgets remain independent.
Development builds compile only the interpreter's four crates optimized, so
a full page [stays inside the processor limit](161-service-seal.md#processor-limit-in-debug-builds).
