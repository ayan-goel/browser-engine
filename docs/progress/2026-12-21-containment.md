# Isolation and resource controls

## Signed child lifecycle

**2026-12-21 · Revision 0.12d · B5 and S1 host · Partial M2**

The first signed test app launched a separate sandboxed child directly.
That child stopped in sandbox initialization with signal 5 and returned no
frame. The test now embeds a separately signed [XPC service](../../tests/macos/xpc/main.swift).
macOS launches it under a distinct identity. A fixed test client sends only
bounded fixture bytes. The child runs the same protocol v2 validator and Rust
painter. This adds launch-service overhead and does not establish process
freshness for ordinary XPC reuse. It is absent from the browser bundle.

On arm64 macOS 27.2.1 the signed host suite passed. The service returned a
valid independent 320×240 frame and exited while idle. The next service exited
after drawing but before delivery. The caller observed interruption and no
result. Sibling tab navigation on the main thread still worked after both
events. An explicit reload in a different process reproduced the first
frame. Both services and the host had App Sandbox only. On Linux Rust 1.88
the test-only ABI rejected stale IDs and truncated input. Mac menu recovery,
freshness under normal launch, allocation before XPC decoding and the
shared storage boundary remain open. This is no public loader.

## Signed host isolation

**2026-12-21 · Revision 0.13c · B5 and S1 · Controlled XPC path**

The test app's [XPC entry](../../crates/isolator/src/host_probe.rs) now invokes
the same Wasmi worker as the pipe test. Only the interpreter and the module
are linked into the service. Previously Rust rendered directly in the
service. The ABI now rejects failed guest replies without retry and checks
the copied length before writing to the native destination.

Four optimized Linux unit tests passed with the host feature and local
module. The signed test app passed both interruption cases and independent
recovery on arm64 macOS 27.2.1, Rust 1.88. This tests lifecycle, not public
content. The OS process and interpreter remain trusted. Public mode still
requires the separate broker and a reviewed application launch path.

## Guest storage denial

**2026-12-21 · Revision 0.13b · S01–S03 · Interpreted path only**

The [control](../../crates/isolator/src/probe.rs) creates an exclusive empty
file in the signed test host's own container. Native open and metadata checks
succeed. Two overlapping Wasmi instances and a subsequent fresh instance
receive the exact path. Each must return Unsupported on metadata lookup,
read, write, sibling creation, directory enumeration, connect and bind.
The native control checks the original remains empty and the sibling absent.
Only the separate probe module includes these Rust stub calls. Both builds
reject imports. The interpreter cannot call the kernel on the guest's behalf.

The new test failed without the probe operation. Linux Rust 1.88 and signed
arm64 macOS 27.2.1 then passed all seven denials in each of three instances,
eleven import refusals, fuel, replacement and both exact 7,372,800-byte
comparisons. The control removes its marker. This blocks the observed
filename path for guest code. The native wrapper remains trusted and has
container access. Its original direct-render path remains ineligible for
public data. Signed application integration and the remaining public review
are still required.

## Interpreted worker

**2026-12-21 · Revision 0.13a · A03, S01–S04 · Controlled evidence**

The [interpreter host](../../crates/isolator/src/lib.rs) runs a fixed local
build under [ADR 039](../decisions/039-wasmi.md). No native document engine,
WASI or broker dependency is linked into this executable. Every request
creates an empty linker, validated module and fresh store. A copied reply
still passes the same IPC validation as native fixtures.

Linux x86_64 and signed arm64 macOS 27.2.1 with Rust 1.88 passed
`sh tests/isolated.sh`. The Mac initially stopped the probe when its output
went to a regular log under the zero file growth limit. The harness now
uses a pipe. The signed executable linked only libSystem and libiconv and
had only App Sandbox. Eleven synthetic host imports were rejected before
instantiation. A marker existed only in the first of two overlapping memories
and was absent after replacement. Fuel exhaustion trapped. Both direct and
controlled HTTPS runs matched all 7,372,800 RGBA bytes and the link.
Cancellation and clean replacement passed. Linux also passed interpreter
unit tests and strict Clippy. Native filesystem authority remains in the
trusted host. The control worker still reproduces shared filenames. Next
verify real marker denial through the interpreted boundary and signed host.
No public access.

## Stream-only renderer

**2026-12-21 · Revision 0.12b · A03, S02**

The [render entry](../../crates/protocol/src/render.rs) accepts supplied streams
with one mode and operation. It no longer opens stdin and stdout itself.
Keeping transport ownership in the launcher permits both process and
memory-only tests without a second implementation. This does not remove
a native process's filesystem authority.

The initial in-memory test found no renderer entry point. Linux Rust 1.88
then passed all 33 protocol cases with all features enabled, including
cross-mode rejection, child supervision, discovery and exact raster parity.
Strict all-feature protocol Clippy passed. Apple Silicon verification follows
in the integrated suite.

