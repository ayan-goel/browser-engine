# 086 · Can the signed offline launchers carry public documents?

**Assessment only · 2026-12-22 · `e610ba1` · M4 · A03, S01–S04**

**No.** The [package](083-packaged-renderer.md) verifies three sealed
exchanges before AppKit starts. The [broker](058-broker-service.md) is a
separate synthetic study. Neither authenticates the publisher of the caller,
binds validation to execution or proves that caller loss stops active work.

## Authenticate the app without a hash cycle

[Signing inside out](../../crates/platform-macos/Renderer/package.sh) pins
the tool in its service and the service in the app. Embedding the final app
CDHash in the service changes the service signature and thus the enclosing
app's seal ([Apple TN3126](https://developer.apple.com/documentation/technotes/tn3126-inside-code-signing-hashes)).
Keep the sandbox denial of access to the outer executable.

Both [renderer](../../crates/platform-macos/Renderer/Identity.swift) and
[broker](../../tests/broker-study/BrokerStudy.swift) accept an identifier
and copyable signed UUID under [ADR 050](050-launch-identity.md). In the
[changed pixel control](../../tests/packaged/verify.py) a re-signed app
with changed resources and the same UUID gets two matches before its own
comparison rejects the third reply.

For a local prototype with authorized Apple Development signing, derive
the caller requirement from a known-good development build's designated
requirement (`codesign --display -r - Browser.app`, [Apple TN3127](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)).
Review the Apple anchor, signing class, expected signer and exact app ID.
Seal that expression in each service. Retain build pairing and nested
hash pins. This trusts the signer across builds and needs review on
rotation. Exact app pinning needs an independently trusted final hash.

Set [each connection's requirement](https://developer.apple.com/documentation/foundation/nsxpcconnection/setcodesigningrequirement(_:))
once before resume in both directions, including replacements. Validate
syntax first. Reject a wrong signer with matching ID and UUID before any
work, alongside the current mismatch controls. An interruption alone gives
no cause. PIDs track continuity only. Bind each accepted request separately
to shell intent, role and current generation.

## Prove which tool runs

[Static validation](https://developer.apple.com/documentation/security/secstaticcodecheckvalidity(_:_:_:))
depends on unchanged code. Both [Raster](../../crates/platform-macos/Renderer/Launcher/Child.c)
and [Controlled](../../crates/broker/src/ipc/launch.rs) use a later pathname
spawn. Require evidence that the executable and its path stay protected
through execution, or redesign the launch boundary. Rechecking the path
after spawn comes too late.

On macOS 14+, evaluate Apple's [launch constraints](https://developer.apple.com/documentation/security/applying-launch-environment-and-library-constraints).
Restrict the responsible app in each XPC service and the parent service
in each [tool](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app).
Test [team, signing identifier and validation category](https://developer.apple.com/documentation/security/defining-launch-environment-and-library-constraints)
with wrong-role controls. Keep only App Sandbox and inheritance on tools.
A replacement could lack those embedded constraints. Apple's documented
`launchd` spawn constraint for agents and daemons excludes direct spawns.

[ADR 104](104-launch-binding.md) examines the separate macOS 14.4
Process API for a parent-imposed requirement. The synthetic target leaves
both services on their existing pathname launches.

An offline alternative for the broker is to run the Rust exchange in
the pinned XPC service itself. This removes one pathname launch but loses
the disposable child's kill boundary. Test interruption and per-document
state disposal first. A [one-shot renderer service](049-launch-study.md)
already exceeded the five-second deadline on relaunch.

## Separate reply expiry from child cleanup

The [client](../../crates/platform-macos/Renderer/Client.swift) waits five
seconds. The launcher starts another clock after validation and can block
in `wait4` after a kill. The [broker service](../../tests/broker-study/service/main.swift)
holds its invalidation lock across the exchange. Its [stop flag](../../tests/broker-study/service/bridge.rs)
is local to that call. [Broker cleanup](../../crates/broker/src/ipc/launch/process.rs)
discards exit status and can block in `waitpid` before the
[pipe thread](../../crates/broker/src/ipc/worker.rs) joins.
[XPC invalidation](https://developer.apple.com/documentation/foundation/nsxpcconnection/invalidationhandler)
runs last. A client timeout proves neither cancellation nor reap.

Next, test one offline operation with a shared monotonic deadline and
an off-main child owner reachable by Stop during blocked I/O. Retire the
generation immediately. Only the service can [reap](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/waitpid.2.html)
its own child. Require explicit cleanup results and retain renderer exit
and usage checks. Test caller
loss during decode, stalled pipes, late success and same-service manual
recovery. Require no surviving pipe holders, premature slot reuse, stale
commit or retry. The [second launcher](074-tab-recovery.md) sidesteps
the observed relaunch delay.

[ADR 087](087-broker-stop.md) supersedes the Rust pipe thread and blocking
wait for controlled launches. [ADR 090](090-broker-lease.md)
covers cooperative signed broker Stop. Abrupt caller loss remains open.

## Local trial and distribution

An owner-built offline fixture run may retain the trusted ad hoc build
assumption. Even one public static read on that Mac still requires
[ADR 036](036-broker-authority.md) and the [M4 gate](../gates.md#before-adding-network-privilege).
Verify denials on the actual signed host, services and children, including
cross-document storage, [pipe provenance](067-bounded-pipes.md) and
[descendant access](082-broker-stdio.md). Only the isolated broker may
receive approved outbound authority. M2 remains open.

Developer ID and notarization are separate from local development. For
direct distribution, review a distinct Developer ID Application requirement,
[sign inside out](https://developer.apple.com/documentation/xcode/creating-distribution-signed-code-for-the-mac)
with hardened runtime and secure timestamps, exclude debug grants and
[notarize](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution).
Recheck final pins and isolation. Distribution still needs owner approval
and [S04](../../SPEC.md#security), including rollback and security reporting.
