# 038 · Can a fresh renderer share a filename?

**Design assessment only · 2026-12-21 · M4 · A03, S01–S04**

Keep [ADR 035](035-worker-limits.md) and the [ADR 036](036-broker-authority.md)
block. The [signed control](../progress/2026-12-21-containment.md#worker-storage-probe) stopped file
growth but a second launch still opened the empty marker. Apple documents
[read/write access to the app container](https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox)
and associates it with the code signature on macOS 14 and later. Another
PID, a different working directory or cleanup after exit cannot revoke that
access during overlapping jobs. An ordinary [XPC service](https://developer.apple.com/documentation/xpc)
has a process per client and offers no per-document storage guarantee.

## First choice for the native process

Evaluate an embedded [Enhanced Security helper extension](https://developer.apple.com/documentation/xcode/creating-enhanced-security-helper-extensions)
before changing the engine. Require [EnhancedSecurity(true)](https://developer.apple.com/documentation/extensionfoundation/appextensionpoint/enhancedsecurity)
on macOS 26 or later, retain [in-bundle scope](https://developer.apple.com/documentation/extensionfoundation/appextensionpoint/scope)
and bind only the expected signed helper. Keep the macOS 14 reader offline.
The helper could run our Rust engine behind one bounded XPC exchange without
a new runtime. Two questions determine feasibility before porting the renderer.

- Apple restricts services and frameworks but the cited contract does not
  promise denial of container metadata. Require independent evidence of that
  denial with the signed helper running. A launch failure proves nothing.
- [AppExtensionProcess](https://developer.apple.com/documentation/extensionfoundation/appextensionprocess)
  can attach to a running instance. [Invalidation](https://developer.apple.com/documentation/extensionfoundation/appextensionprocess/invalidate%28%29)
  terminates it only on the last connection. Even serial admission needs
  verified teardown, including after cancellation or host restart. A new
  session or interruption callback cannot certify fresh execution or clean
  exit. Reject this route unless supervision can preserve both and enforce
  [S03](../../SPEC.md#security) including XPC allocation costs.

[ADR 039](039-wasmi.md) records the subsequent owner approval for an isolation-only runtime.

## Additional boundary for the renderer code

[WebAssembly Core §1.1.3](https://www.w3.org/TR/wasm-core-2/) gives a module
no ambient system access. Inside each existing single-use signed worker,
embed only our build of the Rust engine for
[wasm32-unknown-unknown](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html).
Validate the final module and reject **all imports** before instantiation.
Use a fresh interpreter and bounded private memory with no WASI, JIT,
shared state, host callbacks or page-supplied code.

Keep pipes and limits native. Copy one capped request into guest memory.
Run v1 layout, v2 raster or either v3 discovery pass entirely in the guest,
including decoding. Check output bounds without overflow before copying.
The parent still [validates the reply](019-fixture-ipc.md) and requires
clean exit. Reject traps, timeouts and malformed results without native retry.
Budget interpreter work and copies within the current process ceilings.

[Wasmi](https://github.com/wasmi-labs/wasmi/tree/v2.0.6) is an interpreter
candidate only. Its manifest declares Rust 1.86, within the project's 1.88
toolchain. The audits listed there cover older releases. This library falls
outside [ADR 013](013-one-engine.md). Require owner approval and an S04
review of the exact version and dependencies before adoption.
The native host and interpreter remain trusted and retain container access.
Guest confinement alone cannot pass the native storage check. Keep the
original control visible.

## Evidence still needed

Require [S1–S3](../gates.md#m4-and-m5--shared-isolation) through the real
signed launch path. With synthetic positive controls, establish that one
worker cannot publish a name or observe another's metadata across sequential
or overlapping jobs, cancellation, crash and restart. Verify observation
denial against a known existing marker separately from creation denial.
Absence after failed creation is inconclusive. Retain file, profile
and loopback denials. Require successful discovery, layout, pixel and hit
parity, budget checks and recovery on Apple Silicon. Missing evidence keeps
public loading disabled.
