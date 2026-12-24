# 128 · Bind the v4 Raster executable at launch

**Opt-in offline · 2026-12-22 · M4 · A03, B13, N01–N02, S01–S04**

The default [page launcher](099-page-launcher.md) checks the nested
signature before spawning a path. Repeating that check leaves a final
interval in which the path can change. Apply [ADR 104](104-launch-binding.md)
to the actual v4 XPC service and interpreter on arm64 macOS 14.4+ in a
separate build. The sealed study, default v4, composition, broker and
reader retain their owners and deployment targets.

## One owner per build

Both builds share [admission and transfer](../../crates/platform-macos/Renderer/Launcher/PageChild.c).
The default now links the [confirming owner](../../crates/platform-macos/Renderer/Launcher/PageHeld.c) of [ADR 236](236-worker-contract.md).
The bound service links [BoundRaster](../../crates/platform-macos/Renderer/Launcher/BoundRaster.swift)
instead. No runtime selector or retry. The [shared verifier](../../crates/platform-macos/Renderer/Launcher/BoundHelper.swift)
uses the launcher's fixed Raster role and sealed 20-byte CDHash for both
strict offline validation and Apple's
[Process.launchRequirement](https://developer.apple.com/documentation/foundation/process/launchrequirement).
A rejected preflight or thrown launch retires the connection. An unexplained
signal, including asynchronous signing termination, also retires it. A
signal alone cannot identify a signature failure.

Pass the same numeric arguments and role switch. Foundation supplies
the executable path as argv[0], which the interpreter skips. Set an
empty environment, root working directory, borrowed private pipe ends
and write-only null stderr. The C owner closes the borrowed ends after
the launch attempt. The [synthetic control](../../tests/launch-pages/bound/Tool.c)
checks descriptor exclusion on the tested OS. There is no explicit
CLOEXEC-default switch on this Foundation interface. Verify other OS
versions and the actual sandboxed child before broader use.

## Termination and accounting

Foundation alone waits. Never signal a cached PID or race a second wait.
Keep [the lease](088-active-stop.md) through exit. On failed transfer,
lease loss or expiry request [termination](https://developer.apple.com/documentation/foundation/process/terminate()).
Only observed caller EOF, our request, confirmed SIGTERM, accepted usage
and an unexpired deadline permit Stopped. A racing normal exit grants
no Stop. Allow 250 ms for synchronous signal cleanup, a small fraction
of the five-second budget. The original clock still governs publication.
After that grace retire the owner and defer voluntary service exit until
Foundation reports termination. SIGTERM can be ignored. A stalled child
can strand a retired service. Foundation does not supply the existing
owner's direct SIGKILL result.

The ordinary [worker](../../crates/isolator/src/main.rs) retains its CPU,
file growth and resident watchdogs. Require a positive CPU delta across
the sole child using Darwin `getrusage(RUSAGE_CHILDREN)` before launch and
after termination. Reject decreases, missing samples and CPU over three
seconds. Compare the entire accumulated peak with 256 MiB. Subtracting
peaks would hide an excess. An earlier high peak can obscure the exact
peak of a smaller child. An overrun retires the connection. This evidence
depends on serial execution without unrelated children, and cannot replace
per-PID wait4 accounting.

The [development-signed access build](132-signed-access.md) uses the
same owner in an instrumented composition. It keeps the ordinary
composition separate.

[ADR 151](151-raster-owner.md) keeps this owner separate and tests
quarantine after ignored SIGTERM during v4 paint.

## Adoption

Keep default adoption blocked on equivalent per-child resource evidence,
forced termination with exclusive ownership, supported OS coverage and
descriptor and sandbox review. Neither a local ad hoc signature nor
an executable pin resolves publisher identity, loaded libraries,
storage, descendants or update policy. Require separate [S1–S3 evidence](../gates.md#m4-and-m5--shared-isolation).
See the [test procedure](../verification/renderer.md#bound-raster-service)
and [results](../progress.md#bound-raster-service). No new permission,
dependency, public load, scripting or distribution authority.
