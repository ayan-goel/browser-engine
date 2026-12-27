# 291 · Three dedicated pipes per script study child

**Offline study · 2026-12-27 · M5 · J01–J03, S01–S03, V01–V04**

The [worker](275-inline-worker.md) lowers its file descriptor limit
before readiness. That prevents new opens but leaves inherited handles
intact. The [Rust driver](277-inline-pipeline.md) previously depended on
every unrelated descriptor already being marked for closure at exec.

## Launch

Use the broker's [spawn pattern](../../crates/broker/src/ipc/launch.rs)
in the test owner. Give the worker and [identity verifier](286-inline-identity.md)
separate standard input, reply and diagnostic pipes, an empty environment
and the root directory. Require distinct source numbers above standard
error. Duplicate the three sources into place. On Darwin select close
by default. On Linux with glibc close from descriptor three after the
mappings. Refuse any failed setup or unsupported platform. The verifier
gets immediate input EOF and must exit successfully with silent outputs.

The test driver is the only waiter. Refuse automatic child reaping or
a different child signal disposition before spawning. Keep the positive
child number under one wait owner. Use a [measured wait](287-inline-usage.md)
for results and check for a live, unreaped child before sending a stop.
Consume the wait on cleanup. Never signal after terminal status or
lost wait rights.

This adds a small platform binding to the test driver. Explicit mappings
avoid enumerating open paths, guessing a highest descriptor or changing
the parent's unrelated handles. The verifier and worker start separately
and have no pipe to one another.

## Controls and limits

Create an extra pipe and make its writer inheritable. A nonblocking
read must first report a live writer. Launch the fixed system echo
control with the same mapping, close the parent's writer and require
EOF on the extra pipe. Only then send four bytes and require their exact
return through the dedicated pipes. Early child exit cannot pass both
observations. The control uses no document or personal file.

Keep the separate Python driver's close-on-launch check. Neither
driver authenticates the worker's sender or proves a production
sandbox launch. No change to browser packages, public access, the
first trial or entitlements.

See [checks](../verification/script.md#inline-pipe-inheritance)
and [results](../progress.md#inline-pipe-inheritance).

[ADR 292](292-inline-streams.md) also checks all three standard endpoints in the worker before readiness.
