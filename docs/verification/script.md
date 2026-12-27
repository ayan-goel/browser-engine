# Script execution and forms

## Live class replacement

Run the [DOM action checks](#offline-dom-actions) for missing
arguments, invalid tokens, unmodified classes after a failed write,
spacing on a miss and no unnecessary frame. Run the
[pipeline recipe](#inline-script-pipeline). The [reserved cases](../../crates/script/src/public/class_tokens.rs)
compare both directions of a collision, direct mutations during
argument conversion, overridden methods, detached reads, nonbreaking
spaces and the exact final color under four style masks. Repeat the
picked-file suite for the shared class binding.

## Tree membership

Run `cargo test -p script --locked --offline --test dom_lists`
and the [pipeline recipe](#inline-script-pipeline). Compare
[detachment and replacement](../../crates/script/src/public/membership.rs)
against the literal page, verify document and element identity,
and reject forged nodes. Remove a subtree during capture. The target
must see its current detached state while the original document
still receives the bubbling event. Require the complete blue frame.
Repeat the picked-file suite for the shared bindings.

## Reflected ID and visibility

Run `cargo test -p script --locked --offline --test dom_lists` and
the [pipeline recipe](#inline-script-pipeline). Require no dirty
render after clearing an already absent hidden attribute. At the
edit ceiling both property writes must leave the old values.
The [reserved cases](../../crates/script/src/public/reflected.rs)
cover empty and duplicate IDs, live tree order, single conversion,
hidden keyword normalization and visibility changed at document
readiness. Compare every pixel to literal HTML under all four style
policies and repeat the picked-file suite.

## Attribute presence

Run `cargo test -p script --locked --offline --test dom_lists`.
Check missing arguments, receiver and name errors, dataset updates,
no dirty frame on forced matches and no refund at the edit ceiling.
Run the [pipeline recipe](#inline-script-pipeline) for the
[reserved cases](../../crates/script/src/public/presence.rs).
Compare the revealed and hidden elements to a literal page under
all four style masks. Check conversion that mutates the same attribute,
detached edits and refusal at the attribute ceiling followed by
successful insertion after removal. Repeat the picked-file suite
because the workers share their element methods.

## Live document roots

Run the [pipeline checks](#inline-script-pipeline). The
[root cases](../../crates/script/src/public/roots.rs) compare explicit
and implied element identity, removal, reattachment, nested lookalikes,
read-only access and the first frame after initialization. Compare
all four style masks on an inserted sheet and an immediate body edit.
Inserting a throwing script must leave the frame intact. The signed
and supplied-response cases use a body without an ID.

## Inline document readiness

Run the [pipeline checks](#inline-script-pipeline). Compare the exact
ABCDEFGH frame in the [readiness cases](../../crates/script/src/public/readiness.rs)
with its control. Verify the event target, phases, flags, removal,
one-shot behavior during nested dispatch, read-only state, private
delivery after the public method changes and no frame on failure.
Require the style mask and HTTP cases to pass with the final color
update scheduled by DOMContentLoaded.

## Inline startup timers

Run the [pipeline recipe](#inline-script-pipeline). The
[compiled cases](../../crates/script/src/public/checks.rs) require
the exact pixels for ABCDEFG across scripts, promises, immediate
callbacks and cancellation. Require the one-millisecond callback to
stay pending. Compare the full red surface at 999 and 1,000 interval
firings and require a timer refusal at 1,001. A throw, rejected
promise or deadline in a callback must leave the reply empty.
The response-driven and signed cases now perform the final inline
color change through a zero-delay callback.

## Inline script pipeline

Run `sh tests/inline-script/run.sh`. The [integrated cases](../../crates/script/src/public/pipeline.rs)
supply HTTP bytes to the broker and compare the resulting frame
under four response policies after a denied case. The
[process owner](../../crates/script/src/public/child.rs) must also
observe an early refusal on Linux. On the Mac require four successful
deliveries, no opening after a canceled generation, no release after
a late cancellation and a fresh final delivery. The separate
[signed study](#signed-inline-worker-study) must pass first.

## Inline worker parent rule

Run the [pipeline recipe](#inline-script-pipeline). The [portable controls](../../tests/inline-script/test_parent.py)
reject the wrong slot, incomplete or altered facts, duplicate test
artifacts, symlinks and foreign paths. Linux must identify the actual
archived test executable and find the integrated case exactly once.

On Apple Silicon the [additional study](../../tests/inline-script/parent.py)
runs after the ordinary worker checks. Require a validated parent
constraint, complete decoded identifier and hash, successful signed
delivery through the named test, and unchanged pins afterward. A
failure is terminal. Keep public loading and script execution off.

## Inline worker owner loss

Run the [pipeline recipe](#inline-script-pipeline). The [worker checks](../../crates/script/src/public/continuity.rs)
must refuse invalid and changed parent numbers, tolerate request EOF
and observe a closed reply reader. The [driver controls](../../tests/inline-script/test_identity.py)
hold the request open and distinguish status 19 from kill, timeout,
truncation and success. On Apple Silicon require the signed worker
to exit with status 19 when only the reply reader closes after
readiness. Require a successful fresh page afterward. This case
does not kill the real parent or authenticate its signing identity.

## Static trial script exclusion

Run `make check`. The [role checks](../../tests/isolation_roles.py)
compare the default and reserved script configurations separately.
The [portable controls](../../tests/test_isolation_roles.py) alter target
metadata, feature selection and dependencies. The [bundle tests](../../tests/live-path/test_inspect.py)
place each binding separately in all five synthetic roles with each
of three child choices. All 30 combinations must fail inspection.

Run the [pipeline recipe](#inline-script-pipeline) and require both
[embedded fragments](../../tests/inline-script/inline_payload.py)
in its release executable. On Apple Silicon repeat in the signed
study worker and require neither in any signed static role during
the [trial app checks](shell.md#trial-app-checks). The ordinary
offline checks do not build or open a live trial.

## Inline stream checks

Run the [pipeline recipe](#inline-script-pipeline). Require the
[stream controls](../../tests/inline-script/streams.py) to report
nine refusals with status 15. Check each standard endpoint separately
with the null device, reversed direction and nonblocking mode. The
[worker tests](../../crates/script/src/public/streams.rs) cover actual
pipe directions and synthetic file, socket, directory and device types.
With correct pipes require status 20 on Linux and all signed deliveries
on the Mac. These controls cannot authenticate the other endpoints.

## Inline pipe inheritance

Run the [pipeline recipe](#inline-script-pipeline) serially on Linux
with glibc and on Apple Silicon. The [launch controls](../../crates/script/src/public/pipe_tests.rs)
must reject aliased mappings, observe EOF on an unrelated inheritable
pipe before a successful echo, collect SIGKILL on Stop and close both
outputs on owner loss while the request is still open. The fixed echo
control is `/bin/cat` without arguments. Only synthetic bytes enter it.
The same [launcher](../../crates/script/src/public/pipes.rs) starts
the worker and, on the Mac, the independent identity verifier.
Require the normal confinement refusal on Linux and repeat the signed
checks on the Mac.

## Inline frame destination

Run `cargo test -p script --locked --offline --test inline_handoff` in
both profiles. The [destination cases](../../crates/script/tests/inline_handoff/destination.rs)
retire a view before completion, before the first write and during
both directions of transfer. Require disposal of the finished ticket,
no offer or transfer beyond the cancellation point and no frame for
a different destination. Test a different tab, generation, aspect ratio,
scale, identical view and a resize back to the first dimensions.
The [receiver](../../crates/script/src/public/incoming.rs) must still
release complete pixels to a live matching destination on clean exit.
Repeat the [pipeline recipe](#inline-script-pipeline) with ownership
of the destination kept outside the I/O thread.

## Stopping an inline reply

Run `cargo test -p script --locked --offline --test inline_handoff`
in both profiles. The [receiver cases](../../crates/script/tests/inline_handoff/frames.rs)
split reads at 13 bytes. Check the exact consumed prefix at stops in
the header, inside the pixels and before EOF. Require cancellation
during EOF to suppress even a complete surface. Compare all pixels
and the largest requested read in a successful transfer.

On Apple Silicon the [pipeline recipe](#inline-script-pipeline) must
also stop a signed worker during a 4 MiB reply. Keep the reader open
after 65,536 pixel bytes, require signal 9 and measured exit, then
check a clean subsequent frame.

## Stopping an inline opening

Run `cargo test -p script --locked --offline --test inline_handoff`
in both profiles. The [sender cases](../../crates/script/tests/inline_handoff/stop.rs)
cut short writes at every byte, cancel during flush, split the first
body write, send a full 64 KiB body and simulate a zero or interrupted
write. Require exactly the authorized prefix and no receiver after a stop.

Run the [pipeline recipe](#inline-script-pipeline) on Apple Silicon.
The integrated [driver](../../crates/script/src/public/child.rs)
must also stop a ready worker after 4,136 bytes with its input still
open. Require signal 9, positive usage within both ceilings, no output
after readiness and a fresh complete frame from the next worker.

## Inline worker accounting

Run `sh tests/inline-script/run.sh`. The Rust [owner](../../crates/script/src/public/receipt.rs)
must collect positive CPU time and peak resident bytes for the actual
Linux confinement refusal and each signed Mac child. Require all
[boundary checks](../../crates/script/src/public/receipt_tests.rs) to
pass. Cover absent and zero measurements, the exact limits, one
microsecond or byte beyond each, extreme counts, wire and sandbox
refusals and termination by signal. The exit code remains a separate
release condition. Only the Mac exercises successful signed delivery.

## Inline worker identity

Run the [pipeline recipe](#inline-script-pipeline) on Apple Silicon.
Both drivers must require the [running child check](../../tests/inline-script/main.swift)
before sending a document. Require the native driver to report both
withheld openings. Only a live requirement mismatch counts. A signal,
missing identity, unexpected success in a negative case or other
Security error fails the run. Check the worker hash again at the end
of the native cases.

Run `python3 -B tests/inline-script/test_identity.py` and repeat with
`-BO`. These [portable controls](../../tests/inline-script/test_identity.py)
substitute process results and check the absence of writes on timeout,
late success, a wrong requirement or an unexpected verifier status.
They also check rejection of ambiguous and malformed pins. Only the
signed Mac run exercises the actual Security framework.

## Signed inline worker study

Run `sh tests/inline-script/run.sh` on Apple Silicon from the intended
clean tree. In addition to the [one-shot checks](#one-shot-script-worker),
require the [native driver](../../tests/inline-script/native.py) to
verify a hardened ad hoc signature, the fixed script worker identifier,
only App Sandbox and system libraries. Require all four masks, a stopped
child, six silent refusals and a final fresh frame. The [channel](../../tests/inline-script/channel.py)
bounds reads and reaps the child on all exits. Repeat
`python3 -B tests/inline-script/test_channel.py` with and without
Python optimization on Linux. These portable cases check record
layout, changed headers, short reads and the deadline only.

## One-shot script worker

With the intended tree staged, run `sh tests/inline-script/run.sh`.
The [recipe](../../tests/inline-script/run.sh) builds the reserved VM
offline in a private directory and runs the [compiled cases](../../crates/script/src/public/checks.rs)
serially. Compare exact pixels across device scales and style masks,
check task order, fresh globals, terminal errors and canonical launch
fields. Require the Linux executable to return status 20 and empty
output streams before readiness. This is a refusal check only.

Run `cargo test --offline --locked -p script --test inline_handoff`
in both profiles. Require the [frame cases](../../crates/script/tests/inline_handoff/frames.rs)
to reject changed headers, wrong lengths, abnormal exit and a document
closed after the reply. Real signed launch and sandbox checks remain
separate.

## Inline script handoff

Run `cargo test --locked --offline -p script --test inline_handoff --test inline_document`
in debug and release. The [exchange cases](../../crates/script/tests/inline_handoff.rs)
change one byte at each header offset, truncate at every boundary
and add surplus data. Require zero output on stale offers and
mismatched readiness. Exercise conflicting response policies, rejected
subresources, unexpected redirects, stale hops, changed lengths,
invalid views, document bounds and all 256 style masks. These checks
exercise the in-memory protocol only.

## Inline script documents

Run `cargo test --locked --offline -p script --test inline_document`
and `cargo test --locked --offline -p engine --lib html::`.
The [candidate cases](../../crates/script/tests/inline_document.rs)
require a current response, test all 256 mask bytes and check each
size limit immediately below, at and above the ceiling. Check complete
source order, normalized CR and LF, literal entities, later edits,
foreign and inert contexts, invalid UTF-8 and truncated tags. The
synthetic broker test replaces a document, cancels its successor and
checks that neither can deliver further work. No public I/O, worker
launch or sandbox claim follows from this suite.

## M5 script experiments

Use Rust 1.88 and a C compiler. Fetch locked dependencies before going offline.
Verify all six files with `shasum -a 256 -c crates/script/fixtures/SHA256SUMS`
before building. Run `cargo test --offline --locked -p script -- --nocapture` for the
[worker suite](../../crates/script/tests/supervisor/mod.rs). On Apple Silicon
run `sh crates/script/macos/check.sh` to exercise a signed release copy.
Require strict signature verification, only App Sandbox, no system renderer,
and permission denials on both read and write opens of both synthetic files,
a loopback connection and a bind after positive controls. The probe feature
is test-only. It never receives a script or opens a personal profile.

Expect a killed native stall, rejected unknown case, separate deadline, stack,
heap and queue failures, 999 and 1,000 successful timer and job registrations,
1,001 rejected, bounded rescheduling and a fresh working timer after failures.
The `timer-order` case must produce AMBCDEF across a microtask, equal
deadlines, earlier insertion after dispatch, duplicate cancellation and
registration after the queue empties. Check the forbidden globals and
rejected module import. The portable suite alone supplies no OS isolation evidence. See [limitations](../decisions/023-script.md).

For R03 and J02 run `cargo test --locked -p engine --lib html::`.
Check [edits](../../crates/engine/src/html/dom/edits.rs) for retained handles,
reciprocal links, stale documents and atomic rejection at resource limits.

The project-authored [event case](../../crates/script/fixtures/event.html) starts at Go and idle.
Require CTUP for capture, target, upward bubbling and promise, plus end
from the appended span. The prevented action and cancelled timeout add
nothing. Two equal deadlines and one later timer produce CTUPAMBL with the
microtask M between A and B. Compare every 320×100 RGBA pixel to a static
reference. For navigation, require the old document owner to expire with
a pending callback and a fresh timer queue to leave only new visible.

For J2 also run the [active timer](../../crates/script/src/navigation.rs).
The control must paint leavingJob then leavingJobTimer. The second
run in each frame must remain the static input value “old”. Require exactly
the byte T from inside the active callback and no stderr. The supervisor
must kill and reap that worker within the watchdog path, then launch a
fresh worker. An ordinary deadline exit fails this check. Reuse the same
element ID, verify no pending timers or submissions and compare newPage
with the entire static frame after the new timer. Other cases permit no
output on either stream.

For J3 the [form fixture](../../crates/script/fixtures/forms.html) must
produce one GET and one POST with one cancelled attempt on explicit action. Compare exact bytes
in the [worker assertions](../../crates/script/src/requests.rs). Check repeated
names, omissions, line breaks, non-ASCII bytes and spaces. Require zero
submissions on replacement. Check 8,191, 8,192 and 8,193 encoded bytes,
cumulative input edits and the ninth submission. In `form-lines`, verify
unmodified ASCII, empty output from CRLF, mixed line breaks around a
non-ASCII input and an edited value with its original attribute preserved.
Fetch must render waiting before fixture response once. Invalid paths, origins, methods, options and
oversize encodings yield 13 rejections without a successful read or form.
Reopening the fixture immediately, after a different page and in a fresh
worker must restore default values with no submissions. In form-mismatch,
change only the observed POST copy. Require status 15 with both streams empty.

## Virtual timer turns

Run the [dedicated test](../../crates/script/tests/timer_turns.rs) alongside
the original worker suite in both profiles.

```sh
cargo test --offline --locked -p script --test timer_turns --test worker -- --nocapture
cargo test --offline --locked -p script --release --test timer_turns --test worker -- --nocapture
```

Require silent status zero from `timer-turns` within the same two-second
watchdog. The signed supervisor repeats the same case. Check the
[trace](../../crates/script/src/runtime/timer_turns.js) one turn at a time.

| Virtual instant | Additions in successive turns |
| --- | --- |
| 0 | ZJ, T0, K, ZJ |
| 2 | A1M, B1 |
| 4 | C1, D1, A2P, E2 |

J cancels the zero interval on its second firing. K cancels another
due interval. C was queued first, D by the callback and E by its
microtask. The second A clears itself. Require the same object across
firings, exact argument counts, the global receiver and no eleventh turn.

The [driver](../../crates/script/src/runtime/timer_turns.rs) checks invalid
registrations, exact and overflowing deadlines, 999 and 1,000 live timers
and turns, and timer failure at 1,001. A running interval plus 1,000
jobs or unresolved promises must fail. Clearing it after 999 jobs
must let job 1,000 run. A thrown callback leaves its job undrained.
Retire a page showing oldTick with a pending interval and a retained
node argument. Require the old owner to expire and a fresh page to show
only new with no timer.

## MDN prevent default

Both suites must report `mdn-prevent-default passed` for the
[unchanged page](../../crates/script/fixtures/mdn/index.html) from
[ADR 080](../decisions/080-offline-page.md). The signed check repeats the
checksum step. The [driver](../../crates/script/src/page/mdn.rs) requires
a silent exit with status zero. Check first-match identity across case
and ID lookups, a missing tag and five rejected selector strings.

1. Start with “First name:” and “Last name:” each followed by one
   collapsed space and an empty field, then the “Submit” caption.
   Check all three runs in both [references](../decisions/210-form-paint.md). Set both
   fields to synthetic letters. Dispatch a cancelable submit event.
   Require no cancellation and no dirty frame.
2. Empty the last field and dispatch again. Require cancellation and
   the additional text “You need to fill in both names!”.
3. Drop the original VM and require the DOM owner to expire. Open the
   same bytes again. Require the initial frame and a stale edit error
   for the old paragraph handle without another paint.
4. Fill only the last field. Require the listener to cancel
   `requestSubmit()` and render the same warning. An uncancelled attempt
   would fail the existing action check. Require zero fixture reads or
   recorded submissions and no pending timer or redundant paint.

Compare all text runs and 256,000 RGBA bytes per frame at 320×200 and
scale one against separately parsed, script-free HTML. The two references
must differ in pixels. The original event case stays at 320×100.
Native control appearance and live form use remain outside this check.

## MDN event delegation

Both suites must report `mdn-delegation passed` for the pinned
[MDN tiles](../decisions/084-mdn-delegation.md#source-review). The
[driver](../../crates/script/src/page/delegation.rs) expects silent
success. Check ID case, wrapper identity, first and last element children,
four invalid selectors, five invalid RGB writes and refusal to overwrite
another declaration.

The [observer](../../crates/script/src/page/delegation.js) records two
container capture listeners (C, D), two tile listeners (T, S), a container
bubble listener (B) after MDN's edit and a body listener (O). Require the
expected target, current target and phase at each step, then null current
target and phase zero. Reuse the cancelable bubbling event except for
the separate non-bubbling control.

| Action | Trace | Cumulative random samples | Result |
| --- | --- | --- | --- |
| Stop in capture | CD | 0 | No edit or cancellation |
| Stop at target | CDTS | 0 | No edit or cancellation |
| Non-bubbling click | CDTS | 0 | No edit or cancellation |
| Click first tile | CDTSBO | 3 | First tile RGB (0, 127, 191) |
| Click last and stop in B | CDTSB | 6 | Last tile RGB (191, 0, 127) |
| Prevent default on first | CDTSBO | 9 | First tile RGB (127, 191, 0), dispatch returns false |
| Click last on fresh page | CDTSBO | 3 | Only last tile RGB (0, 127, 191) |

Compare both white initial frames and all four changed frames against
independent rectangles at 320×1616, scale one. Require empty text and
all 2,068,480 RGBA bytes per frame. With [horizontal floats](../decisions/183-float-flow.md),
the two 76×100 rectangles start at (8, 8) and (236, 308). The area
below the fourth row must stay white. Check no extra paint,
pending timer, fixture read or submission. Require the old owner to
expire before reopening and a stale style edit to fail without repaint.

## Offline DOM actions

Run the portable script suite above in debug and again with
`--release`, adding `--test-threads=1` after `--nocapture`. On Apple
Silicon also run `sh crates/script/macos/check.sh`. Both supervisors
must report `dom-actions passed`. The [integration check](../../crates/script/tests/supervisor/dom_actions.rs)
requires silent status 0 for `dom-actions`, and silent status 2 for
`session dom-actions` and `dom-actions extra`. Use the ordinary watchdog.
This case has no session message. The Mac observer checks for zero transfers.

- The [listener checks](../../crates/script/src/page/listeners.js) expect
  123 then 13 then 3 then no calls as capture and bubble registrations
  expire or are removed. Removal and re-registration during invocation
  give AS then ASL. Nested dispatch gives CDTB then DTB. Re-entering
  the active event must fail without changing its target. After an
  exception, verify that immediate stop clears and cancellation survives.
- The [token checks](../../crates/script/src/page/classes.js) cover
  stable wrapper identity, direct writes, argument conversion, duplicate
  elimination, forced toggles, all five HTML spaces and a nonbreaking
  space. A malformed batch cannot partially edit or dirty the document.
- The [driver](../../crates/script/src/page/actions.rs) requires Item
  and 128,000 matching RGBA bytes at 320×100 and scale one. Check the
  background at (319, 0) independently. Require white at open, red
  after className and blue after dispatch. Replace with the same page
  while the timer is pending. Require the old owner to expire and
  refuse its handle. Repeat those colors and reach green only after
  the fresh timer and its microtask. Require no extra frame, pending
  timer, read or submission.
- Leave eight, seven and six bytes in separate documents under the
  1 MiB edit ceiling. An addition of é costs seven bytes with the
  attribute name. The first two must paint. With six bytes left,
  refuse both list and direct writes without a frame, then accept x.

## Combined DOM checks

The shared supervisor and Mac observer run both `dom-lists` and
`key-events` as standalone compiled cases. Require status zero and
no observed transfers. The dedicated portable tests cover extra arguments
and attempted session startup. The [event constructors](../../crates/script/src/dom/events.js)
install after the base dispatcher and before any fixture source.

## Synthetic keyboard and input events

Run `cargo test --offline --locked -p script --test key_events` in
debug and again with `--release`. The [test](../../crates/script/tests/key_events.rs)
requires silent status 0 for `key-events` and silent status 2 for
`key-events extra` and `session key-events` under the existing watchdog.

Check the [compiled fixture](../../crates/script/src/page/key_events.js)
for inherited event types, defaults, read-only values, modifier names,
repeat and composition. Every dispatch must visit form capture, field
target and form bubble, then clear current target and phase. Require the
original value attribute throughout. K, B, I and U represent keydown,
beforeinput, input and keyup in the [rendered trace](../../crates/script/src/page/key_events.rs).

| Task | Expected result |
| --- | --- |
| Open | Ready, initial value s and no timers |
| Refusals | KUKBUB and value s. Cancel Enter at K and x at B. Refuse an 8,193-byte value after the last B with TypeError. |
| Accepted A | Start over with KBIU and value sA. Preventing the noncancelable input has no effect. Append mqp for a microtask, promise and nested promise. |
| Time 0 | Append Z from the keydown timer. |
| Time 2 | Append Tab in one turn. Promise a cancels X and queues microtask b. Append P then N in separate turns, with the earlier registration first. |
| Time 9 | Append L, D and E in separate turns, registered initially, in T and in a respectively. |

First retire the VM immediately after Tab. Require the old owner to
expire and a fresh copy to repeat the sequence to KBIUmqpZTabPNLDE.
Require one text frame per checkpoint, zero reads and submissions
and an idle final queue. The hidden form supplies no pixel reference.

## Document delegation

Run the [pipeline recipe](#inline-script-pipeline). Require the
[delegation tests](../../crates/script/src/public/delegation.rs) to
match the ABCDEF frame and the red frame after detachment. Check
currentTarget, eventPhase and cancellation. A nested detached event
and an event attached during dispatch must stay off the document.
Verify that a custom parent getter has no effect. Repeat the ordinary
DOM, keyboard, timer, compiled worker and picked-file checks.

## Element matching and closest

Run `cargo test --offline --locked -p script --test dom_lists` in
debug and release. The [compiled case](../../crates/script/src/dom/lists.js)
covers type, ID, class, attribute comparison, exact 514-byte boundary,
invalid syntax, wrong receiver and detached roots. Repeat the
[inline checks](#inline-script-pipeline). The [reserved cases](../../crates/script/src/public/ancestors.rs)
move an event target during dispatch and compare the final red frame.
The old listener must run, the new one must not, and closest must
report the new parent. Repeat lookup after a detached attribute edit.

## Scoped DOM lists

Run the [dedicated test](../../crates/script/tests/dom_lists.rs) and both
MDN cases in the worker suite. Repeat both commands with `--release`.

```sh
cargo test --offline --locked -p script -- --test-threads=1
cargo test --offline --locked -p engine --lib -- html:: css::selector::
```

Require silent status 0 for `dom-lists` under the existing two-second
watchdog and silent status 2 for `dom-lists extra` and `session dom-lists`.
Keep the [source pins](../../crates/script/fixtures/SHA256SUMS)
and all nine MDN selector refusals. Test query sizes of 513, 514 and
515 bytes, invalid suffixes and the absence of a global Proxy.

The [driver](../../crates/script/src/dom/lists.rs) checks all text and
128,000 RGBA bytes against independent literal pages at 320×100.
Require X A B at open, X A B with blue behind A after a dataset edit,
X B after detaching the group, X B C A after moving elements and
X A B on replacement. Check original list membership, current parentage
and wrapper identity separately. Refusals must leave no extra frame.
Retire a timer holding the old list, reject stale handles and verify
no fixture reads or submissions. With eight bytes left, refuse a
nine-byte write, accept exactly eight and reject another after deletion.
The engine tests also cover nested and duplicate arguments, depth
overflow, cycles, foreign handles and missing attributes.

## Reading queue controls

The [compiled queue](../../crates/script/src/page/reading_queue.rs)
joins the event, interval and variable box cases in one VM. Use both
profiles of the portable worker test and the signed Mac supervisor.
Require silent status zero for `reading-queue` and status two for
an extra argument or a session request. The supervisor and transfer
observer also run `dom-actions` and `timer-turns`.

| Checkpoint | Text | Content width | Inline padding per side | Border per side | Fill |
| --- | --- | ---: | ---: | ---: | --- |
| Initial | Ready | 80 | 2 | 1 | White |
| Two clicks | Queued | 100 | 5 | 1 | Yellow |
| First interval and microtask | Reading | 100 | 5 | 1 | Yellow |
| Second interval and promise | Done | 120 | 8 | 2 | Lime |
| Replacement | Ready | 80 | 2 | 1 | White |

Compare all 128,000 RGBA bytes and text to independent script-free
pages using literal widths, padding and borders. A second paint at
each checkpoint must have no frame. Only the first click is canceled.
Its listener removes a second listener and expires before a repeated
click. The timer receives the original wrapper and label, cancels
itself at turn two and leaves no work. Drop a separate document with
the interval pending and check that its owner expires before a fresh
copy paints. No request or script bytes may enter through the CLI.

## Offline request observation

For additional Linux x86_64 evidence after the script tests, run each of
dom-actions, dom-lists, timer-turns, key-events, reading-queue, mdn-prevent-default,
mdn-delegation, forms, form-mismatch, form-reopen,
form-bounds, fetch, denied, timer-control and replacement as `$name` below.
Use strace 6.8 summary mode only, with an empty environment. Never log arguments, buffers or worker output.

```sh
calls=%network,%ipc,write,writev,pwrite64,pwritev,pwritev2,sendfile,splice,vmsplice,tee,copy_file_range,io_submit,io_uring_setup,io_uring_enter,process_vm_writev,execve
counts=$(mktemp)
timeout 2 env -i strace --kill-on-exit -f -c -U name,calls -e trace="$calls" \
    -o "$counts" target/debug/script-worker "$name" </dev/null >/dev/null 2>&1
echo "$?"
cat "$counts"
```

Expect status zero except for the mismatch. Require one execve and total
one for each filtered summary. Any additional call, timeout or missing
summary fails the observation. This samples selected system calls only.
It cannot rule out mapped file changes or establish Mac isolation.

The [boundary cases](../../crates/script/src/runtime/boundaries.rs) check the
100 ms deadline at offsets −1, 0 and +1 ns. Only the first may proceed.
In the same fixed case, supply an expired clock on return with success
and an unnamed exception. Both must report a deadline before any heap
diagnosis. Simulate expiry during diagnosis of a timely failure. The
task must still fail with the diagnosed reason and its clock must remain
expired. Keep the infinite task and microtask interruptions as independent
checks.
Require a rooted 63 MiB buffer in the reported 64 MiB VM heap. A single
64 MiB request and both neighboring byte lengths must fail with heap
status because VM state consumes part of the budget. For recursion require
a successful 32 calls and stack failure at 8,192. Bisect that interval and
replay two successes followed by two stack errors across the boundary.
Neither recursion depth nor a buffer length measures total bytes consumed.

The [async cases](../../crates/script/src/budgets.rs) await one shared
fulfilled promise. Require 999 and 1,000 continuations to finish. At
1,001 async calls or thenables require job failure (13) before the first
deliberately stalled job could time out (10). Mix 1,000 async continuations
with one timer in either order and check which registration failed.
Expect 1,999 completions across two tasks after a cancellation. Check
first-failure retention, conservative rejection accounting and queue
operations after built-in methods change. These checks do not measure
native queue length.

## Script sessions

The portable and signed suites both drive [five fixtures](../../crates/script/src/session.rs)
through [fixed messages](../decisions/098-script-session.md). Require
`session frames, late replies and submissions passed`. The
[checks](../../crates/script/tests/supervisor/session.rs) compare all
128,000 bytes of every event frame with a static page painted in the host.

1. Require one frame for the input and its promise job, then one for each
   of three timers and none for an idle turn.
2. Leave a valid dirty frame unread, replace the document with the same
   fixture and issue the same operation. The late frame must change nothing.
3. Replace the page during an endless loop and during a native stall. Each
   worker must end by our signal, never by its own deadline.
4. Submit twice, then reload, leave and return, and recover from a killed
   worker. Every new process must report zero submissions.
5. Send a wrong first operation, a gap, a repeat, a second open and another
   document. Require exit 2 and no further reply.

## Catalog session

Check the [six source pins](../../crates/script/fixtures/SHA256SUMS) and
run the complete script suite with Rust 1.88.0 on an offline host.
On Apple Silicon also run `sh crates/script/macos/check.sh`. Both
supervisors must print `catalog selections, timer cancellation and replacement passed`.

```sh
shasum -a 256 -c crates/script/fixtures/SHA256SUMS
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
for profile in '' --release; do
    nice -n 12 cargo test --locked --offline -p script $profile -- --test-threads=1 --nocapture
    nice -n 12 cargo clippy --locked --offline -p script $profile --all-targets -- -D warnings
done
```

The [host](../../crates/script/tests/supervisor/session/catalog.rs)
uses only Open, Input and Turn with the [compiled page](../../crates/script/fixtures/catalog.html).
Compare each painted frame to 128,000 bytes of native, script-free blocks
at scale one. Check the three right edges independently at x = 319 and
y = 30, 50 and 70. Only the selected row has RGB (201, 236, 217).
Require changed status pixels in the bottom 20 rows after each edit.

| Operation | Selected title | Status |
| --- | --- | --- |
| 1 · Open | None | Choose an essay |
| 2 · Input | After the Tides | Selected: After the Tides |
| 3 · Input | The Glass Forest | Selected: The Glass Forest |
| 4 · Turn | The Glass Forest | The Glass Forest / 8 min |
| 5 · Turn | Unchanged | Idle, no paint |
| 6 · Input | Map of the Moon | Selected: Map of the Moon |
| 7 · Turn | Map of the Moon | Map of the Moon / 4 min |
| 8 · Input | After the Tides | Selected: After the Tides |
| 9 · Turn | After the Tides | After the Tides / 6 min |
| 10 · Turn | Unchanged | Idle, no paint |

The first preview must be cancelled. Require zero fixture reads and
submissions throughout. The [Mac observer](../../crates/script/macos/observe.py)
requires exactly eight frames and ten headers (1,024,160 bytes) and
zero other observed transfers.

In a separate run send the first preview turn and reload before
delivering its reply. The replacement must open unselected with no
pending timer. Refuse the old complete preview at operation three while
a fresh click is outstanding at operation three. Require unchanged
pixels and commit count, then accept the click and fresh preview.
Send a retired input and a retired turn separately to new workers at
the expected operation. Both must close silently with status 2. Require
the same refusal for standalone `catalog` and `session catalog extra`.

## Native job reservation

Use `sh tests/job-admission/run.sh` with a fully staged source tree,
Python 3.11 or later, Rust 1.88.0 and the two pinned 0.15.0 archives
already cached. Run the ordinary script suite separately to preserve
[the original comparison](../decisions/034-job-admission.md).
The [worker overlay](../../tests/job-admission/worker.py) must remain
inside the disposable build. Require all six queue counts to equal
1,000 in debug and release on both hosts and in the signed Mac check.

[Additional controls](../../tests/job-admission/cases.rs) count the
actual list after internal await bursts with a pending timer, native
thenable resolution, cancellation and a caught exception. Check a full
queue in both insertion orders and require a direct dispatch refusal
without losing an entry. Require normal dispatch to make room for new
work. Retain the original watchdog, stack, heap, admission, task and
session assertions, six reviewed inputs and signed transfer observation.
The measured queue excludes running jobs and includes all live timers
in the shared ceiling. Do not treat this test binary as the reader.

Three further cases stay below both older counters or drop an enqueue
error. Require the VM to stop within two poll intervals of the refusal,
status Jobs for capacity and Heap for a lost reaction, and no marker
from code after the refusal.

## Offline document study

Stage the complete tree and use `sh tests/offline-document/run.sh` with
the same cached tools. It builds a disposable worker in both profiles on
Linux and removes it at exit. Record the printed input tree.

[Peer checks](../../tests/offline-document/peers.py) need only Python.
Scripted children send stale, short, malformed, surplus and late replies,
write to stderr, fail after output, die by signal, never read or never
exit. Require refusal, no remaining child and a working next exchange.

[Worker checks](../../tests/offline-document/check.py) compare 128,000
bytes with a separately painted literal page at 16,383 and 16,384 input
bytes. Require status 2 for framing, tickets and vocabulary before any
script runs, the typed status for each exhausted limit, zero output from
every failure and SIGKILL for a request without EOF.

## Script limits in bytes and time

The same suites print [measured limits](../../crates/script/src/runtime/measure.rs)
on every run. Stack bytes run from VM creation to the deepest native
callback. Set the VM limit to 496 KiB. The next recursion step must
cross that threshold, and the last accepted callback must stay at or
below the full 512 KiB ceiling. The largest buffer plus live bytes must come within
4 KiB of 64 MiB, and small objects within 1 MiB without exceeding it.
The small-object probes retain one acyclic list in batches of 2,000.
Only these two synthetic runs defer automatic cycle scans until teardown.
Require heap status 12 from `heap-objects`, script status 3 from
`throw-null`, and deadline status 10 from both infinite loops. A deadline
is a failure in the heap case. Keep the two-second process watchdog.

Queue counts remove entries one at a time when a task ends, before any
checkpoint. Expect 1,000 for exposed registration at and above the limit.
Internal awaits are only observed, so require a burst to stop within 11,000
entries. Interrupt latency is the time past the 100 ms deadline. Report the
median and maximum of eleven tasks and require a median below 10 ms. A
shared host can delay one sample. `native-search` must be killed by the
supervisor because the VM never polls inside it.

## Native script navigation

On the Mac run `make script-shell-test`. It needs no visible window. Require
`Native script navigation passed.` The [checks](../../tests/macos/script/ScriptChecks.swift)
open a real `ReaderWindow` beside a test view that follows its commits.

Compare the longest main queue gap over the same twenty rounds of scrolling,
link focus and typing, first idle and then with a worker stalled. The limit
is 100 ms, one script task. The timer runs every 2 ms outside App Nap. Build
the reader optimized, because an unoptimized painter alone takes about 250 ms.

## Mac request observation

`sh crates/script/macos/check.sh` also builds a worker without the denial
probe, signs it with only App Sandbox and loads the [observer](../../crates/script/macos/observe.c)
from its bundle. It needs no administrator rights. Counts start after
libSystem and cover the whole program. No argument, path or buffer is recorded.

Require zero for each prohibited transfer counter and exactly the reply
bytes for the two form sessions and the catalog session. Check that each
[control](../../crates/script/macos/control.c) moves the expected counters.
Kernel message totals must match between a run that submits and one that
does not. Any network or service import in the worker fails the check.

## Development timing

Run `cargo test --locked --offline -p script --test worker -- --nocapture`.
The test profile inherits the development optimization for rquickjs-sys.
Keep the Rust checks and wall-clock watchdog intact. A stalled or busy
host can still consume the whole deadline.

For the optional Linux contention comparison, use a disposable development
host. Save a copy of `target/debug/script-worker` from the previous build
and supply both absolute paths to this script. It reports exit counts,
including all failures. It is diagnostic only. Do not run this CPU-sharing
experiment inside the regular suite.

```python
from collections import Counter
import os
import subprocess
import sys

core = str(min(os.sched_getaffinity(0)))
for binary in sys.argv[1:]:
    for case in ("async-mixed", "async-at"):
        results = Counter()
        for _ in range(3):
            group = [subprocess.Popen(["taskset", "-c", core, binary, case],
                                      env={}, cwd="/") for _ in range(20)]
            results.update(child.wait(timeout=2) for child in group)
        print(binary, case, results)
```

Expect exit 13 for async-mixed and 0 for async-at. Report any exit 10 as
a timeout separately. The worker clock excludes process startup. The
supervisor still bounds the entire process separately.

## Local page worker

On Linux, stage the inputs and run both profiles. Each builds the worker
twice against the reserved VM.

```sh
sh tests/local-file/run.sh dev
sh tests/local-file/run.sh release
```

The shipping build must exit 20 without output, since Linux has no reviewed
sandbox. A second build skips only that denial check and can never compile
on macOS. [Page cases](../../tests/local-file/pages.py) compare frames with
script-free pages. [Hostile cases](../../tests/local-file/hostile.py) cover
loops, heap, jobs, timers, recursion, native stalls, the two
[ADR 034](../decisions/034-job-admission.md) bypasses, malformed messages and
a kill during native work. Linux results say nothing about the Mac sandbox.

## Script engine memory cases

Six cases follow the defects in [RUSTSEC-2026-0709](../decisions/253-script-engine.md).
Six more cover async prologues, code from strings and the later fixes. Each
computes an answer, so a pass needs valid memory and the right result.

```sh
python3 -B tests/script-memory/run.py
```

This builds the pinned C sources with AddressSanitizer, once as published and
once with the page VM patch, in about 100 seconds. It needs a C compiler and
the locked rquickjs-sys archive in `CARGO_HOME`. The same scripts run through
the complete worker in [hostile.py](../../tests/local-file/hostile.py). An
optional `--old` argument takes the affected 0.14.0 archive as a control. No
suite uses it.

A machine without the 0.15.0 crates needs one online step. Use a separate
Cargo home so the usual one stays as it is:

```sh
export CARGO_HOME="$PWD/target/cargo-home"
cargo fetch --locked
```

After that every suite builds offline with the same `CARGO_HOME`.
