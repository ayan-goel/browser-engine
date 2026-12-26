# 224 · Native job reservation in a disposable QuickJS build

**Experiment · M5 · J02, S03 · 2026-12-23**

[ADR 034](034-job-admission.md) measured more than 1,000 internal
jobs before the next interrupt. A polling callback can block dispatch
but cannot stop allocation at entry 1,001. Study the actual insertion
point in QuickJS-NG without editing the shared Cargo registry,
the ordinary script worker or the browser.

## Reproducible overlay

[Prepare](../../crates/script/reserve/vm.py) a fresh tree with the
two archive digests in the existing lock. Use the same regular-file
checks as the [source inventory](../../tests/audit-scope/sources.py).
Apply exact, single-occurrence edits to private copies of the sys and
core wrappers. Only those two copies change from registry to path
sources in the temporary lock. Check every other field and package,
then use Cargo offline and locked. The [runner](../../tests/job-admission/run.sh)
destroys its own copies at exit. No library update, registry change
or patch in the shipping path. Recheck all source locations, licensing,
ABI and ownership on any version change.

## Current source

[ADR 253](253-script-engine.md) moved this patch to rquickjs-sys 0.15.0,
which bundles upstream commit `70aaed7`. The insertion, dispatch and poll code
is the same text as before. One new caller, for dynamic import, uses the same
insertion function. The runtime is still zeroed on creation. The study opens
one VM with the stack hooks that pages no longer have, so that it can still
prove the native ceiling without the older counters.

## Queue ownership

QuickJS allocates a zeroed runtime. Each owns its list, live reservations,
timer count and terminal refusal bit. Before allocating a JSJobEntry,
check the combined ceiling and reserve the job. Refund on failure,
including refusal during allocation. Release on unlink before calling
the job. The remaining reservations die with the runtime. A timer
resizes the same capacity before insertion and returns it on cancellation
or one-shot dispatch. An interval keeps its charge during its callback.
The original exposed registration and promise observer limits can still
refuse earlier. A task may have unsettled reactions but no native jobs.

[The accessor](../../crates/script/reserve/queue.c) can count actual
linked entries independently, bounded at one excess entry. A small
[Rust binding](../../crates/script/reserve/context.rs) uses the live
context only while it owns the runtime lock. No pointer crosses into
JavaScript. Calls allocate nothing and cannot invoke page code.
A limit refusal is terminal even when JavaScript catches the exception
or an internal enqueue caller ignores it. Check before starting another
task, after the synchronous body and after each job. The C dispatch
path also refuses before unlinking the next entry. No native caller
may infer success from a caught exception. The existing task deadline
and independent process watchdog remain mandatory.

## Refusal review

A review for [ADR 228](228-offline-document.md) found no route past
1,000 linked entries. It found two ways to run past a refusal. Some C
callers drop the enqueue error, so a script kept running after entry
1,001 until its body ended or the deadline fired. Fulfillment also drops
a reaction when its entry cannot be allocated. A script that then freed
the heap finished with success and one job missing.

Record the first reason, capacity or heap, and force the next VM poll to
raise an uncatchable interruption. Straight-line code before that poll
can still run, and its task can never succeed. An interruption costs any
partial diagnostic the script might have written. Letting the body finish
would keep that at the cost of up to 100 ms of refused work.

The older counters are not a substitute. Species results plus awaits, or
a counter refunded through a function taken from `CallSite`, reach
1,998 and 5,500 queued jobs in the ordinary worker without a refusal at
enqueue. [Three cases](../../tests/job-admission/cases.rs) cover both
routes and the lost reaction.

## Limits

The [study](../verification/script.md#native-job-reservation) runs
only compiled programs. It does not authorize arbitrary local files,
script delivery to the reader, dynamic imports or public scripting.
[ADR 235](235-local-file.md) later adopts this same patch for one
separate worker. The ordinary worker still does not use it. A
list bound does not establish process confinement or bound every
allocation elsewhere in the VM. The ordinary dependency continues
to exhibit the measured overshoot. Keep S1–S3 open. Revert this
opt-in directory and its documentation without changing Cargo inputs.