## Fixture worker limits

### Signed worker resource samples

**2026-12-21 · Revision 0.6-limits.2 · S03, V03 · Partial M4**

[Signed measurements](../verification/renderer.md#signed-worker-resource-samples) on an
18 GiB M3 Pro, macOS 27.2.1 arm64, Rust 1.88 release, App Sandbox only.
The [raw data](../../benchmarks/results/mac-limits-2.csv) includes the first run
for each workload. Fresh processes avoid cross-case peak contamination at
the cost of counting startup. Excluding warm-ups, median total CPU was
5,452 µs for layout and 292,483 µs for raster (ranges 5,430–5,476 and
290,871–304,730). Raster transferred 34,718,028 bytes. Maximum observed
RSS was 156,401,664 bytes for a child and 38,404,096 for the driver.
No machine isolation or power control. These samples size candidate limits
and cannot establish an upper bound or a performance change.

The signed harness and strict release protocol Clippy passed. All samples
verified. Process controls, concurrent loads, allocator instrumentation,
shell and broker costs remain open.

### Worker storage probe

The combined Mac suite reproduced the shared empty name after preventing
file growth. A separate development experiment adding a deny-by-default
launcher policy to an ad hoc signed test worker failed before layout,
including a retry with dynamic loader support. No launcher policy entered
the app. A successful isolation test requires both denied side effects and
a working renderer. Public inputs remain blocked.

**2026-12-21 · Revision 0.6-limits.1 · S01–S04, A03 · S1 blocked**

The signed Mac worker created a one-byte file in its own App Sandbox home.
A second process reopened it and observed length one, failing the new
test. The temporary directory did not have a verifiable container suffix,
so the probe checks the sandbox home and uses an exclusive random name.
[ADR 035](../decisions/035-worker-limits.md) restricts growth instead of relying
on cleanup. With the restriction, Darwin delivered SIGXFSZ and the second
process still opened and removed the empty file. Metadata remains shared.

On arm64 macOS 27.2.1 with Rust 1.88, [sandbox-test](../verification/renderer.md#signed-fixture-worker)
passed the strict signature, sole App Sandbox entitlement, controls, six
denials, marker, layout, cancellation, recovery and both pixel comparisons.
Direct links were libSystem and libiconv. Strict all-feature protocol Clippy
passed on Mac and Linux. Linux passed six process tests. No shell, broker
isolation or distribution check. Require a separate storage boundary.

### Renderer process controls

**2026-12-21 · Revision 0.6-limits.3 · S03, A03 · Partial M4**

[ADR 035](../decisions/035-worker-limits.md#cpu-and-resident-memory) adds
verified CPU and file limits before dispatch and a parent-side RSS check
during supervision. The signed CPU test first reached its failure cutoff
without a signal. With the limit installed it received SIGXCPU. The first
RSS check rejected a successful raster launch during teardown. A diagnostic
run reproduced ESRCH before waitable exit. Now only that error permits
waiting for the required exit status under the existing deadline.

On macOS 27.2.1 arm64, Rust 1.88, 35 debug and release protocol tests passed,
including the lowered RSS threshold, adjacent byte values and task errors.
The signed harness passed the [probes and workloads](../verification/renderer.md#signed-fixture-worker).
[Final samples](../../benchmarks/results/mac-limits-3.csv) on the same M3 Pro
gave median aggregate CPU of 5,568 µs for layout and 309,381 µs for raster
(excluding warm-ups). Raster child and driver peaks reached 156,450,816
and 38,387,712 bytes respectively. No paired comparison. Linux passed
32 debug protocol tests. Strict all-feature Clippy passed on both hosts.

The RSS check can miss transient spikes. No exact CPU signal timing,
per-allocation accounting, descendant limits, concurrent load, hostile
signal handling or integrated shell verification. S1 storage remains open.

## Renderer storage assessment

**2026-12-21 · Revision 0.6-containment.1 · M4 · A03, S01–S04 · S1 blocked**

[ADR 038](../decisions/038-renderer-storage.md) compares Apple's Enhanced
Security helper extensions with a Rust renderer compiled to WebAssembly.
Check the native option first because the signed process itself can share
filenames. Apple documents process reuse and leaves container denial
unconfirmed. A module with no imports removes guest filesystem access but
adds a trusted interpreter, needs owner approval and leaves the host exposed.
Neither changes the [observed failure](#worker-storage-probe).

Reviewed Apple, W3C, Rust and Wasmi documentation against the fixture
worker, signing checks and deployment target. On Linux, `python3 tests/documentation.py`
validated 40 documents, all ten external citations resolved and the diff
passed whitespace checks. No implementation, dependency, entitlement or
gate change. No Mac, isolation experiment or public load.
Next, establish whether a signed helper can deny metadata and preserve
fresh processes, resource controls and verified exit before integration.
