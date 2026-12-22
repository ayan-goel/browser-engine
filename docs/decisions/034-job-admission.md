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

**Open gate.** Creation is neither an enqueue event nor a veto. A running
task may enqueue work before the next check. Internal jobs need not create
a promise. A universal pre-enqueue bound requires a separately reviewed VM
interface. Keep arbitrary input and public scripting disabled.
