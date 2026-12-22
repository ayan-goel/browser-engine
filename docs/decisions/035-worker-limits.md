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
persistent state. The [two-launch probe](../verification.md#signed-fixture-worker)
demonstrates this limitation. It must remain outside document IPC.
Require independent storage isolation before admitting public documents.
