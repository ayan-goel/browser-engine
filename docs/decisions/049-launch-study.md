# 049 · Can a dedicated XPC launcher retain single use?

**Offline assessment only · 2026-12-21 · M4 · A03, S02–S03, R08–R09, V03**

The [one-shot service](../progress/2026-12-21-launcher.md#one-shot-signed-renderer) takes about
10 seconds to restart. Keeping its interpreter alive would share native
process state between documents. Raising the five-second deadline would
hide a launch cost. Instead, keep just one trusted launcher for the duration
of a separate, synthetic test. Give each render a new child and new pipes.

## What Apple supports

- [XPC services](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingXPCServices.html)
  have their own sandboxes. The background client and launcher each have
  only App Sandbox under different test identifiers.
- [Sandbox inheritance](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html)
  applies to a child created by `posix_spawn`. It conveys the parent's
  static sandbox rights. Only the launcher spawns the tool. Inheriting
  from the reader or broker would expose the wrong authority.
- [Embedding a helper tool](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app)
  specifies exactly App Sandbox and `com.apple.security.inherit` for
  the tool. Put it inside the launcher's MacOS directory. Sign inside out
  with the hardened runtime, check exact entitlement dictionaries and
  verify the nested signatures. Ad hoc signatures are for local use only.

## Study boundary

In the original study one client sent serial operation numbers. The launcher constructed
the fixed request internally. It passed one operation argument, an empty
environment and private stdin and stdout with other descriptors closed or
redirected. The [study entry point](../../tests/launch-study/worker.rs)
uses [the same limits](../../crates/protocol/src/bin/fixture-worker/limits.rs)
and [embedded interpreter](039-wasmi.md) for exactly one v2 raster. No
browser, broker or native rendering path is present. Later controls use
signed synthetic resource files and a local test listener. The client compares every byte with the existing fixture oracle.

The target SDK labels the interfaces in `libproc.h` private. Avoid copying
the [standalone supervisor's](035-worker-limits.md) query into this study.
Use Darwin `getrusage(RUSAGE_SELF)` for live peak checks in the trusted
wrapper and `wait4` for the launcher's independent final check. A peak
above 256 MiB or a missing reading invalidates a frame. This adds a monitor
thread and measures peak bytes, including brief excursions that periodic
RSS samples could miss. Live termination relies on the wrapper getting
scheduled. The independent peak check is available only after exit.

## Full-size pipe writes

Revision 0.18 extends the original single-write experiment. The child
reads through EOF before producing output. Send the complete input in
a nonblocking loop and close the writer before reading. Blocking writes
could stall the launcher indefinitely if a child stops consuming input.
The tradeoff is that future bidirectional streaming would need different
scheduling. The fixed input, cancellation control and output oracle remain
independent of content supplied by the client.

## Styled fixture replay

Revision 0.19 adds a second tab and three fresh workers for one document.
Generate each message at build time through the same assembly and codec
as the supervised pipe tests. The client sees the expected replies.
The launcher receives the requests and expected lengths in its signed
resources. Only the launcher determines the operation and mode. Replaying
fixed requests keeps arbitrary content out of this experiment. It cannot
demonstrate live resource selection or an independent rendering oracle.
The separate [comparison](../../crates/protocol/tests/support/color.rs)
uses the engine directly to verify the native reference pixels and link.
[ADR 062](062-renderer-requests.md) replaces selection by number for these
three rows with exact signed packets sent by the client.

## Cross-tab storage control

Revision 0.21 tests [ADR 039](039-wasmi.md) under inherited App Sandbox.
Create one empty marker in the launcher's own test container after the
first tab finishes. Require its exact name and native readability in each
of the second tab's workers before and after every probe. The build
provides the fixed local container and UUID. No page or client selects
a path. The signed test tool contains a second module with the dedicated
denial export. The normal rendering module still has no such export.
This increases the test executable size and timed work. Remove only a
marker the launcher created exclusively, including on client invalidation.
Do not infer native container isolation from guest refusal.

## External access checks

Revision 0.22 uses a [local driver](../../tests/launch-study/check.py)
to own a fresh temporary directory and loopback listener throughout the
run. The launcher uses the same Swift operations as the unsigned Swift
control. The tool uses the same Rust operations as the unsigned Rust
control. No payload is transferred. Embedding only these temporary
coordinates at build time keeps the XPC and worker interfaces unchanged.
The checks add latency, so keep the earlier timing series separate. A
closed port, missing file or timeout invalidates the evidence. No test
request can choose these paths or ports.

## What remains open

A launcher and its children share sandbox authority and may share container
metadata. A native compromise can still threaten that state. Do not infer
[storage denial](038-renderer-storage.md) from distinct PIDs or matching
frames. The initial study trusted its temporary build and launcher.
[ADR 050](050-launch-identity.md) adds runtime signing checks within
that assumption. The original study exercises one cancellation before
input. [ADR 071](071-paint-checkpoint.md) adds a separate stop during
a suspended fill. Caller loss during painting, overlapping tabs and
launch after launcher failure remain open. The existing one-shot
test and [public gates](../gates.md) remain required. See the
[measurements](../progress/2026-12-21-launcher.md#offline-launch-study).
