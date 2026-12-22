# 088 · Retire a packaged render in progress

**Offline development · 2026-12-22 · M4 · A03, B13, S02–S03**

The [packaged check](083-packaged-renderer.md) originally held a completed
reply across Stop. The [review](086-production-launch.md) identified the
gap between ignoring a reply and terminating the work. Waiting for XPC
invalidation alone cannot interrupt a synchronous request handler.

## Ownership

Give the disposable job a [private pipe](../../crates/platform-macos/Renderer/Lease.swift).
The client keeps the only write end. The service requires a read-only
FIFO and receives no data on it. Close the writer on Stop or when the
client operation finishes. Never give the app a PID to signal. Only the
launcher may stop its own unreaped child. This costs another descriptor
transfer per operation. Do not infer provenance from the descriptor type
or replace sender authentication with this signal.

The request carries the client's absolute monotonic deadline. Reject
expired values and any later than five seconds from receipt. The launcher's
[transfer checks](../../crates/platform-macos/Renderer/Launcher/Transfer.h)
observe closure during bounded writes, reads and exit checks. The same
deadline covers the response pipe and final comparison. An expired
transfer cannot acknowledge cancellation. Cleanup retains ownership
through wait4 even if it outlasts the deadline. A deadline is a publication
limit, not proof of cleanup latency.

## Evidence

Use a one-way notice on the verified connection after the complete raster
request and EOF have been sent. The active-stop case retires the provisional
read on the main actor and closes the pipe while the launcher awaits the
raster. Require the same launcher, observed EOF, a successful kill of that
specific child, matching signal status at reap, resource checks and a
bodyless acknowledgement. A normal exit racing the kill fails this case.
Do not emit a frame even if some bytes reached the launcher before Stop.

The notification does not prove where the guest was in decoding or paint.
Keep the separate [paint checkpoint](071-paint-checkpoint.md), process-loss
testing, descriptor review and public gates open. [Recovery](#recovery-on-the-same-service)
was added in revision 0.57.

## Loss of the only writer

A cooperative Stop does not show what happens when its owner exits.
The [standalone control](../../tests/packaged/Owner.c) uses a process
that owns the last writer and exits without sending a cancellation
message. Retain the ordinary data pipe's opposite end in the driver.
This keeps a short read or broken pipe from satisfying the test. A full
request cannot fit in the undrained pipe and a single byte cannot finish
a frame. Require both transfers to retire on the independent EOF.

For the final case run the packaged C launch path with a private synthetic
tool. Close the caller only after the complete request. Demand the real
reap acknowledgement and a subsequent ECHILD for the owned PID. This
isolates pipe lifetime from XPC delivery. The test does not reproduce a
macOS app crash or establish XPC invalidation ordering.

## Recovery on the same service

Relaunching the service costs more than the five-second limit
([ADR 049](049-launch-study.md)), so recovery must reuse it. Consume
admission before each generation starts and restore it only from two
facts: the launcher's confirmed reap and the client's bodyless receipt.
A timeout, a rejected reply or a lost connection leaves admission spent.

Number operations 1–3 for the first document and 4–6 for the second.
Both ends derive the headers independently from the signed template.
The alternative of resetting the counter would make an old raster reply
valid for the new document. Reject any repeated child PID in either
generation. The exported progress object refers weakly to the first job,
which avoids a connection cycle and drops notices for a retired job.

The check allows exactly one recovery. A general session needs an
unbounded monotonic document counter in place of the fixed table.
