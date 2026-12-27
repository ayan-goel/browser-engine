# 275 · One-shot script worker

**Offline study · 2026-12-27 · M5 · J01–J03, R03, R08–R09, S01–S04, V01–V04**

Continue the [inline handoff](274-script-handoff.md) in a separate
executable with no browser launch route. Run a fixed source snapshot
and paint once. Do not package this worker with the first trial.

## Entry

Use the [reserved VM](224-vm-queue.md) and [reviewed engine fixes](253-script-engine.md)
from digest-checked archives in a disposable tree. Reject both reduced
confinement features at compile time. The compiled fixture observer
alone cannot veto every enqueue. The picked-file protocol accepts a
different document class and carries input events, so it cannot serve
as a public opening.

The arguments are canonical unsigned decimal tab, document, device
width and height, scale, style mask and opening byte count. No URL,
filename or code in the arguments. Before readiness the worker must
pass the [confinement checks](../../crates/script/src/local/confine.rs)
including file and socket denials and lower its hard resource limits.
The two-second independent watchdog covers readiness, the complete
read including EOF, all tasks, paint and output. The worker emits no
diagnostic containing document data.

## Execution

Run only the [checked snapshot](273-script-document.md). The DOM
bindings expose no read or submit callback. Release the temporary
binding handle before page code. Execute each classic source and its
microtasks inside the reserved VM's existing limits. Fail the batch
on a throw, unhandled rejection or exhausted budget. Pending timers
do not fire. Drop the VM before computing styles and painting.

Apply the original inline style restrictions to the edited document.
Use no linked sheet or image loader. Render the first viewport with
the existing painter and bundled fonts. Limit document height to
1,048,576 CSS pixels and the reply to one 16 MiB RGBA surface.
An error can suppress a useful partial page. Accept that cost here
so the worker cannot publish an intermediate edit after a task fails.

## Frame

Use the [opening header](274-script-handoff.md#protocol) with tag BJF1
and the exact RGBA byte count in bytes 28–31. Compute the required size
from the trusted device dimensions. Compare the entire header before
allocation, require exact pixels and EOF, and keep pixels private until
successful process exit and a fresh generation check. No hit targets,
commands, timers, text, navigation or resources in the reply.

## Still open

The portable VM tests use only compiled synthetic inputs. The Linux
executable has no reviewed sandbox so must refuse before readiness.
A successful exit supplied to the test receiver does not prove which
process exited. A launch owner still needs to authenticate both pipe
ends, prove confinement on the exact signed Mac build, bind exit to
the right child, enforce cancellation and check that the host still
expects this view before publication. Public loading, script execution
on real pages and distribution remain off.

See [checks](../verification/script.md#one-shot-script-worker) and
[results](../progress.md#one-shot-script-worker).

[ADR 276](276-signed-inline-study.md) adds a separate signed Mac study with synthetic inputs only.

[ADR 281](281-inline-startup-timers.md) admits callbacks due at virtual time zero before painting. Later deadlines still retire.

[ADR 292](292-inline-streams.md) also checks all three standard endpoints in the worker before readiness.

[ADR 293](293-static-script-guard.md) checks for accidental inclusion of the script bindings in the static trial.

[ADR 294](294-inline-owner.md) adds a separate worker-side watch for loss of the parent or the reply reader.
