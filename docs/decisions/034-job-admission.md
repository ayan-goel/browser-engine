# 034 · Secondary promise budget

**Adopted for compiled M5 cases · 2026-12-21 · J01–J02, S03**

Extend the [worker policy](023-script.md) without changing QuickJS or
rquickjs. The JavaScript counter still reserves one slot before each
exposed reaction or timer. Bind queue operations before fixture scripts
can replace them. Retain the independent 1,000-step checkpoint restriction.

The [Rust guard](../../crates/script/src/admission.rs) also observes
QuickJS-NG promise creation and fulfillment. Count outstanding creations
plus timers against 1,000. Check timer growth before insertion and release
on cancellation or dispatch. Never add the two counters together, since a
single reaction can also create a result promise. Remember the first
refusal outside JS. Interrupt on the next VM poll and check before starting
a checkpoint and after every job.

This catches bursts of async continuations and thenable assimilation that
bypass the exposed registration functions. Merely limiting checkpoint steps
allowed 1,000 continuations and a timer to run. Keeping only a promise count
would omit the independent protection for exposed registrations.

The pinned [QuickJS-NG header](https://github.com/quickjs-ng/quickjs/blob/v0.16.2/quickjs.h)
defines a void observer. It reports no fulfillment for rejections. Rejected
and abandoned promises remain charged for that VM's lifetime. Transient or
idle promises can exhaust this budget even without queued jobs. This costs
a Rust callback per hook event and may reject valid programs early.

## Timer dispatch

[ADR 205](205-timer-turns.md) retains this dispatch rule for timeouts
and keeps repeating timers charged during their callbacks.

A shift on each tick moves every remaining timer, even in a queue of
equal deadlines. Advance an index instead. Delete each reference before
calling the function and reuse the existing turn limit to bound the
number of consumed indices. At most 1,000 consumed and 1,000 live slots
can contribute to the indexed range. Charge only live callbacks to
both counters. The common nondecreasing case appends directly. Ordered
insertion and explicit cancellation can still move a suffix. This keeps
the stable order without a separate heap or cancellation index.

**Measured.** The [limit check](../verification/script.md#script-limits-in-bytes-and-time)
counts the entries in the VM queue when a task ends. Exposed registration
stops at 1,000. An internal burst reached 2,497 and a native `map` over
thenables reached 3,327 before the next poll. The worker then stopped
without running any of them. QuickJS polls every 10,000 calls or loop turns.

[ADR 224](224-vm-queue.md) separately tests a native reservation
before allocation in a disposable dependency copy. The ordinary
worker keeps this observer and its published limitations.

A [later review](224-vm-queue.md#refusal-review) queued 1,998 jobs by
combining both counters and 5,500 after forging refunds. Neither guard
refused. The checkpoint still stops after 1,000 dispatches, so up to
1,000 of those jobs can run before the task fails. Compiled fixtures use
neither pattern.

[ADR 253](253-script-engine.md) moves the engine to rquickjs 0.15.0 and removes
the stack hooks, which closes the forged refund for pages. The measured queue
limits of this observer did not change.

**Open gate.** Creation is neither an enqueue event nor a veto. A running
task may enqueue work before the next check. Internal jobs need not create
a promise. A universal pre-enqueue bound requires a separately reviewed VM
interface. Keep arbitrary input and public scripting disabled.
