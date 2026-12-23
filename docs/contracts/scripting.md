# Script experiments

**M5 component experiment.** The [script worker](../decisions/023-script.md)
accepts only compiled case names. The [MDN form](../decisions/080-offline-page.md)
and [MDN tiles](../decisions/084-mdn-delegation.md) run with synthetic input.
[Fixed sessions](../decisions/098-script-session.md) return one frame per task.
A separate test supervisor kills and reaps stalled children. Test QuickJS
limits and denial probes before interaction fixtures. No reader linkage,
runtime document input or public script mode.

**Fixture DOM edits.** Keep detached nodes addressable only by the original
document until teardown. Check cycles, subtree depth and arena budgets before
changing either parent. Bound cumulative new names, attribute values and
replacement text to 1 MiB of UTF-8 per document, including detached edits.
Signal dirty rendering on tree, attribute and text changes.

**Fixture interactions.** After parsing one compiled document, run classic
inline scripts in document order. Ignore external and module scripts.
Dispatch synthetic events over a fixed ancestor path. Drain promise jobs
before the next timer and re-render dirty content at task boundaries.
Replacing the test document retires its VM and callbacks before the next load.
For the mid-timer case only, permit a fixed one-byte signal from the running
callback. The supervisor must kill and reap its own worker before opening the
replacement, reject any other output and check fresh pixels and empty queues.
The signal carries no page data or authority.

**Virtual timers.** Follow the [compiled timer contract](../decisions/205-timer-turns.md).
Both setters forward arguments and share handles. Either clear function
can remove an interval during its own callback. Rearm surviving intervals
after the callback and before jobs. A zero interval uses a separate turn
for every firing. Refuse unsafe deadlines and stop before turn 1,001.

**Fixture submissions.** In the compiled case only, support text input
values, cancelable requestSubmit and UTF-8 URL-encoded GET and POST to
`fixture://reader/submit`. Resolve GET fetch only to `fixture://reader/data`.
Drop fragments. Reject other paths, origins, options and methods locally.
Limit cumulative text input edits and each encoded form to 8 KiB,
with at most eight submissions per document. Keep request comparisons
inside the worker and discard all data on replacement. Even a mismatched
request must fail silently with a fixed status. Reopening the form fixture
requires a new explicit test action to submit.

**Fixture job accounting.** Keep the combined timer and reaction admission
check and per-checkpoint job limit. Also stop the fixture on more than 1,000
timers plus observed unfulfilled promises, including async functions.
Treat this as a conservative secondary limit. It cannot prevent every
VM-internal enqueue. Arbitrary script inputs remain disabled.
