# 288 · Stop during an inline opening

**Offline study · 2026-12-27 · M5 · J01–J03, S02–S03, V01–V04**

The [handoff](274-script-handoff.md) checked readiness before writing
and the [driver](277-inline-pipeline.md) could retire a complete reply.
A single write of the whole document could continue through repeated
short writes without checking for a stop.

## Sender

The synthetic sender can now consult the owner with the number of bytes
accepted so far. Check before every write, before flushing and after
the flush. Split the HTML into 4 KiB slices. That bounds unchecked
progress to a sixteenth of a maximum body per call at the cost of
more writes. Complete only the outstanding part of a slice on a short
write. Fail on an interruption, zero progress or an impossible count.
Never offer a receiver for a canceled opening.

The check cannot interrupt an already blocked system call or recall
bytes already sent. Keep the independent owner deadline and current
generation check. Closing a writer after delivering all bytes could
let a worker finish even if the sender discarded its receiver.

## Signed process case

Pad a synthetic response after its last script. Stop exactly after
the header and 4 KiB of HTML. A complete script fits inside that prefix,
but the worker still needs the full body and EOF. Retire the broker
document and pass the still-open writer back to the owner. Closing it
first would let a truncated request cause an ordinary refusal and
would not demonstrate forced termination.

Require SIGKILL on the owned worker, no reply or diagnostic bytes and
[measured terminal usage](287-inline-usage.md) within the existing
deadline. Check a fresh delivery afterward. The test controls the
write boundary without relying on sleep or scheduling. It makes no
claim about when the kernel delivered the prefix to the reader.

This checks cancellation during delivery only. It adds no browser
command, network input, permission or change to the first trial.

See [checks](../verification/script.md#stopping-an-inline-opening) and
[results](../progress.md#stopping-an-inline-opening).

[ADR 289](289-frame-stop.md) extends the cancellation study to partially read replies.
