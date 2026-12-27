# 057 · Bind controlled helper exits to native fixture jobs

**Test only · 2026-12-22 · M2 · B5, B13, A01–A02, N01–N02**

Extend the [native queue checks](051-native-navigation.md) inside the signed
host probe. Keep the [one-shot service](../verification/renderer.md) and
[launcher study](049-launch-study.md) independent. An injected error alone
cannot demonstrate another process died. A live renderer connection would
require a separate review of authority, identity and frame delivery.

The [driver](../../tests/macos/recovery.py) starts the fixed signed helper
on demand with empty environment, its own App Sandbox identity, private
pipes and no profile path. Direct launch under the host with an independently
sandboxed executable exited with status 5 during a minimal launch check.
Do not grant the helper the host's sandbox by inheritance. The test trusts
the unchanged local build and the driver. Only the driver observes process
status. A timeout or unexpected exit fails the run.

Each [helper](../../tests/macos/recovery/fixture.c) runs one compiled Rust
fixture with no document IPC. It signals readiness before delivery for a
load or after painting for idle. The host can then exercise another tab,
stop or replace work before releasing the child. A matching nonzero exit
is required before the driver acknowledges loss. No signal targets a PID.
The CPU and file limits and a peak-memory check at readiness supplement
the driver's deadline. This is a lifecycle test with trusted inputs and
does not demonstrate resource containment.

The [test attachment](../../tests/macos/FixtureLifetime.swift) gates one
queue request. Missing preparation reaches Rust's existing ticket check.
Idle loss targets a weak page and the exact successful delivery, independent
of URL and subsequent scroll events. A new submission supersedes the
attachment even if that submission later fails. The host still prepares
its own successful scenes. No helper bytes become a frame. This proves
neither production crash recovery nor safe handling of external documents.
The [manual snapshot policy](024-offline-profile.md) remains in force.

[ADR 297](297-selection-notice.md) checks the actual notice frame after selection when the returning tab has failed.
