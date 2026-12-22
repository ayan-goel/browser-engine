# 096 · One page session across two signed services

**Controlled M4 · A03, F02–F04, N01–N05, S01–S03**

[ADR 092](092-page-path.md) splits authority between the tab, broker and
disposable interpreter. Link the [Rust session](101-session-v4.md) and
the existing reply validators in one archive. Only an off-main owner
may advance that session. The [test executable](../../tests/composition/main.swift)
has fixed inputs, no address arguments, no user profile and no AppKit
activation. Neither service can select a file in the host.

## Sequencing

Copy each bounded effect before reading the next one. Drain all pending
effects before delivering another event. A document can have a provisional
load and an older committed frame at once. The [driver](../../crates/platform-macos/Pages/Driver.swift)
tracks broker ownership by document and releases only the matching owner.
After both scans and the last fetch, require confirmed broker cleanup
before requesting the first raster. On a failed release, retire the driver.
A later offset uses the retained manifest without opening another broker.

Use one connection per service. Require the caller's original window in
the Swift validator and recheck it inside the Rust coordinator. Repeated
validation and copying cost memory but keep both interfaces independently
testable. The synchronous driver is a reference for a single background
tab. Production multi-tab scheduling, UI delivery and active cancellation
across both services require separate verification.

## Signing and scope

The ad hoc build retains the trusted-local-build assumption. The explicit
[developer check](100-local-identity.md) verifies the same Apple Development
identity on the five executables in its own namespace. Require caller build
pairing and both nested hash pins on each path. Both builds have App Sandbox
only on the app and services. Only the two subordinate tools inherit.
Keep the dormant socket implementation out of every artifact.

The broker serves the controlled responses through its own HTTP and TLS
code. The renderer receives actual v4 packets. Only the test app has the
comparison frame. No service receives a prerecorded result. Successful
comparisons do not grant permission to accept public traffic or sign
for distribution.
