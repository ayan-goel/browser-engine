# 023 · Compiled scripting experiments

**Adopted for M5 components · 2026-12-21 · J01–J03, S01–S04**

[ADR 013](013-one-engine.md) permits QuickJS. Keep it in a separate development
binary with no dependency from the browser. Use named, project-authored cases.
[ADR 080](080-offline-page.md) and [ADR 084](084-mdn-delegation.md)
permit two cases to embed pinned, reviewed MDN pages.
No path accepts document bytes, source, URLs or callback handles from the reader.
A case returns a fixed status to the supervisor. The
[mid-timer test](../progress/2026-12-21-script.md#navigation-during-a-timer) adds one fixed
byte to synchronize cancellation without sending page data.
[ADR 098](098-script-session.md) adds fixed inputs and frames for four cases.
[ADR 218](218-script-catalog.md) adds a fifth. Process replacement discards
the entire heap and all roots. This costs process startup per document but keeps
a crashed VM and stale callbacks out of the parent.

Pin MIT-licensed [rquickjs](https://github.com/DelSkayn/rquickjs) 0.15.0 and
its locked sys crate (bundled QuickJS-NG commit `70aaed7`, MIT, see [ADR 253](253-script-engine.md)). Its public single-job
step lets Rust stop at the checkpoint ceiling. Version 0.15 exposes a drain
instead. Use the standard allocator for the VM limit, no loader, async executor
or native IO bindings. Require the C compiler and rerun budget, crash and
target sandbox checks on updates. A native dependency adds memory safety and
supply chain risk. This experiment grants no distribution clearance.

Use one clock deadline per task including all jobs. Cap a checkpoint at 1,000
VM steps and a timer drain at 1,000 turns, even for self-rescheduling work.
Charge exposed timer and promise registrations together before enqueue.
An unsettled reaction occupies capacity until invoked. This conservative
policy can reject a long sequence of otherwise cheap work. QuickJS does not
expose native queue length. Wrapping the fixture API cannot establish a hard
pre-enqueue bound on arbitrary internal jobs (such as async functions).
[ADR 034](034-job-admission.md) adds a conservative observer alongside
this check. Keep arbitrary inputs disabled pending VM-level admission
and further review.

A separate supervisor allows two seconds for process startup, native work
and teardown combined, then kills and reaps the child. VM interruption alone
cannot stop a stalled host callback. Test the signed worker's App Sandbox
against synthetic files, a synthetic profile and a controlled loopback socket.
This provides sampled isolation evidence only. No production mode is enabled.
