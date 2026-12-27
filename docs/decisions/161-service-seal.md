# 161 · Launch constraints on both offline services

**Opt-in study · 2026-12-22 · M4 · A03, S01–S04**

Retain [the ordinary composition](096-signed-pages.md) and its trust
assumption. A separate [fixture](../../tests/service-seal/run.sh) signs
the real Launcher and Broker together. Both use the ordinary packaged
code with a fresh test namespace. Keep App Sandbox alone on the app and
services and add only inheritance on Raster and Controlled. No additional
privilege, browser integration, development identity or release.

## Direction matters

Apple's [launch environment guide](https://developer.apple.com/documentation/security/applying-launch-environment-and-library-constraints)
identifies the app initiating an XPC connection as responsible for the
service launch. The OS manages the direct launch. A parent constraint on
the service would test a different relationship. The documented
`SpawnConstraint` in a launchd job applies to agents and daemons. Neither
service installs such a job.

| Subject | Check | Limit |
| --- | --- | --- |
| App responsible for each service | Embed the fresh app signing identifier as the service's responsible constraint. | Applies to launch. It cannot authenticate every message or identify an individual instance. |
| App as peer of each service | Each listener sets the required app identifier and signed StudyBuild UUID from its ClientBuild before resuming. | Ad hoc identifiers and build metadata are reproducible by others. |
| Launcher and Broker as peers of the app | Each client sets the role identifier and exact service CDHash from its own signed plist before resuming. | An XPC peer requirement governs messages. It supplies no guarantee about code before the first message. |
| Service launching its tool | Embed that service's identifier as the tool's parent constraint. Retain the service's strict offline preflight under the tool identifier and exact CDHash. | The constraint belongs to the genuine tool. It cannot require the service to launch that image. |

Apple documents [constraint facts](https://developer.apple.com/documentation/security/defining-launch-environment-and-library-constraints)
including the signing identifier, CDHash and team identifier. The list
does not offer an arbitrary Info.plist comparison like StudyBuild.
There is no signing team in this ad hoc study. Each nested signature
already contributes to its enclosing CDHash through the signed pin.
An exact reverse hash would depend on itself. Keep the stronger outward
pins and use a single required identifier in each reverse rule.

The macOS 27.2 SDK's public Foundation/NSXPCConnection.h documents
[`setCodeSigningRequirement`](https://developer.apple.com/documentation/foundation/nsxpcconnection/setcodesigningrequirement(_:))
as a connection check that invalidates on nonmatching new messages.
The [shared identity code](../../crates/platform-macos/Renderer/Identity.swift)
builds these requirements from signed metadata. Keep both clients
([renderer](../../crates/platform-macos/Renderer/PageClient.swift),
[broker](../../crates/platform-macos/Broker/Client.swift)) and both listeners
([Launcher](../../crates/platform-macos/Renderer/Launcher/PageService/main.swift),
[Broker](../../crates/platform-macos/Broker/Service/BrokerService.swift))
unchanged. A launch restriction cannot replace these checks on a reused
connection.

[ADR 168](168-team-seal.md) examines team and identifier constraints
together on a separate local development package.

## Observed packages

Both [runs](../progress.md#service-signing-study) used the fixture
prefix `local.browser-engine.raster-` and the UUIDs below. Each
signature covers different inputs on every run. These are observed
CDHashes for one arm64 build per profile, never reusable pins.

| Role | Debug | Release |
| --- | --- | --- |
| StudyBuild | `416E11E1-9FAF-4AEC-BA05-1280F39EA498` | `416E11E1-6056-4283-91D6-AB475A1D942A` |
| Browser | `fd0dfed3c7470ca0246093b664390d2e91fa66e6` | `b4c3765dc18c7d5c073df10be9fae3a003808a4a` |
| Launcher | `25c9cf66e93baafd042363521ccde0f7fd498753` | `9b1394935304a02e6b6dd991276f57727b8d3875` |
| Raster | `f64e2ef6b5e0b600cf738a1fe8db3e2290b8f3d7` | `7dd7c28379cba9ea1117109d891152d427ec08db` |
| Broker | `cf0447c1355c117033767b5b96efb709d2b1c189` | `8fb284ca206df4b54b8f9c77dc13492729341714` |
| Controlled | `f40d51a590b428fe956ebf04f7bfd6369516d7f3` | `b6f66aba9577afbd2b035a90c4e1f7fe6db6e3cb` |

## Evidence boundary

Use codesign(1) to validate each input, require validity during signing
and verify each signature. The [inspector](../../tests/service-seal/inspect_bundle.py)
checks the reported slot **and** complete decoded rule from verbose
display. An input plist or a slot label alone cannot establish the
embedded value. The display format can change. Fail on unrecognized
output and review it on each new toolchain. Check the exact pin edges
and the caller expression separately with static requirements.

This assumes a trusted, unchanged private package. A matching static
file and a successful page cannot establish refusal, publisher identity,
loaded libraries, runtime sandbox enforcement or atomic selection of
the next executable. No denial experiment here. Keep the separate
[caller evidence](107-composed-pins.md) scoped to its own build.
Neither launch metadata nor XPC requirements provide terminal status,
forced cleanup or per-child CPU and peak memory. The [direct launch](104-launch-binding.md),
[renderer](128-bound-raster.md), [broker](131-bound-broker.md) and
[ordinary Raster](151-raster-owner.md) limitations remain. This adds no
evidence about [single-use ownership](141-atomic-owner.md) or
[cooperative release](142-release-handshake.md).

See [reproduction](../verification.md#service-signing-study) and
[observations](../progress.md#service-signing-study). Keep all
[gates](../gates.md#m4-and-m5--shared-isolation) unchanged.

## Diagnosing a failed fixture

A single debug run at `475d31b` passed metadata validation and then
reported a mismatch. The same source passed twice in isolated runs.
The earlier client collapsed session failures, reference errors and
pixel differences into one message. The cause remains unknown.

The [offscreen client](../../tests/service-seal/main.swift) now emits a
closed failure category. Never print a service payload, URL, file path,
underlying Foundation error or signer details. A session failure and a
frame mismatch both still terminate the run. There is no automatic retry.
Keep the 36-byte reference header, exact frame size and byte comparison.
A [separate local control](../../tests/service-seal/checks/main.swift)
checks both ends of the slice, short reference data and extra or missing
frame bytes. The control runs outside the service package. No service,
request, identity requirement, deadline or admission policy changed.

## Processor limit in debug builds

**2026-12-25.** One debug run at `476a7a3` ended as unavailable. The same
build then passed three times. The system log shows the drawing worker
running for the last 3.0 seconds, the [processor limit](035-worker-limits.md)
for one worker. Run directly, that debug worker drawing the full color page
was stopped at the limit 12 of 12 times. The release worker needed 0.08
seconds and matched the reference frame 12 of 12 times.

The unoptimized interpreter was the cost. This batch raised the page's
work by roughly 7% on Linux, which tipped a check already near its limit.
Development builds now compile only the [interpreter](039-wasmi.md)
optimized. The debug worker then took 0.3 seconds on Linux. Raising the
limit or retrying was rejected, since either would hide a runaway worker.
The tradeoff is less detail when debugging inside the interpreter. Release
builds, the limit and every check are unchanged. The earlier failure at
`475d31b` may share this cause, but no log from it survives to confirm it.

[ADR 295](295-inline-parent.md) proposes a separate worker copy constrained to its signed Rust test parent.
