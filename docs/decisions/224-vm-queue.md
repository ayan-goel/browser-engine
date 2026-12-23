# 224 · Native job reservation in a disposable QuickJS build

**Experiment · M5 · J02, S03 · 2026-12-23**

[ADR 034](034-job-admission.md) measured more than 1,000 internal
jobs before the next interrupt. A polling callback can block dispatch
but cannot stop allocation at entry 1,001. Study the actual insertion
point in QuickJS-NG 0.16.2 without editing the shared Cargo registry,
the ordinary script worker or the browser.

## Reproducible overlay

[Prepare](../../tests/job-admission/prepare.py) a fresh tree with the
two archive digests in the existing lock. Use the same regular-file
checks as the [source inventory](../../tests/audit-scope/sources.py).
Apply exact, single-occurrence edits to private copies of the sys and
core wrappers. Only those two copies change from registry to path
sources in the temporary lock. Check every other field and package,
then use Cargo offline and locked. The [runner](../../tests/job-admission/run.sh)
destroys its own copies at exit. No library update, registry change
or patch in the shipping path. Recheck all source locations, licensing,
ABI and ownership on any version change.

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

[The accessor](../../tests/job-admission/queue.c) can count actual
linked entries independently, bounded at one excess entry. A small
[Rust binding](../../tests/job-admission/context.rs) uses the live
context only while it owns the runtime lock. No pointer crosses into
JavaScript. Calls allocate nothing and cannot invoke page code.
A limit refusal is terminal even when JavaScript catches the exception
or an internal enqueue caller ignores it. Check before starting another
task, after the synchronous body and after each job. The C dispatch
path also refuses before unlinking the next entry. No native caller
may infer success from a caught exception. The existing task deadline
and independent process watchdog remain mandatory.

## Limits

The [study](../verification/script.md#native-job-reservation) runs
only compiled programs. It does not authorize arbitrary local files,
script delivery to the reader, dynamic imports or public scripting.
The extra C code and native binding need review before adoption. A
list bound does not establish process confinement or bound every
allocation elsewhere in the VM. The ordinary dependency continues
to exhibit the measured overshoot. Keep S1–S3 open. Revert this
opt-in directory and its documentation without changing Cargo inputs.
