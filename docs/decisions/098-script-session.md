# 098 · Fixed inputs and frames for one script document

**Test only · 2026-12-22 · M5 · J01–J03, S02–S03**

J1 needs frames at task boundaries from the isolated worker, and J2 needs
a callback that native navigation can interrupt. The [worker](023-script.md)
returned one exit status per case, so neither could be observed outside it.

Add a `session` mode for four compiled fixtures. A [message](../../crates/script/src/wire.rs)
is 16 bytes and names a document, an operation and one of three actions:
open, run the fixture's one compiled input, or run one timer turn. The
reply repeats both numbers with flags and two counts. It may be followed by
exactly one 320 × 100 frame. No length, text, URL, coordinate or body can
be expressed. The [worker](../../crates/script/src/session.rs) paints after
the task and its promise jobs, and exits on a gap, a repeat or another
document. A failed task sends no frame.

The [host slot](../../crates/script/tests/host/slot.rs) accepts only the
outstanding operation of its current document. Document numbers never
repeat. Replacement first retires the number and pixels, then kills and
reaps the old worker. The Linux test, the signed Mac check and the
[native test](../../tests/macos/script/ScriptStage.swift) compile the same
decoder and slot, so the Mac test cannot pass on a looser rule.

The host code lives under `tests`. Browser.app links none of it and
bundles no worker. The native test shows frames in a view of its own
beside a real `ReaderWindow` and follows that reader's commits. This
proves document lifetime and shell response. It is not a product
integration and grants no scripting to the reader.

**Rejected.** Sending page input would open the path this gate keeps shut.
Returning frame hashes would hide the late frame that the test must refuse.
Connecting the worker to ReaderPage would put a script route in the app
before public scripting is approved.

[ADR 218](218-script-catalog.md) adds a fifth session under this
same message and lifetime contract.

## Heap measurement scope

Revision 0.69 keeps the measured list rooted at all times. Its nodes
point only to earlier nodes. An automatic cycle scan cannot reclaim any
of them. In these two compiled allocation probes only, set the
[cycle collection threshold](https://docs.rs/rquickjs/0.14.0/rquickjs/struct.Runtime.html#method.set_gc_threshold)
to the maximum and let VM disposal reclaim the graph. Read final heap
usage after the first allocation failure instead of walking the growing
graph between batches. Require a live total in the last MiB of the real
64 MiB allowance. Do not report an early refusal as a successful test.

This isolates allocator exhaustion. It does not measure automatic cycle
collection latency. The ordinary VM, other cases and all page sessions
keep their original collection policy, admission and execution limits.

## Timing a terminal error

Revision 0.72 checks the deadline and admission as soon as a callback
and its exception extraction return. If it succeeded, the original
deadline still governs every promise reaction. If it failed without a
message, the worker calls rquickjs
[`memory_usage`](https://docs.rs/rquickjs/0.14.0/rquickjs/struct.Runtime.html#method.memory_usage)
only after this check. The locked implementation calls
`JS_ComputeMemoryUsage`, which traverses the VM object list even when
the caller only needs allocator totals.

A late callback cannot start that scan. A scan on a timely error can
only choose a terminal failure status. It runs no script, drains no job,
and authorizes no frame. Counting the walk as script execution could
misclassify a full heap under contention. Enlarging the task deadline
would also allow longer successful scripts. Keep 100 ms, the independent
two-second process watchdog and the existing full-heap assertion.
If the watchdog fires, report the termination regardless of diagnosis.
