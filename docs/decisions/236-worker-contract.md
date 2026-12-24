# 236 · A revised launch and shutdown contract for workers

**Accepted for both workers · 2026-12-23 · M4, M5 · A03, S01–S04 · Offline only**

Ayan accepted option B for the renderer and the broker on 2026-12-23 at
7:37 PM ET, with the [residual risk](#residual-risk) below. The question
and answer are [Q1 of the first load list](../first-load.md#answers-from-ayan).
It allows building and testing this launch offline. It does not turn on
public browsing, grant any permission or approve a network child.
[What was built](#as-built) differs from the study in a few named ways.

[ADR 184](184-service-contract.md) found no documented macOS service that
gives all three current requirements for one worker: the system selects
the approved image before entry, each operation gets a fresh process and
the parent gets that process's final status and usage. Ayan approved
designing and testing a revision offline. This record changes no launch
path and closes no gate. The text up to
the evaluation is the study as proposed.

## Options

| | A · System binding | B · Hold, confirm, release | C · Managed service |
| --- | --- | --- | --- |
| Mechanism | Foundation launch requirement ([ADR 104](104-launch-binding.md)) | Direct spawn, held before entry, checked by the parent | App XPC service holding the engine ([ADR 169](169-xpc-raster.md)) |
| Requirement given up | Forced stop and usage per worker | System enforcement of identity before entry | Fresh process, stop and usage |
| Swapped or wrongly signed image (A03, S04) | Refused by the kernel | Refused by the parent, normally before entry | Peers checked per message only |
| Worker that ignores Stop (S02, S03) | Can keep running with page bytes. The parent can only quarantine it. | SIGKILL with matching terminal status | No supported stop |
| Stale state between pages (S01, S02) | Fresh process | Fresh process | Process may be reused |
| CPU and peak memory (S03) | Cumulative over children | Per worker, after exit | None |
| Oldest macOS | 14.4 | 14.0 APIs, only 27.2.1 tested | 14.0 APIs |

Recommend **B**. The threat that needs containing is hostile page content
in an approved worker. A weakens the control that stops it. B weakens
the control against a replaced file, and that file still receives nothing.
C loses the disposable worker entirely. Keeping the current contract is
also possible. It leaves public loading blocked until Apple offers more.

## Contract

Replace "the system selects the approved image before entry" with
"no worker receives page bytes, an address, a descriptor beyond its two
pipes and null stderr, or any other authority until the parent has
confirmed its image". Every other requirement stays. In order:

1. Reserve a slot. Spawn suspended with close-by-default descriptors, an
   empty environment and fixed arguments. The parent is sandboxed and
   the child inherits that sandbox.
2. Watch the child for exec, fork and exit before any check.
3. Check the running process, not its path, against one sealed rule:
   role identifier, exact CodeDirectory hash and signing team.
4. Refuse if the check fails, an event arrived or the child has written
   anything. Otherwise resume it.
5. Send one request bound to a fresh operation number, nonce and deadline,
   only if the caller's lease is live and no event has arrived.
6. Accept one reply with the same ticket. Publish it only after EOF, exit
   zero, usage within limits, a live lease and an unexpired deadline.
7. On any refusal, Stop, expiry or caller loss, send SIGKILL and reap.
   Free the slot only on terminal status. Lost wait rights, a late exit
   or missing usage closes admission for the service.

Refusals are final. No retry, no fallback to an unchecked launch. For the
broker an operation here means one document's child. Wire 3 keeps its own
sequence for the requests inside it.

## Who guarantees what

| Guarantee | Source |
| --- | --- |
| Fresh process, held before user code, only the listed descriptors | Operating system, through spawn flags |
| Same sandbox as the parent for any image, approved or not | Operating system |
| PID cannot be reused before the parent reaps | Operating system, while the parent is the only waiter and automatic reaping is off |
| Status, CPU and peak memory describe that worker | Operating system, from the same wait |
| EOF to both sides when a process dies | Operating system |
| Image matches the sealed rule | Parent, using the Security framework on the live process |
| No bytes before confirmation, one operation, ticket match, deadline | Parent |
| Forced stop, slot retention and closed admission | Parent |
| Prompt exit if the parent itself dies | Approved worker only, through a pipe watcher and its own alarm |

## Residual risk

- **Code before confirmation.** The hold is not exclusive. Another process
  running as the same user can resume the child early. An unapproved image
  could then run inside the parent's sandbox, without page bytes or
  extra descriptors, until it is killed. It could still use CPU, services
  that sandbox allows and the parent's own container. The study did
  not probe those from an unapproved image. A future broker service with
  network permission would pass that permission to its child too, so this
  risk is larger for the broker than for the renderer.
- **Someone who can replace files in the app.** They can usually replace
  the parent too. Neither A nor B protects against that.
- **After release.** The exec and fork watch detects a change and does not
  prevent it. A compromised approved worker already holds its page. The
  existing interpreter, sandbox and limits still carry that threat.
- **Loss of the parent.** Nobody can collect status or usage then. The
  operation fails unaccounted. A hostile worker could ignore the watcher.
- **Live limits.** Usage arrives after exit. Live CPU and memory limits
  still depend on the worker's own controls.
- **Availability.** Replacing the app during a launch refuses that operation.

## Evaluation

The [fixtures](../../tests/worker-contract/run.sh) use the local Apple
Development identity on macOS 27.2.1. Three debug and two release runs
gave the same outcome for every row.

| Case | Observed |
| --- | --- |
| Wrong hash, no team, other team | `errSecCSReqFailed`, no marker, no bytes. An ad hoc control passed without the team rule, so the team alone decided. |
| File swapped between the static check and spawn | The running image was refused |
| Swapped, then restored after spawn | Refused, code on disk differs from the running code |
| Approved image running, path then swapped | Also refused, a safe false refusal |
| Resumed early by another sender | Approved and swapped images both ran and both were refused with no bytes |
| Exec or fork after confirmation | Event seen before release, no bytes |
| Early exit, killed while held | Refused, status 7 and signal 9 collected |
| Ignored SIGTERM | Still running after 250 ms, then SIGKILL and signal 9 with usage |
| Wrong ticket, or a full reply after Stop | Discarded |
| Caller killed | Lease EOF, SIGKILL and signal 9 with usage, gone 0.4–0.5 ms after the kill |
| Parent killed | Gone in 1.5–1.6 ms idle or busy. Without the watcher only the alarm ended it, after 5.0 s. No status or usage. |
| 64 launches at once, cap 4 | 64 completed, never above 4, excess refused, 48 replies refused by a peer, no children or descriptors left |
| PID reuse | 110,000 forks reissued all 32 reaped controls and never the unreaped worker |

Latency is spawn to reap for a 4 KiB synthetic page, over 2,700 alternating
debug pairs and 1,800 release pairs. Ranges are across batches of 300.

| Added by the contract | Median | p95 | Largest |
| --- | --- | --- | --- |
| Debug | 0.70–0.77 ms | 0.92–1.29 ms | 12.7 ms |
| Release | 0.68–0.74 ms | 0.96–1.29 ms | 11.6 ms |

The whole cycle took 4.5–5.3 ms at the median and 16.4 ms at most, against
a 5 s deadline. The current owners also pay about 1.5 ms for a static check.
The running check would make that check redundant, but this study
does not propose removing it.

The fixtures are small C programs. The real interpreter and Rust broker,
other macOS versions, unapproved-image access denials and combined load
were not tested. The [signed Rust broker check](../verification/network.md#signed-rust-broker-owner)
covers forced stop and cleanup failure on the existing broker path only.

## As built

One rule serves both parents. [Identity](../../crates/platform-macos/Renderer/Identity.swift)
checks the live process for its role identifier and exact code hash. A
developer build also requires its signing leaf and team. An ad hoc build
has no team, and the hash covers the flag that says so. The file check
before launch stays, with the same rule.

| Step | Renderer | Broker |
| --- | --- | --- |
| Hold, watch, confirm, resume | [PageHeld.c](../../crates/platform-macos/Renderer/Launcher/PageHeld.c) | [hold.rs](../../crates/broker/src/ipc/launch/process/hold.rs) |
| Stop, wait and usage | [PageWait.h](../../crates/platform-macos/Renderer/Launcher/PageWait.h) | [process.rs](../../crates/broker/src/ipc/launch/process.rs) |
| Slots | One at a time per service | [Pool](../../crates/broker/src/pool.rs), 8 per origin and 16 in all |
| Worker watches its parent | [Reply pipe and parent number](../../crates/isolator/src/resident.rs) | [Request pipe](../../crates/broker/src/ipc/guard.rs) |

These points replace or add to the numbered contract:

- **Process group.** A held child leads its own group. The study never
  killed a parent during the hold. The real test did, and the paused
  child stayed suspended with no parent to end it. macOS hangs up an
  orphaned group that has a stopped member, so the child now ends there.
- **Arguments.** The child's command line has its tab, document and
  operation numbers and its role. An unconfirmed image can read these. They
  grant nothing, and no address or page byte is among them.
- **No nonce.** The wire formats are unchanged. A reply is tied to its
  worker by a private pipe to one unreaped process and by an operation
  number that never repeats in one service.
- **Early wake.** The real workers print nothing before a request, so an
  approved image that someone else wakes early is not noticed. It passes
  the same check, has received nothing before it and goes on normally. An
  unapproved image that is woken early is refused.
- **Exec or fork.** Seen after the reply, either one discards it and
  retires the service. The page may already have been sent by then.
- **Ceilings.** The broker child now has the renderer's limits of 3 CPU
  seconds and 256 MiB, both in the child and at its final wait. Going over
  closes admission.
- **Slots.** Missing usage now keeps the broker slot charged for good. It
  used to free the slot. [ADR 134](134-broker-reap.md) has the older rule.
- **Refusals.** A refused image closes admission in either service until
  the app is reopened. A crash of the broker child does the same.

**Lost parent.** Nobody can collect the worker's status or usage then, and
no slot count survives to need them. The renderer worker leaves because
the interpreter's own thread watches for this. Page content cannot reach
that thread. The broker child does the same. A worker whose native code
had been taken over could ignore it. Its limits would still apply, and
it would hold only what it already had.

The ordinary services start only the compiled-reply child. The
[network child](093-live-broker.md) installs the same limits since
[ADR 244](244-live-path-app.md), whose separate trial app can start it
without a network permission.

Results are in [the progress log](../progress.md#verified-worker-launch) and
the steps in [the verification guide](../verification.md#verified-launch-study).
Prefer option A or a supported successor if Apple adds forced stop and
per-worker usage to it.

## The question Ayan answered

Today's rule says macOS itself must refuse a wrong worker program before
any of its code runs. No supported macOS feature does that and also lets the
browser force-kill the worker and measure it.

**Will you accept the browser doing the identity check instead, on a
paused worker, before giving it any page data?** The cost is that if other
software on your Mac, running as you, both swaps the worker file and wakes
it early, that program could run briefly inside the browser's sandbox. It
would get no page data and would be killed. In the renderer it would have
no network access. In a future network-enabled broker it could briefly
reach the network, so you can accept this for the renderer alone.

- **Yes, for both or for the renderer only,** allows those workers to be rebuilt this way and
  tested offline. It does not turn on public browsing.
- **No** keeps the current rule. Public browsing stays blocked until Apple
  provides a mechanism that meets it.
