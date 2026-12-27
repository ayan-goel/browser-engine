# 292 · Inspect standard streams before inline readiness

**Offline study · 2026-12-27 · M5 · J01–J03, S01–S03, V01–V04**

The [driver](291-inline-pipes.md) supplies dedicated pipes. The
[worker](275-inline-worker.md) also checks its own endpoints before
announcing readiness. A descriptor limit does not tell a worker
whether its standard streams are files, devices or pipes.

## Check

Use fstat and F_GETFL on borrowed descriptors. Require FIFO type,
blocking mode and the expected access direction. Standard input
must be read-only and both outputs write-only. Fail silently with
the existing mismatch status 15 on a failed inspection or any other
combination. This happens after parsing launch fields and before the
confinement checks, any protocol bytes or the VM. A matching set of
pipes still requires every existing confinement check.

This costs two metadata calls per accepted endpoint. Repairing a flag
could modify a shared open file description. Reject instead. FIFO
type alone cannot distinguish named and anonymous pipes, establish
that the two outputs are separate or identify a sender. The parent
still owns the private mapping and the remaining launch checks.

## Evidence

Replace one stream at a time with the null device, the wrong pipe end
or a nonblocking pipe. Supply no page data. Require the mismatch exit
and no captured output. On Linux a separate run with three proper
pipes must reach the sandbox refusal at status 20. On the Mac run the
negative cases against the signed study worker before its ordinary
synthetic pages. Test file and socket types with synthetic mode bits
without opening a socket or reading a file.

No changes to the picked-file worker, browser, public loading or
first trial. See [checks](../verification/script.md#inline-stream-checks)
and [results](../progress.md#inline-stream-checks).
