# 104 · Bind a helper pin at launch

**Prototype only · 2026-12-22 · M4 · A03, S01–S04**

[ADR 086](086-production-launch.md#prove-which-tool-runs) identified two separate
operations. [Raster](../../crates/platform-macos/Renderer/Launcher/Process.h)
and the [broker](../../crates/broker/src/ipc/launch.rs) pass a pathname to
`posix_spawn` after a static check. Apple limits the result of
[static validation](https://developer.apple.com/documentation/security/secstaticcodecheckvalidity(_:_:_:))
to unchanged code. A second path check leaves another interval before
execution. A check after execution cannot prevent entry.

## A check by the launching process

Apple's [LightweightCodeRequirements overview](https://developer.apple.com/documentation/lightweightcoderequirements)
documents kernel enforcement when the parent sets
[Process.launchRequirement](https://developer.apple.com/documentation/foundation/process/launchrequirement)
before `run()`. The SDK makes this available on macOS 14.4 and later.
[LaunchCodeRequirement](https://developer.apple.com/documentation/lightweightcoderequirements/launchcoderequirement)
applies to the actual process. A script would constrain its interpreter.
Use only native arm64 Mach-O fixtures.

The [prototype](../../crates/platform-macos/Renderer/Launcher/BoundHelper.swift) keeps the
[existing preflight](../../crates/platform-macos/Renderer/Identity.swift)
with strict, nested and offline flags. It also constructs one launch
requirement from the same fixed signing identifier and single 20-byte
hash sealed by the parent. Require both. Never learn a new pin from the
selected path. A changed path may still designate the same approved code.
The [hash constraint](https://developer.apple.com/documentation/lightweightcoderequirements/codedirectoryhash)
identifies the selected CodeDirectory. This leaves file identity, other
architectures, enclosing resources and loaded libraries outside this test. A
[signing identifier](https://developer.apple.com/documentation/lightweightcoderequirements/signingidentifier)
alone is copyable. The ad hoc build assumes a trusted parent and establishes
no publisher. Retain separate [signer checks](100-local-identity.md).

[Embedded parent and responsible constraints](https://developer.apple.com/documentation/security/applying-launch-environment-and-library-constraints)
can restrict who launches genuine code. A different executable can omit
them. A launchd job's SpawnConstraint concerns its agent or daemon. The
parent-side Process API instead applies to this direct launch. A denied
launch can create system diagnostics. Keep all paths and input synthetic.

## Observed launch refusal on Apple Silicon

The 27.2.1 arm64 run returned normally from `Process.run()` for the
substitution. The helper died by SIGKILL before writing its entry byte.
The original test assumed a synchronous POSIX refusal and failed.
A [separate check](../../tests/launch-binding/SignatureExit.swift)
now requires a matching system report for that signal. Require a fresh
random test name, the exact role, parent and child process IDs,
`EXC_CRASH` and `SIGKILL (Code Signature Invalid)`. Check both
successful marker runs and EOF on the negative run. A bare signal or
missing report cannot satisfy the check.

This is test-only evidence for two local fixtures. The harness reads
only a matching report from the user's DiagnosticReports folder,
prints no report contents and keeps no copy. It requires the current
report format and timely delivery. Do not add logging access to the
app or its services. Use the system launch requirement directly in a
future owner design. Never rely on an asynchronous report as a runtime
authorization decision.

## Adoption requires a separate design

[ADR 131](131-bound-broker.md) exercises the broker listener with a
separate Foundation owner. Ignored SIGTERM prevents adoption. The
following requirements still apply to both ordinary services.

- Neither default service uses Foundation to own its child. The public macOS 27.2
  SDK spawn headers examined here expose no equivalent setter for these
  existing calls. Do not use undocumented symbols. The app targets macOS
  14.0. Keep activation closed without a supported binding on every enabled
  OS. Never fall back to ordinary spawn when a requirement fails.
- A Process owner must replace or coordinate with the existing exclusive
  wait owner. Never race Foundation against `wait4` or `waitpid`. First
  demonstrate equivalent terminal status, live limits and final CPU and
  peak memory accounting. Preserve the [caller deadline and Stop receipt](088-active-stop.md),
  [broker capacity](087-broker-stop.md), caller loss and clean recovery.
  A timeout, a missing marker or a signal alone cannot establish refusal.
- Verify [descriptor exclusion](082-broker-stdio.md), child environment,
  arguments, working directory, sandbox inheritance and denials in both
  real services. Retain all XPC and role checks. Review loaded libraries,
  trusted parent updates and signer policy. If these requirements cannot
  coexist, redesign the child boundary before allowing public input.

[ADR 128](128-bound-raster.md) applies this same verifier in a separate
v4 service. Its cumulative memory evidence and SIGTERM control leave
default adoption open.

See the [check](../verification.md#launch-binding-check) and
[results](../progress.md#launch-binding-check). No change to
[activation](092-page-path.md#activation) or distribution.
