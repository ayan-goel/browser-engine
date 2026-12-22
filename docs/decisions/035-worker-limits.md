# 035 · Resource limits in the disposable renderer

**Adopted for macOS fixture tests · 2026-12-21 · A03, S01–S04**

[Single-use pipes](019-fixture-ipc.md) isolate memory between requests.
App Sandbox gives each launch of the signed worker the same container.
Changing the signed identifier per request would create persistent containers
and complicate identity review. Cleaning one up after use would leave races
between concurrent tabs and failures after a crash.

Restrict file growth to zero before processing arguments or document input.
The worker needs pipes only. A setup failure ends the process and invalidates
the reply. Keep the already locked [libc](https://github.com/rust-lang/libc)
0.2.192 bindings (MIT or Apache-2.0) as a direct macOS dependency for Darwin
calls. Review updates with the engine lockfile and repeat the signed checks.
Keep unsafe code local to the OS boundary. Entitlements remain unchanged.

A size limit still permits empty files, metadata changes and other forms of
persistent state. The [two-launch probe](../verification/renderer.md#signed-fixture-worker)
demonstrates this limitation. It must remain outside document IPC.
Require independent storage isolation before admitting public documents.

## CPU and resident memory

[Maximum fixture observations](../progress/2026-12-21-containment.md#signed-worker-resource-samples)
put the largest worker near 149 MiB RSS and aggregate CPU below a third
of a second on one Mac. Choose 256 MiB to leave room for the painter,
fonts and allocator variation above the 128 MiB decoded store. Allow three
CPU seconds for slower builds and hosts within the existing five-second
wall deadline. These are provisional per-process settings for offline tests.

Lower both soft and hard Darwin CPU limits in the renderer, preserving
stricter inherited limits. Require readback for CPU and file limits.
SIGXCPU terminated the test loop with default signal handling. A hostile
process might handle signals. Keep the independent driver deadline.

Darwin aliases RLIMIT_RSS to RLIMIT_AS. Do not rely on an address space
setting as a hard resident bound. Sample PROC_PIDTASKINFO in the existing
cancellation loop while the driver still owns the unreaped child. Reject
any observed excess, even if the child finishes before termination.
ESRCH can precede waitable exit. Keep waiting for status under the same
deadline in that case only. Sampling adds system calls and may miss peaks
between checks. Compression, descendants and concurrent tabs require
separate assessment. No new entitlement or task port is required.

## Production constraint

Apple's [libproc.h](https://github.com/apple-oss-distributions/xnu/blob/main/libsyscall/wrappers/libproc/libproc.h)
classifies its process information interfaces, including `proc_pidinfo`, as
private. The existing [sampler](../../crates/protocol/src/supervisor/resident.rs)
is evidence for fixture tests only. Do not move it into a shipped launcher.
A post-exit peak or a limit on guest memory alone cannot replace a live
whole-process limit. Retain the ceiling and verify a supported alternative
on the target OS before deployment.
