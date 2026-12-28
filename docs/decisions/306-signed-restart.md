# 306 · Restart the same offline app after worker and host loss

**2026-12-28 · M2, M4 · B5, B13, A01–A03, S02–S03, V01**

[Signed tab recovery](074-tab-recovery.md) exercised loading and idle
loss with a separate pinned launcher for the final reload. An interrupted
service can lose its operation counter, so the page session refuses
to reconnect. Test an explicit restart of the same application and
its services instead of introducing in-process reconnection.

## One build, four launches

The [driver](../../tests/live-path/native.py) verifies the signature
and five roles before starting and after each launch. Keep one full
CodeDirectory digest, four nested pins, the same build UUID and the
same identifiers. Only the offline compiled-reply variant runs these
[checks](../../tests/live-path/native/RestartChecks.swift).

1. An unplanned part ends the broker child during a replacement.
   Navigate a sibling to a bundled guide. Return to the old title,
   address and failure without replaying the request.
2. Reopen the same build and request the fixture explicitly. End
   the host without normal cleanup while the committed page is idle.
3. Recover explicitly again. Begin a new load, wait for its image
   request and end the host while that request remains pending.
4. Start once more. Require the start page, no automatic requests,
   an empty reopening history and one successful manual navigation.
   Close normally and require all document receipts to be gone.

Each launch requires a fresh start before any request. Accept the two
abrupt exits only with their distinct exit codes and exact phase lines.
Check for remaining programs by the escaped package path. Treat a
process-list error as a failed check. The extra launches cost time,
but a different build could mask an identity-specific startup problem.

## Scope

The host exits itself. No process is selected for a signal. Checking
the path after exit cannot establish a departed worker's resource
usage or the precise instant of termination. The held request is observed
at dispatch. The [separate active Stop checks](../verification/renderer.md)
cover work in the renderer. Keep the [signed profile tests](../verification/shell.md#signed-native-host)
for saved records. The restart harness uses no real profile, live
data, network permission or production application entry point.

See [reproduction](../verification/shell.md#trial-app-checks) and
[results](../progress.md#signed-restart-checks).
