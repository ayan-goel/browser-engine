# 228 · One supplied document in a disposable worker

**Experiment · M5 · A03, J01–J03, S01–S03, R08, V01 · 2026-12-23**

Every script page so far is compiled into the [worker](023-script.md).
Study the smallest runtime input that still exercises delivery, parsing,
execution and paint. Build on the [native job reservation](224-vm-queue.md)
because the ordinary worker cannot bound its queue before allocation.

## Input

The [supervisor](../../tests/offline-document/supervisor.py) starts one
child per document and sends a 16-byte header plus 1 to 16,384 bytes of
HTML over stdin. The header names `DOC1`, the document, operation one and
the exact length. The document must equal the canonical nonzero number
in the child's arguments. The [worker](../../tests/offline-document/document.rs)
waits for EOF and checks UTF-8 before it parses anything or creates a VM.

The [vocabulary](../../tests/offline-document/policy.rs) admits one fixed
paragraph, then classic inline scripts made from 24 words, plain text
literals, digits and a few operators. The engine's own parse must
produce exactly the approved scripts in order. A mismatch or any other
word refuses the whole document before execution. The VM receives no
fetch, form or file binding. This filter describes test programs. It is
not a sandbox and its acceptance says nothing about arbitrary JavaScript.

## Output

Run scripts in order with a job checkpoint after each, then drain virtual
timers. An unhandled rejection is terminal even if a handler arrives
later, which is stricter than a browser. Paint once and drop the VM
before writing. The reply is `PIX1`, the same document and operation, and
128,000 opaque RGBA bytes. The supervisor accepts it only after EOF on
both outputs and exit 0 within two seconds of launch. A surplus byte,
any stderr byte, output from a failed child or a retired document number
is refused. Kill and reap the child on every path before another starts.

[ADR 253](253-script-engine.md) updates the engine under this study and seals
the same globals. Its programs and expected frames did not change.

## Alternatives and limits

Adding a mode to the ordinary worker would put runtime source one
argument away from the app. An overlay costs a separate VM build per run
but leaves the shipped tree unchanged. Reusing the
[session messages](098-script-session.md) would permit a second operation
that this question does not need. A general JavaScript filter would
suggest a safety property that only confinement can supply.

The child has the supervisor's own operating system access on Linux.
Empty environment and closed descriptors are not isolation. The Mac path
in the [runner](../../tests/offline-document/run.sh) adds the existing
signed sandbox controls but has not been run. The supervisor bounds time
and output, not resident memory. Keep S1–S3 open. Revert this directory
and its documentation without changing Cargo inputs or the browser.
