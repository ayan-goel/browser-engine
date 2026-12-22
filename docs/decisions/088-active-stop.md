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
testing, same-service recovery, descriptor review and public gates open.
