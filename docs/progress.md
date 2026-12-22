# Project progress

**Current stage** · M1 and M3 passed for the controlled fixtures. M2 remains open.
M4 components run on controlled input. Public access, scripts and distribution
remain disabled in the app.

See [milestones](../SPEC.md#milestones), [decisions](decisions/README.md) and
[earlier evidence](progress/2026-12-21.md). Newest entries come first.

## Styled document acceptance

**2026-12-21 · Revision 0.12 · M3 verified for the declared fixture subset**

The combined Linux x86_64 `make check` and Apple Silicon macOS 27.2.1
`make verify` runs passed 358 tests with Rust 1.88 and Swift 6.4.2. The
signed fixture worker matched all 7,372,800 RGBA bytes and return-link
geometry on both the direct and in-memory HTTPS paths. Native debug and
optimized reader, shell, text, shortcut and profile checks passed. The
[case index](gates.md#m3--styled-documents) links the following results.

- **R3** Cascade, malformed declarations, inheritance and all 90 pinned
  CSS color values matched. No full CSS conformance claim.
- **R4** The pinned page matched authored positions, line breaks and image
  sizes at 320 and 1024 CSS px. Pending image space, fallback text,
  combining marks and missing glyph cases passed. Inline edges wrap.
- **R5** Scroll kept parse counts fixed. Replay and retained DOM edits
  matched full geometry and pixel recomputation. Recolor preserved geometry.
  Zoom and 1×/2× frame changes passed on the Mac. No physical monitor move.
- **R6** Malformed splits, stale handles and HTML ceiling checks passed.
- **N1** Denied destinations never reached a document parse or commit.
  The reader has no network path. One approved read committed once.
  Independent header colors and link edges matched at both widths.

This gate covers the documented Latin, image and normal-flow subsets.
Mixed-size inline text uses centered line boxes, with no shared typographic
baseline. Pending and unavailable images share the fallback path. Broader
compatibility, production isolation and live browsing remain separate.

## Broker authorization

**2026-12-21 · 20:50 ET · F01–F04, S01–S04 · Approved scope, inactive**

[ADR 036](decisions/036-broker-authority.md) records the owner's decision.
Reviewed the scope against F02 and the shared-container failure. No executable
change, privileged entitlement or live request in this revision. Only a
separate broker is eligible for future activation after verification.

## Import-free module

**2026-12-21 · Revision 0.12c · A03, S01–S03 · Build experiment only**

The [new target](../crates/render-module/src/lib.rs) puts the existing
renderer behind a single-use memory buffer. No second parser, host callbacks,
WASI imports or new Rust dependencies. One guest instance handles exactly
one request. This costs a copy in each direction and does not limit native
host authority or establish a production sandbox.

The initial harness had no compiled module. On Linux Rust 1.88, targeting
`wasm32-unknown-unknown`, `sh tests/module.sh` built the release module and
ran Node 24.22.1's existing interpreter as a test tool with Wasm JIT disabled.
No imports were present. All four processing modes passed, including wrong
identity and role refusal, repeated call rejection, separate memory between
two instances and a failed memory growth past 192 MiB. Strict target Clippy
passed. This is not a product runtime. Native containment, Mac lifetime,
budget and full parity tests remain open. The shared filename still blocks
public content.

## Signed child lifecycle

**2026-12-21 · Revision 0.12d · B5 and S1 host · Partial M2**

The first signed test app launched a separate sandboxed child directly.
That child stopped in sandbox initialization with signal 5 and returned no
frame. The test now embeds a separately signed [XPC service](../tests/macos/xpc/main.swift).
macOS launches it under a distinct identity. A fixed test client sends only
bounded fixture bytes. The child runs the same protocol v2 validator and Rust
painter. This adds launch-service overhead and does not establish process
freshness for ordinary XPC reuse. It is absent from the browser bundle.

On arm64 macOS 27.2.1 the signed host suite passed. The service returned a
valid independent 320×240 frame and exited while idle. The next service exited
after drawing but before delivery. The caller observed interruption and no
result. Sibling tab navigation on the main thread still worked after both
events. An explicit reload in a different process reproduced the first
frame. Both services and the host had App Sandbox only. On Linux Rust 1.88
the test-only ABI rejected stale IDs and truncated input. Mac menu recovery,
freshness under normal launch, allocation before XPC decoding and the
shared storage boundary remain open. This is no public loader.

## Network readiness review

**2026-12-21 · Revision 0.6-readiness.1 · M4 blocked · A03, F01–F04, N01–N05, S01–S04**

Reviewed [network prerequisites](gates.md#before-adding-network-privilege)
at `f7572a4`. The [review](network-readiness.md) separates the signed launch,
request policy and integrated budget checks. Pinning the evidence to a
snapshot keeps earlier Mac probes distinct from this Linux run. Later changes
need a fresh comparison. Combining separate pipe and pixel results into one
acceptance claim would miss the final address, error and cross-tab checks.
No behavior, entitlement, trust or milestone change.

Linux x86_64, Rust 1.88.0, locked offline debug builds. The following
commands passed with the committed fixtures.

```sh
cargo test --locked --offline -p resources -p broker -p transport -p tls -p isolator --quiet
cargo test --locked --offline -p protocol --test discovery --test raster_wire --test color
cargo test --locked --offline -p engine --lib image::tests
cargo tree --offline --locked -e normal -p browser -p broker -p isolator
sha256sum -c tests/fixtures/SHA256SUMS
sha256sum -c crates/tls/tests/rsa/SHA256SUMS
sh tests/single-engine.sh
python3 tests/documentation.py
```

146 component tests plus the standalone broker example, 11 protocol tests
and seven image tests passed. The image filter excluded 150 other engine
tests. Both native raster comparisons matched 7,372,800 RGBA bytes and link
hits each. The normal trees kept broker out of browser, rustls and rcgen
out of broker, and the native engine out of isolator. All 16 fixture and six
TLS vector checksums matched. The source guard and local document checks passed.

No live access, external registry or advisory refresh, release build, full
workspace, signed Mac or embedded guest run. Next verify actual launch and
sender authority, reconcile address and trust sources, then exercise the
integrated N2–N3, S1–S3 and B6 static cases. M2 remains a prerequisite.

## Interpreted renderer readiness

**2026-12-21 · Revision 0.6-check-m4.1 · M4 · A03, F01–F04, N01–N02, S01–S04 · Blocked**

The [internal review](m4-readiness.md) at `f7572a4` finds the empty-name
channel closed to the fixed import-free guest. Keep native storage and
signed launch evidence separate. Treating guest refusal as an OS denial
would hide the wrapper's container access. Repeating controls per signed
identity costs more testing and preserves the original failing control.
This review changes no executable, entitlement, authority or acceptance rule.

On Linux x86_64 with Rust 1.88.0, `sh tests/isolated.sh` passed seven
denials per instance across three instances, 11 rejected imports, memory
separation, fuel, cancellation and replacement. The controlled path
delivered 4,027 bytes and one local 404. Both frames matched 7,372,800
RGBA bytes each and the return link. With `BROWSER_RENDER_MODULE` set to
the absolute path of `target/renderer.wasm`, four release isolator library
tests passed with `--features host-probe`. Rebuilt the release binary with
`--features embedded` alone. It rejected `--denial-probe` with exit 1
and passed the same [driver](../crates/protocol/examples/isolated-check.rs)
comparisons. This checks the ordinary interpreter independently of test mode.

`cargo test --offline --locked --release -p resources -p transport -p broker -p tls`
passed 143 tests with no failures or skips plus the broker example checks.
Separate `strace -f -qq -e trace=%network -e signal=none` runs of the release
`isolated-check` with the embedded-only worker and `controlled-broker` each
recorded zero network calls. Reviewed locked normal dependencies of browser,
isolator and broker. The single-engine guard, fixture and TLS vector checksums,
documentation and staged whitespace checks passed.

**Open failure.** A separate temporary Rust harness linked the release
libraries and existing memory peer. The [pipe reproduction](m4-readiness.md#findings-that-block-sign-off)
returned `Failed` for a timed-out image and accepted the next stylesheet
on the same generation. Expected retirement and `Stale`. The same trace
filter recorded zero network calls. Fix timeout propagation and retain
this case in the process suite. Before B6, verify final address
and typed failure delivery, full receiver checks and target process limits.
No Mac run, workspace suite, current registry or advisory comparison, live
network, public trust validation or release review. Historical signed evidence
is linked in the checklist. M2 and M4 remain open.

## Resource admission

**2026-12-21 · Revision 0.13f · F02–F04, S02–S03 · Offline**

The [assembly step](../crates/protocol/src/assembly.rs) checks scan order
and identity, exact request names, media signatures and complete encoded
packet size. One name cannot change roles. A missing resource consumes
one attempt. Reusing the wire size calculation avoids two diverging
definitions at the cost of scanning at most 64 stored fields on insertion.

The new test initially lacked an assembly owner. Linux Rust 1.88 passed
the two admission cases, strict all-feature protocol Clippy, and the
process driver with eight concurrent children followed by a full render.
A 1 MiB packet fit while one excess byte failed. A declared JPEG carrying
PNG bytes failed before handoff. Public loading remains disabled.

## Cross-tab admission

**2026-12-21 · Revision 0.13e · F03, N01–N02, S03**

A single [coordinator](../crates/broker/src/pool.rs) issues monotonic
tab IDs and bounds process capacity across controlled loads. Each child
is serial. Holding capacity until the child closes reduces parallelism while
waiting on discovery but prevents an unbounded number of idle children.

The initial tests lacked a cross-tab owner. Linux Rust 1.88 passed three
unit cases for origin aliases, 16 total slots, 32 concurrent contenders,
cancellation and launch failure. Strict Clippy passed. The separate-process
test admitted eight same-origin children, refused a ninth, cancelled one
and admitted a fresh generation before reproducing the reference pixels.
No privileged connection, Mac test or public loader in this change.

## Separate process delivery

**2026-12-21 · Revision 0.13d · F01–F04, N02, A03 · Offline**

A [test driver](../crates/protocol/examples/isolated-check/delivery.rs)
now uses a separate controlled broker process for the redirected color
page. Wasmi discovers the stylesheet and visible image references before
the broker delivers them. The driver checks a stale ID, a foreign origin,
a missing image and retirement, then compares the resulting third frame
with the original. No production binary links the synthetic peer.

The first test build lacked a process delivery client. On Linux x86_64
and Apple Silicon macOS 27.2.1, Rust 1.88, `sh tests/isolated.sh` passed
all three exact 7,372,800-byte comparisons and link hits. The Mac test
signed two independent identities with App Sandbox only. Strict protocol
Clippy passed on Linux. No real address resolution, remote document,
privileged broker or application-level redirect was exercised.

## One-shot signed renderer

**2026-12-21 · Revision 0.6-signed-xpc.2 · B5, A03, S01–S03 · Controlled, test only**

The [service](../tests/macos/xpc/main.swift) now accepts one connection and
one request, then exits after sending its reply. Previously it could answer
repeated calls in one process, and the six access denials ran only in the
host. The [probe](../tests/macos/AccessChecks.swift) is now shared, so the
renderer attempts the same four opens, connection and bind after painting
and the [client](../tests/macos/RenderClient.swift) judges the raw results.
Painting on a separate queue lets a stop end the process before a reply.

- **Alternative.** Reusing a process and clearing its state would avoid the
  relaunch cost, but would rest on every wrapper and interpreter allocation
  being cleared. Exit needs no such argument.
- **Controls.** An unsandboxed [control](../tests/macos/control/main.swift)
  built from the same probe succeeded at all six operations. After each
  signed launch the driver found no connection at its listener and both
  files unchanged.
- **Results.** On arm64 macOS 27.2.1 with Swift 6.4.2 and Rust 1.88,
  `make signed-host-test` passed. Four frames matched exactly, each from a
  different process that received a permission error for all six attempts
  and had exited by the end. A repeated call and a competing connection got
  no frame. Loss before delivery and a stop both returned nothing, sibling
  navigation continued and the next explicit request succeeded.
- **Repeats.** Ten further runs of the driver on the same build passed.
- **Sensitivity.** Five altered copies of the service each failed the
  matching check: no use latch, no exit, a second connection admitted,
  access attempts omitted and stop ignored. Entitlements were unchanged.
- **Isolator.** Five optimized tests and strict Clippy passed with
  `host-probe` on that Mac and on Linux x86_64.

**Open.** In a timed copy the first reply took 0.12 s and each reply after
a relaunch took 10.06 to 10.10 s. macOS spaces launches of an exited service.
One exit per request through this service type therefore cannot meet the 5 s
worker deadline in the [specification](../SPEC.md#security). The driver limit
rose from 60 to 150 s because a run takes about 56 s. A production launch
path remains undecided.

The denials cover the harness's files and loopback only. They do not cover
the renderer's own container, IPv6, UDP, inherited descriptors, descendants
or other system services. The stop case does not show how far painting had
progressed. Peer code signing, limits before XPC decoding and the Darwin
CPU, memory and file growth limits are not applied on this path. A failed
run leaves its synthetic folder in the test container. The full workspace
suite was not run for this change. Public loading remains disabled.

## Signed frame comparison

**2026-12-21 · Revision 0.6-signed-xpc.1 · M4 · A03, R08–R09, S02–S03 · Controlled**

The [parent](../tests/macos/FixtureFrame.swift) constructs an exact answer
from the two rectangles in a fixed 320 × 240 fixture. This costs a second
small frame and supports only this fixture. Unlike sampling the first pixel
or comparing two worker replies, it detects consistently wrong drawings,
stale operations and changed hit metadata. The ABI also rejects guest
failures before writing to the destination or simulating post-paint loss.

An extracted copy of the old Swift guard accepted a changed length and
transparent final pixel. An over-depth guest request initially copied a
32-byte failure. With both fixes, five optimized Linux isolator tests and
strict Clippy passed with host-probe and the release Wasm module on Rust
1.88. On arm64 macOS 27.2.1, Swift 6.4.2, `make signed-host-test` passed
the signed interruption and reload cases, 17 field mutations, truncation,
surplus, stale and zero identities. Service identity, launch and resource
controls remain separate work. No public input.

## Signed host isolation

**2026-12-21 · Revision 0.13c · B5 and S1 · Controlled XPC path**

The test app's [XPC entry](../crates/isolator/src/host_probe.rs) now invokes
the same Wasmi worker as the pipe test. Only the interpreter and the module
are linked into the service. Previously Rust rendered directly in the
service. The ABI now rejects failed guest replies without retry and checks
the copied length before writing to the native destination.

Four optimized Linux unit tests passed with the host feature and local
module. The signed test app passed both interruption cases and independent
recovery on arm64 macOS 27.2.1, Rust 1.88. This tests lifecycle, not public
content. The OS process and interpreter remain trusted. Public mode still
requires the separate broker and a reviewed application launch path.

## Guest storage denial

**2026-12-21 · Revision 0.13b · S01–S03 · Interpreted path only**

The [control](../crates/isolator/src/probe.rs) creates an exclusive empty
file in the signed test host's own container. Native open and metadata checks
succeed. Two overlapping Wasmi instances and a subsequent fresh instance
receive the exact path. Each must return Unsupported on metadata lookup,
read, write, sibling creation, directory enumeration, connect and bind.
The native control checks the original remains empty and the sibling absent.
Only the separate probe module includes these Rust stub calls. Both builds
reject imports. The interpreter cannot call the kernel on the guest's behalf.

The new test failed without the probe operation. Linux Rust 1.88 and signed
arm64 macOS 27.2.1 then passed all seven denials in each of three instances,
eleven import refusals, fuel, replacement and both exact 7,372,800-byte
comparisons. The control removes its marker. This blocks the observed
filename path for guest code. The native wrapper remains trusted and has
container access. Its original direct-render path remains ineligible for
public data. Signed application integration and the remaining public review
are still required.

## Interpreted worker

**2026-12-21 · Revision 0.13a · A03, S01–S04 · Controlled evidence**

The [interpreter host](../crates/isolator/src/lib.rs) runs a fixed local
build under [ADR 039](decisions/039-wasmi.md). No native document engine,
WASI or broker dependency is linked into this executable. Every request
creates an empty linker, validated module and fresh store. A copied reply
still passes the same IPC validation as native fixtures.

Linux x86_64 and signed arm64 macOS 27.2.1 with Rust 1.88 passed
`sh tests/isolated.sh`. The Mac initially stopped the probe when its output
went to a regular log under the zero file growth limit. The harness now
uses a pipe. The signed executable linked only libSystem and libiconv and
had only App Sandbox. Eleven synthetic host imports were rejected before
instantiation. A marker existed only in the first of two overlapping memories
and was absent after replacement. Fuel exhaustion trapped. Both direct and
controlled HTTPS runs matched all 7,372,800 RGBA bytes and the link.
Cancellation and clean replacement passed. Linux also passed interpreter
unit tests and strict Clippy. Native filesystem authority remains in the
trusted host. The control worker still reproduces shared filenames. Next
verify real marker denial through the interpreted boundary and signed host.
No public access.

## Isolation runtime approval

**2026-12-21 · 21:09 ET · Revision 0.13 · S01–S04**

Ayan approved Wasmi as a narrow exception for renderer isolation. Updated
[the build policy](decisions/013-one-engine.md) and [ADR 039](decisions/039-wasmi.md).
The control worker still shares empty filenames. Verified the documentation
links and approval boundary. Next test the module without any imports, bind
only the local build, and compare signed output. Public loading stays disabled.

## Stream-only renderer

**2026-12-21 · Revision 0.12b · A03, S02**

The [render entry](../crates/protocol/src/render.rs) accepts supplied streams
with one mode and operation. It no longer opens stdin and stdout itself.
Keeping transport ownership in the launcher permits both process and
memory-only tests without a second implementation. This does not remove
a native process's filesystem authority.

The initial in-memory test found no renderer entry point. Linux Rust 1.88
then passed all 33 protocol cases with all features enabled, including
cross-mode rejection, child supervision, discovery and exact raster parity.
Strict all-feature protocol Clippy passed. Apple Silicon verification follows
in the integrated suite.

## Native offline Library

The combined build passed 431 Rust tests on Linux x86_64 and 434 on
Apple Silicon macOS 27.2.1, Rust 1.88. The Mac verified debug, optimized
and signed host self-tests, controlled broker v2 delivery and three exact
interpreted frame comparisons. Verified light and dark Library captures
after integration. The signed self-tests still use temporary records.
Manual VoiceOver and desktop checks remain open.

**2026-12-21 · Revision 0.6-shellrecords.1 · M2 partial · B01–B03, B10, D01, P01–P04**

The [native Library](decisions/044-native-library.md) connects ordinary
windows to the existing Rust client. Private windows get no reference.
⇧⌘L opens Library and ⌘D requests confirmation of the exact committed
address. Record history and saving tabs start off separately. A reviewed
snapshot of one window avoids overwriting the last session at launch or
quit. Later changes require another save. Open selects just one key in a
new tab. The coordinator drains pending edits before termination and
discards queued visits when clearing.

**D01.** Studied Chrome’s local Bookmarks and filtered History managers
(search, grouped navigation and separate clear action), the existing
offscreen reader and the macOS AppKit search and segmented control
interfaces. Applied the frontend and Blob designs guidance to two local
HTML mockups using synthetic keys. A sidebar consumed the space needed
for full addresses. Chose a window sheet with single-selection segments,
per-section search and an independent confirmation step. This blocks
interaction in its owner during review. No published design or M7 change.

Reviewed light and dark [captures](verification.md#native-library) of the
bookmarks, history, saved list, empty, error and confirmation states.
The first implementation drifted right and clipped Remove at minimum
width. Aligned rows, moved narrow actions below the address and pinned
confirmation outside the scroller. A provisional label constraint failed
before both views were attached. Replaced it with a measured width.
Rechecked the 440 and 520 point layouts and added a narrow visibility
assertion.

**Evidence.** Rust 1.88 on Linux passed all 14 locked offline browser
profile tests. The documentation checker validated 46 documents. The
single-engine guard and staged whitespace check passed. On arm64 macOS 27.2.1 with Swift 6.4.2 and Rust 1.88,
`make native-test` and `make release && target/release/Reader --self-test`
passed in an isolated copy with only browser, engine, resources and inflate
as Cargo members. Both runs passed reader, shell, text, shortcut, Library
storage and control checks, and profile checks. Temporary directories only.
Covered stale edits, clear during save, opt-ins and reset, private exclusion,
fragment refusal, canceled and confirmed bookmarks, invalid and valid names,
search and removal, draft preservation, ordering and lazy reopen.

The test creates unordered panels and windows. No actual sheet presentation,
desktop focus, VoiceOver, personal profile, signed relaunch, full workspace
verification or public browsing in this slice. Keep the [M2 checklist](gates.md#m2--shell-and-privacy)
open for visible checks, interruption and privacy inspection.

## Signed host checks

The combined Rust 1.88 suite passed 358 tests on Linux and 361 on macOS
27.2.1, including three additional Darwin memory checks. The Mac host
passed signature inspection, denial and restart controls. CPU enforcement
stopped the worker probe. All 42 script invocations, both signed render
comparisons and both native builds passed. Shared filename isolation still
failed as documented.

**2026-12-21 · Revision 0.12a · S1 host and P1–P2 · Partial M2**

The [Mac harness](../tests/macos/verify-host.py) builds a separate signed
test identity from the same host and entitlements. Its test-only code stays
out of the development browser. The fixture driver can open both external
files for reading and writing and connect to its listener. The signed host
must get explicit denials for all six operations. This avoids crediting
missing files or closed ports as sandbox enforcement.

On arm64 macOS 27.2.1 with Swift 6.4.2 and Rust 1.88, `make signed-host-test`
verified both signatures, matching App Sandbox-only entitlements, private
window disposal, no private marker in captured output or profile, cleared
history and stale saves across status-77 exit and fresh launch, plus an
independent surviving bookmark. The second process removed its unique
fixture directory. No desktop window, personal profile or real site was
used. This covers test storage only, not OS-wide logs, user-facing restore
review or production profile UI. Renderer storage remains a separate blocker.

## Styled fixture geometry

### Pending inline images

**2026-12-21 · Revision 0.6-inline.3 · R07–R08 · Partial M3 R4–R5**

Inline images now keep their declared dimensions with or without pixels.
The fixture lookup has one absent state for pending and failed resources.
Share alt text behavior between them and repeat layout on arrival. With
one specified side, measuring the alt text before placement costs another
local text pass but avoids assuming a ratio. Two specified sides need no
estimate. A transparent fill preserves the linked rectangle while the
pixels are absent. Only a decoded image can emit an image index. Alt
text can overflow a fixed height. No asynchronous loader was introduced.

All three [pending cases](../crates/engine/src/styled/tests/pending.rs)
first failed. A 70 px reservation vanished, alt text merged into the
following word and the percentage-sized image missed a wrap. With
the fix, the two-axis case keeps following text, anchor and hit geometry
identical on arrival at 320 and 1024 CSS px. The one-axis cases replace
the estimate with the intrinsic ratio on the same DOM.

Linux x86_64 Rust 1.88 passed locked offline engine tests (156 unit,
three integration), the browser color page replay, all-target engine
Clippy with warnings denied and the [color parity check](verification.md#offline-raster-worker).
Both child comparisons matched all 7,372,800 RGBA bytes and the return
link. All six offline example checks passed in debug and release.
`sh benchmarks/run.sh 0 1` verified fixture hashes and completed all
six cases through 100,000 nodes on the working tree. This was a
correctness run only. No Mac, paired performance or public testing.
Mixed-font baseline alignment and broader compatibility remain open.

### Inline fragments

**2026-12-21 · Revision 0.6-inline.2 · R06–R08 · Partial M3 R4–R5**

Inline margins and decoration now participate in word fitting. Queue edge
markers with words and keep a stack of open fragments across lines.
Reusing block decoration avoids a second paint tree but moves descendant
items when outer widths become known. Only the first and last fragments
carry side edges. Transparent linked padding emits a transparent fill for
reverse hits. Inline IDs reserve tree order on entry and acquire the first
border-box top after wrapping. Empty IDs retain their flow position.
Images fit with their own edges and align to the bottom of the line.

The first five new [geometry cases](../crates/engine/src/styled/tests/fragments.rs)
failed on missing edges, a missing image ID and an ID at 10 instead of
38 px. Follow-up cases caught spaces outside their owner's decoration
and a surviving space after a forced break. Retaining edge counts with
the collapsed space costs extra tail measurement but keeps both the
unbroken order and the trimmed wrap. A nested block suspends ancestor
fragments. A separate CPU test checks the outer border, both backgrounds
and foreground ink at 320 and 1024 CSS px.

Linux x86_64 Rust 1.88 passed 17 styled cases plus the added CPU case,
15 paint tests and the browser color page reflow check offline and locked.
Strict engine Clippy and formatting passed. No Mac or public
content. The formatter still centers mixed text heights, uses line height
for text box geometry and can split kerning at decorated or ID boundaries.
Next, reserve declared inline image space before decoding.

### Block image placement

**2026-12-21 · Revision 0.6-inline.1 · R06–R08 · Partial M3 R4**

A block image now participates in normal sibling flow and records its ID
at the top border. Resolve size before opening the block so auto margins
center the actual image and line height cannot enlarge it. Reusing the
block formatter costs a local style copy but keeps margin collapse and
decoration order shared. Missing images retain declared space. Alt text
may overflow a fixed height like other block text.

On Linux x86_64 Rust 1.88, the two new cases first reported a missing ID
and a 40 px advance where 20 px was expected. All nine styled tests,
three CPU replay tests and offline locked all-target engine Clippy with
warnings denied then passed. Checked image centering and hit boundaries
at 320 and 1024 CSS px. No native checks. Next, wrap inline edges and
resolve inline IDs after line breaks.

## M5 offline interaction checks

### Silent request comparisons

**2026-12-21 · Revision 0.6-interaction.2 · J03, N04, P01–P04 · Partial J3**

The scripted form previously submitted on every open. Move initiation
behind an explicit fixture action and repin its hash. Reopen immediately,
after an intervening page and in a new process after failure. Check default
values and empty submissions after draining callbacks. This tests page
lifetime without modeling native history or giving the parent any form data.

A deliberate mismatch in the worker's observed POST copy first tripped
the supervisor's stderr check. An assertion could expose the expected
payload in panic source. Use fixed status 15 instead of a panic or a
generic error so the control proves the comparison ran. Neither stream
may carry bytes on success or failure.

Linux x86_64 Rust 1.88 locked offline debug script tests passed all 27
invocations. All-target all-feature Clippy with warnings denied and both
fixture hashes passed. [Count-only tracing](verification.md#offline-request-observation)
with strace 6.8 showed one execve and zero selected network, IPC or write
calls per case across eight runs, including the mismatch. This excludes
neither mapped writes nor other channels. Mac syscall evidence, native
reload, history and crash recovery remain open. Next review job admission.

### Navigation during a timer

**2026-12-21 · Revision 0.6-interaction.1 · J01–J03, N01–N02, S03 · Partial J2**

The [control](../crates/script/src/navigation.rs) submits once and paints
leavingJob then leavingJobTimer. For cancellation, signal inside that same
timer after queuing both edits and keep executing JS under the usual deadline.
A sleep could miss the callback. The [parent](../crates/script/tests/supervisor/child.rs)
instead waits for one byte on the owned pipe under its two-second watchdog.
Require SIGKILL and reap before starting another child. Reject all other
stdout and stderr without storing or printing contents. This costs one
reader thread for the signal. If the VM deadline wins, the test fails.

Linux x86_64 Rust 1.88, locked offline script suite. The initial control
returned unknown case (2). All 25 invocations then passed, including the
old between-turn test, mid-timer kill and a fresh worker with no inherited
timer or submission. Its own timer painted newPage with exact static
320×100 pixels. All-target all-feature Clippy passed with warnings denied.
This verifies the supervisor only. Native shell responsiveness, late IPC
frames and target integration remain open. Next check form failure output.

## Reader acceptance replay

**2026-12-21 · Revision 0.11a · R4–R6, N1**

Added [browser assertions](../crates/browser/src/reader/acceptance.rs) that
compute header positions from the authored containing width, margins, padding,
line-height and font size. At both 320 and 1024 CSS pixels the real font path
matched expected line breaks, link edges and three independently selected
background pixels. Test-only counters distinguish document parses from commits
without instrumenting the production build. Denied URLs produced neither.
A typed read parsed and committed once. Resizing, scrolling and zoom kept the
parse count fixed and a fragment committed without another parse.

Edited the same DOM for color and text and compared both full scenes and all
pixels against new documents. Recolor retained geometry. The longer paragraph
moved the next line down. Malformed HTML with duplicate attributes, broken
UTF-8 and NUL recovered identically at every split, and four chunkings of
excess depth or attributes produced the expected errors. Linux Rust 1.88
passed all four new tests and strict browser and engine Clippy. No Mac run
in this slice. Inline decoration and pending image placement remain separate.

## Isolated discovery

**2026-12-21 · Revision 0.11 · A03, N03, F01–F04 · Partial M4**

[ADR 032](decisions/032-discovery.md) replaces the driver-supplied manifest
with separate sheet and image discovery passes. The test server still owns
its static response table. No host-side DOM parser or direct renderer requests.
Reparsing costs two child launches but avoids exposing network handles.

The first test could not construct a discovery operation. On Linux Rust 1.88
three discovery tests now pass, covering hidden resources, duplicate and
unsafe names, limits, authority, packet truncation and policy rejection.
The controlled HTTPS test matched the same 4,027 decoded bytes, missing image
and 7,372,800 RGBA bytes after worker-driven discovery. Strict all-feature
protocol Clippy passed. Combined Linux and macOS checks passed all 307 tests,
including signed discovery and pixel parity on arm64 macOS 27.2.1. Broader
URL forms and public traffic stay disabled.

## HTTPS to pixels

**2026-12-21 · Revision 0.10 · F01–F04, R07–R09, A03 · Partial M4**

The [integration harness](../crates/protocol/tests/support/pipeline.rs)
now submits the color study through six in-memory HTTPS requests. A test
manifest supplies the references, avoiding a second parser inside the broker
but leaving worker-driven discovery open. Styles take priority. The missing
image returns 404. All five successful payloads together match the compiled
request. A real renderer child paints both requests separately. The driver
requires exact reference pixels and link targets. The TLS peer is test-only.

The initial driver lacked a transport handoff. With it, a Linux Rust 1.88
debug test received 4,027 decoded bytes and matched all 7,372,800 RGBA bytes
and return-link geometry on both paths. Strict all-feature protocol Clippy
passed. Neither test communicates with a live site.

The integrated workspace passed 286 tests under Linux `make check` and
arm64 macOS 27.2.1 `make verify` on Rust 1.88. The signed renderer reproduced
both full-frame comparisons. Both signed workers denied file and profile
reads and writes, connecting and listening. All 22 script cases and the
native debug and optimized profile, reader, text, shell and shortcut checks
passed. The OFL notice matched. No private profile was opened.

## Content coding

### Controlled HTTP coding

**2026-12-21 · Revision 0.6-coding.3 · F01–F04, S03 · Partial M4**

The [broker](decisions/028-content-coding.md) now accepts synthetic gzip
and zlib-wrapped deflate. Encoded size follows dechunked wire bytes.
Charging each emitted byte before storage adds a check per byte but keeps
partial work charged on cancellation or failure. Headers retain wire
values and the body is already decoded. GET still requests identity.
The old zero-length gzip rejection still runs because a valid empty
representation requires a complete stream. Added explicit unsupported
coding cases and retained the static rejection of duplicate identity fields.

The five new HTTP cases initially failed on the old identity-only parser.
On Linux x86_64 with Rust 1.88, locked offline debug and release runs each
passed 59 resources, eight inflate and 39 engine image tests. The
[limit cases](verification.md#decoded-body-budgets) accepted 8 MiB encoded
and 16 MiB decoded, rejected one byte more and stopped mid-match at 64 MiB
cumulative. Cancelled, corrupt, redirected and policy-rejected output
remained charged. Compressed 404 preserved its status. Formatting, all-target
Clippy with warnings denied, fixture checksums and the 27-document check
passed. The resources dependency tree contained only local inflate.
No live traffic, Mac testing, asynchronous interruption or peak memory measurement.
Review aggregate cost, isolation and public gates separately.

### Gzip wrapper

**2026-12-21 · Revision 0.6-coding.2 · F03, R07, S03 · M4 component**

Added [gzip](../crates/inflate/src/gzip.rs) to the same decoder. To avoid
retaining peer-controlled names or comments, consume optional fields in
order and discard their contents. Limit the controlled subset to one member
so a second stream is a terminal error. This excludes concatenated archives.
PNG and gzip share a CRC-32 table costing 1 KiB instead of separate bit loops.
No HTTP acceptance change yet.

The initial gzip test had no constructor. On Linux x86_64 with Rust 1.88,
all eight inflate cases and 39 engine image cases passed, including optional
fields, split input, every truncated prefix, bad checksums, size and surplus
data. Locked offline all-target Clippy passed with warnings denied on both
packages. The temporary 1,000-stream comparison below also matched with
gzip framing. No public or Mac checks. Next, exercise broker integration.

### Shared zlib

**2026-12-21 · Revision 0.6-coding.1 · R07, F03, S03 · M3 regression and M4 preparation**

Moved PNG's DEFLATE and zlib validation to [inflate](../crates/inflate/src/lib.rs),
an I/O-free workspace crate. PNG still enforces the exact row count and
[image budgets](decisions/010-image-decoding.md). Keeping a bit cursor and
partial dynamic trees across reads costs parser state but avoids replaying
compressed prefixes or storing a second body. A sink error stops even an
overlapping match. HTTP behavior is unchanged.

On Linux x86_64 with Rust 1.88 the baseline had 40 image tests. The new
API tests first failed to compile without the decoder. All 39 image tests
passed under Cargo and the [standalone build](verification.md#m3-image-decoding).
The moved Huffman test and three new incremental cases passed in inflate.
Fixture hashes and locked offline all-target Clippy with warnings denied
passed for both packages. A temporary cross-check reproduced all original
bytes from 1,000 synthetic Python zlib streams (seed 20261221, levels 0–9,
five strategies, windows 9–15, varied flushes and input splits). No target
memory or Mac checks. Next, add gzip and connect HTTP accounting.

## Stream assembly

**2026-12-21 · Revision 0.9b · F03, S03 · Controlled transport**

TLS previously required each caller to supply exact records. One incremental
buffer now accepts fragmented or coalesced bytes after checking the fixed
header. A malformed length, timeout, incomplete EOF, early response or data
after shutdown retires the hop. This keeps record state with the authenticated
session and costs one bounded copy. The first tests found no byte stream API.

Rust 1.88 on Linux, locked transport tests and strict Clippy passed. The
synthetic guide body matched at six read strides including one byte and
coalesced records. No live network or privileged access. Next, verify the
controlled response through document isolation.

## M6 offline performance evidence

Integration added the six example tests to `make check`. They passed with the
combined Rust 1.88 engine on Linux. The original measurements refer to the
benchmark branch revision retained in this merge.

### Linux rendering baseline

**2026-12-21 · 0.6-safety.2 · G4, V03 · Partial M6**

Ran `sh benchmarks/run.sh` twice in series on clean release build `6c96917`
with Rust 1.88.0 on Linux x86_64. Three warm-ups and 20 measurements per
case per run. [Run A](../benchmarks/results/linux-6c96917-a.txt) showed
substantial spread, so [run B](../benchmarks/results/linux-6c96917-b.txt)
repeated the identical build. Keep both sets separate to expose drift.
Frame columns show median milliseconds with unscaled MAD in parentheses.
Resize columns show median layout milliseconds. Peaks cover the entire
process per case including the validation frame and both scenes.

| Case | Frame A | Frame B | Resize A / B | Peak RSS KiB A / B |
| --- | ---: | ---: | ---: | ---: |
| index | 6.650 (1.083) | 5.250 (0.239) | 0.522 / 0.501 | 7,756 / 7,640 |
| guide | 6.092 (1.020) | 4.017 (0.157) | 0.371 / 0.240 | 7,632 / 7,636 |
| color | 4.454 (1.271) | 3.172 (0.230) | 0.299 / 0.225 | 7,444 / 7,584 |
| 1000 | 0.594 (0.077) | 0.496 (0.016) | 0.111 / 0.107 | 10,056 / 9,924 |
| 10000 | 5.955 (0.725) | 5.106 (0.197) | 1.977 / 1.695 | 16,516 / 16,364 |
| 100000 | 66.403 (4.949) | 55.500 (3.637) | 34.543 / 28.472 | 91,540 / 91,360 |

All 276 iterations passed output checks. An independent calculation from
the raw rows confirmed each frame equaled its six stages, all 96 stage
summaries excluded warm-ups and all 12 process reports included positive
RSS. No failures, timeouts, crashes or skips. No network calls in this path.
The shared VM reported one-minute load averages of 4.78–5.47 on four CPUs
and no power governor. Differences between runs indicate variability at
one revision. No speed claim, regression threshold or p95. Next, repeat
under controlled load on target hardware with alternating builds, instrument
actual traversal and allocation counts and measure native input latency.
No Mac, paired comparison or full workspace checks here. M6 remains open.

### Offline benchmark

**2026-12-21 · 0.6-safety.1 · G4, V03 · Partial M6**

Added a [release example and Linux runner](../benchmarks/README.md) without
changing engine behavior or dependencies. One process per case isolates
peak RSS while serial iterations warm the process. A process per sample
would lose that steady state. Retaining a reference frame costs 1,966,080
bytes but permits exact comparisons without timing the comparison. Fresh
document caches keep paint results independent of prior documents. Reusing
the DOM for narrow layout isolates resize work. Derive expected layout visits
from hidden subtrees to keep instrumentation out of the engine. This cannot
detect repeated visits. The flat generated trees keep depth and glyph variety
constant at the cost of workload diversity.

Linux x86_64, Rust 1.88.0. Tests first failed on the missing example API.
All six [example tests](verification.md#offline-rendering-baseline) passed
in debug and release, including exactly 100,000 nodes, refusal of one more
and detection of one changed channel. The release smoke run with zero warm-ups
and one sample completed all six cases. The largest input was 600,039 bytes
and emitted 99,994 items. Zero samples failed without a completion marker.
Engine formatting, strict locked offline all-target Clippy, shell syntax,
the single-engine guard and all 16 fixture hashes passed.

Next, collect a clean release baseline. No paired builds, target hardware,
native workflow, workspace-wide checks or M6 acceptance in this slice.

## M5 script experiments

After integration, 142 engine tests and the compiled script harness passed
on Linux with Rust 1.88, as did strict all-feature Clippy. The full Mac
verification target now includes the signed script worker checks.

### Bounded DOM edits

**2026-12-21 · Revision 0.6-script.2 · J02, R03, S03 · Component verified**

Use [arena edits](../crates/engine/src/html/dom/mutation.rs) so existing
handles survive moves without a second DOM. Keep detached slots until document
drop instead of recycling them. This consumes the node budget sooner but
prevents stale aliases. A cumulative UTF-8 allowance bounds repeated writes
independently of the VM heap. A single dirty bit favors full recomputation
over per-subtree tracking for the first fixture.

Linux x86_64 Rust 1.88 locked HTML tests passed 15/15, including four new cases
for reciprocal moves and detached roots, stale and cyclic operations, nested
subtree depth, attribute replacement, cumulative bytes and full-arena failure
without content loss. Engine all-target Clippy passed with warnings denied.
No UI or JS path calls these methods yet. Next verify event-driven rerendering.

### Script worker limits

**2026-12-21 · Revision 0.6-script.1 · J01, S01–S04 · Component only**

[ADR 023](decisions/023-script.md) isolates compiled cases in a fresh process.
Use a sorted bounded timer array in place of repeated full scans, trading
shifts for predictable dispatch order without clock sleeps. The first stub
failed the watchdog test. The stack probe exposed QuickJS-NG's specific
“Maximum call stack size exceeded” exception and now checks it explicitly.

Linux x86_64 Rust 1.88 locked script tests, all-target all-feature Clippy
with warnings denied and the single-engine guard passed. The [signed check](verification.md#m5-script-experiments)
passed all 16 cases on arm64 macOS 27.2.1, Rust 1.88 release. Only libSystem
linked directly and only App Sandbox was present. Both synthetic files denied
read and write, connect and listen failed with permission denied, and the
watchdog reaped a native stall. Verified task and promise interruption,
stack and heap exhaustion, queue limits and fresh-process recovery. Exact
heap, stack and time boundaries, aggregate peak measurements, VM-internal
enqueue enforcement, reader responsiveness and production IPC remain open.
Next exercise document mutation under these controls.

## M2 offline profile

### Fixture transactions

**2026-12-21 · Revision 0.6-profile.2 · P01–P04, S03 · Temporary directories**

[ADR 024](decisions/024-offline-profile.md#atomic-local-storage) records the
directory lock and synced replacement protocol. Compact numeric IDs avoid
recording arbitrary addresses but require stable mapping across revisions.
A 256-byte read limit covers the 243-byte maximum with bounded lookahead.
Invalid data blocks edits. Interrupted writes never become restore sources.

The [profile filter](verification.md#m2-fixture-records) passed all 11 tests
on x86_64 Linux and arm64 macOS 27.2.1 with Rust 1.88. Both used only fresh
synthetic directories. Linux browser rustfmt and strict all-target Clippy
passed. Verified lock contention, privacy refusal before directory creation,
schema and payload rejection, links, permissions, stale writes and clearing.
Partial and complete pending files simulate interruption. No process kill,
physical power loss, injected sync failure or migration exercised. A native
caller and restart inspection are still open.

### Offline record policy

**2026-12-21 · Revision 0.6-profile.1 · B10, P01–P04 · Isolated policy**

[ADR 024](decisions/024-offline-profile.md) limits the model to confirmed
bookmarks, opt-in recency and ordered candidate keys. Rejecting decorated
keys entirely loses fragment visits but rules out unintended restores.
A copy per command simplifies rollback for these small lists. A single
revision rejects even unrelated stale changes, so callers must refresh.

On Linux x86_64 Rust 1.88, four targeted [tests](verification.md#m2-fixture-records)
passed with locked offline Cargo, browser rustfmt and strict all-target Clippy.
These cover private edits, invalid inputs, boundary sizes, search, updates,
clearing and stale saves. Persistence and bridge checks follow separately.
No visible UI or normal launch change.

## M4 offline raster worker

### Raster child

**2026-12-21 · 0.6-worker.2 · A03, N01–N02, R05–R09, S01–S03 · Partial S2–S3**

[RasterTab](implementation.md#offline-process-experiment) shares the existing
single-use tab and supervisor with v1. Bind each exchange type to its own
launch mode and reply decoder to avoid version negotiation. The v2 worker
uses borrowed CSS, cached image outcomes, styled layout and pinned CPU paint.
[ADR 025](decisions/025-raster-ipc.md) records expansion and lifetime costs.
Keep the existing synchronous layout callback and a local mutable cache to
avoid decoding unused images or adding a second DOM traversal.

Linux x86_64 Rust 1.88.0. The old worker refused the new launch mode.
The first color probe sampled below the 60 px document. Set the test
background height explicitly to cover its 64 px viewport. All 28 locked
offline all-feature protocol tests passed, including five real [raster
child cases](verification.md#offline-fixture-ipc), plus 25 engine CSS tests
and the browser color test. Strict all-target all-feature Clippy and formatting
passed for engine and protocol, as did the single-engine guard. No full
workspace or Mac tests here. Next, compare the color page byte for byte
in portable and signed test children.

### Raster IPC v2

**2026-12-21 · 0.6-worker.1 · A03, R08–R09, S01–S03 · Partial S2–S3**

Added the [v2 codec](decisions/025-raster-ipc.md) with separate request
and frame limits. Use a bounded packet and borrowed resource slices before
copying into the document. The extra request copy avoids applying records
while a malformed suffix could still invalidate them. Keep non-link regions
to stop clicks through overlapping content. The driver alone determines
pixel allocation. The existing v1 checks now take an explicit version.

Linux x86_64 Rust 1.88.0, the missing API first failed compilation. All 23
locked offline protocol tests passed, including seven [raster vectors](verification.md#offline-fixture-ipc)
and all 16 previous cases. Strict all-target all-feature protocol Clippy,
protocol formatting and the single-engine guard passed. No child rendering,
Mac or workspace-wide verification in this slice. Next, bind v2 to the worker.

## Escaped color functions

**2026-12-21 · Revision 0.9c · R05, V02, X1**

The tokenizer consumes escaped function names as borrowed slices and decodes
their characters during comparison. This avoids allocating a string per token.
Unsupported escaped selectors still invalidate the entire list. The two pinned
failures reproduced on Linux, then became unexpected passes after the fix.
Both computed the exact expected RGB channels. Removed both failure allowances
and added direct assertions for the literal spelling, both escaped spellings,
hex length, invalid scalar values and whitespace boundaries.

Rust 1.88 debug and release each matched all 90 selected upstream vectors
with no failures, skips, crashes or timeouts. All 26 CSS tests and strict
engine Clippy passed. No broader CSS compatibility claim. General identifier
escapes and the excluded modern color syntax remain unsupported.

## Offline CSS color vectors

**2026-12-21 · Revision 0.6-wpt.1 · R05, V02, X1 · Partial M6 evidence**

The [manifest](../tests/wpt/README.md) pins four WPT sources and the license at
`b8217f317aaa5186cfff734334c4620f574481ce`. The Rust runner uses the original
rows as data to avoid transcription drift and script execution. Exact RGBA8
comparison fits the engine API but loses sub-byte precision. For invalid
colors, preserving a previous declaration distinguishes rejection from a
reset or inheritance. See [ADR 027](decisions/027-offline-wpt.md).

The initial comparison found two failures. Computed RGB lines 49 and 50
both inherited red instead of producing `#003366ff`. The tokenizer rejects
escapes in the function name. The runner retains both as failures and
rejects a changed result, including an unexpected pass.

On Linux x86_64 with Rust 1.88, all five hashes matched. The [offline checks](verification.md#offline-css-color-vectors)
in debug and release each completed 90 selected vectors with 88 matches,
2 expected failures, 0 unexpected failures, 0 unexpected passes, 0 skips,
0 crashes and 0 timeouts. All three Rust tests passed in each build.
The 25 existing CSS tests, engine formatting, targeted Clippy, single-engine
guard and documentation checks for 27 documents passed.

No engine changes, macOS run, JS harness, CSSOM or live tests. Escaped
function names remain unsupported. Recheck both cases when tokenizer work
is in scope. M6 still requires M4, M5 and the remaining compatibility checks.

### Raster parity

**2026-12-21 · 0.6-worker.3 · A03, R05–R09, S01–S03 · Partial R4–R5 and S1–S3**

The [portable test and signed harness](verification.md#offline-fixture-ipc)
share a direct in-process fixture render. Predecode the three pinned images
and supply the known sheet independently of worker resource handling.
Compare every RGBA byte on the same host, then compare the link and its
adjacent rows against scene hit testing. A fixed screenshot would catch
shared engine changes but require a separate baseline review. This test
isolates process parity. It cannot detect shared engine defects.

Rust 1.88.0 on Linux x86_64 and arm64 macOS 27.2.1. Locked offline all-feature
protocol tests passed 29/29 on each, including v1 regressions. Strict all-target
all-feature protocol Clippy and fixture hashes passed on each. Linux protocol
formatting and single-engine guard passed. Each debug child matched all
7,372,800 bytes at 1,024 × 1,800 and the return link.

On the Mac a checksum-verified temporary source archive passed
`make -f tests/protocol.mk sandbox-test`. The signed release child matched
the same bytes and link against its local render. The signature and exact
App Sandbox entitlement passed. Only libSystem linked directly. The three
positive controls succeeded, all six file, profile and loopback probes
reported permission denied, and the signed v1 layout, cancellation, failure
preservation and recovery checks passed.

Next, integrate the synthetic broker driver. No native shell or workspace-wide
run here. The test bundle does not establish production launch, cross-document
storage isolation or aggregate CPU and memory limits. Public inputs, scripting
and distribution remain gated.

### Offline forms and fetch

**2026-12-21 · Revision 0.6-script.4 · J03, N04, S03 · Component J3**

Compare the GET URL and POST bytes inside the disposable worker. Reuse the
resource URL resolver and exact allowlist, never the broker. Separate edited
input values from attributes to preserve defaults. Retain up to eight
submissions for observation instead of passing requests over IPC. This costs
bounded local memory but avoids any persistence or body transfer. Schedule
a fixture read on a virtual timer so handlers can observe ordering
without transport. The limited form subset omits submitter overrides, nested
or associated controls, keyboard editing, validation and native navigation.

Linux x86_64 offline locked and signed arm64 macOS 27.2.1 release passed all
22 [worker cases](verification.md#m5-script-experiments) with Rust 1.88.
Both fixture checksums and script Clippy with all targets and features
passed on both machines. Linux formatting and single-engine guards passed.
Verified exact Unicode encoding, duplicate order, cancellation, fresh state,
8 KiB and eight-submission boundaries, deferred fetch, one-shot text and
13 local denials with zero observations. The Mac repeated all six sandbox
denials. No system-call trace or whole-browser suite was run for this slice.
M5 stays open for integration, general VM limits and remaining S1–S3 checks.
No change to public or app scripting.

### Event and render replay

**2026-12-21 · Revision 0.6-script.3 · J01–J02, R08–R09 · Partial J1–J2**

Run compiled classic sources after parsing. This avoids parser reentry at
the cost of parser-blocking script semantics. Document-local wrapper indices
retain identity across moves. A fixed dispatch path survives target removal.
Render at selected checkpoints with the existing CPU painter instead of
transferring pixels from a worker. This exercises dirty state, skips and
exact replay without granting IPC authority.

One Linux run returned a generic script failure for the loop case before
interaction support. Four direct probes returned the expected deadline and
the cause was not reproduced. The task clock now starts after fixed API
bootstrap under the outer watchdog. Timer turns are charged across individual
ticks so stepping cannot bypass the drain ceiling.

Linux Rust 1.88 offline locked script suite and all-target all-feature Clippy
passed. Signed arm64 macOS 27.2.1 release repeated the denials and passed all
18 cases. [J1](verification.md#m5-script-experiments) matched event, promise,
timer and text order, then exact reference pixels. J2 dropped the old DOM
with a timer pending and proved the next VM had no callback. This models
replacement between turns, without native navigation or mid-callback UI
cancellation. Next verify in-memory submissions and fixture fetch.

### Interrupted profile save

**2026-12-21 · Revision 0.6-profile.4 · P01–P04, V01 · Process boundary**

Extracted staging so a child test can run the real write and sync before
exiting without dropping the directory lock. This avoids a timed kill and
production fault switches. It exercises a single interruption point.

All 14 [profile cases](verification.md#m2-fixture-records) passed with
Rust 1.88 on x86_64 Linux and arm64 macOS 27.2.1. The child exited at the
expected point. The parent found a complete stage, no private marker in
child output or committed bytes, a retained bookmark, empty history and
tabs, and a usable lock. It rejected an old revision and accepted a fresh
edit. Linux browser rustfmt and strict all-target Clippy passed. Both native
self-tests passed again with Swift 6.4.2. Unverified cases include power
loss, sync failure, full app relaunch, OS logs and interactive privacy checks.
No migration or ordinary profile access was enabled.

### Profile bridge

**2026-12-21 · Revision 0.6-profile.3 · A01–A03, B10, P01–P04 · Offscreen checks**

The [native calls](decisions/024-offline-profile.md#native-calls) accept
versioned, length-delimited values to avoid NUL truncation. Per-call locking
and owned replies avoid cross-window handle sharing at the cost of copies.
Swift keeps window mode fixed, refuses main-thread I/O and never refreshes a
queued revision automatically. Only self-tests invoke the client. Normal
launch, AppKit controls and the renderer are unchanged.

[Profile checks](verification.md#m2-fixture-records) passed 13 Rust tests on
Linux x86_64 and macOS 27.2.1 arm64, Rust 1.88. Strict Linux browser Clippy,
rustfmt and the single-engine guard passed. Both debug and optimized
Swift 6.4.2 self-tests passed with the final profile success line. Denied
private operations and invalid addresses left identical file bytes.
Verified search, edits, opt-in tabs, stale writes and reload with a new
client. This does not exercise a second process, OS logs or signed-container
access. Visible confirmation, controls and lazy tab activation await UI work.

## Single-engine gate review

**2026-12-21 · Revision 0.6-audit.1 · D0, G1–G4, M2–M5, V01–V04 · Open gates**

Reviewed `b50d887` against [ADR 013](decisions/013-one-engine.md) and the
acceptance cases. The [checklist](gates.md) pairs existing assertions with
the next checks. Keeping a dated snapshot avoids a second specification
but requires rechecking the cited paths after integration. No behavior,
entitlement, privacy default or acceptance criterion changed.

Prioritize independent R4/N1 geometry and pixel expectations alongside
B2/B5 shell cancellation and recovery. The signed worker probes leave
real launch, broker isolation and aggregate cost open. J2 replacement
occurs between timer turns. Keep network privilege subject to
[owner direction and review](gates.md#before-adding-network-privilege).

Linux x86_64, Rust 1.88. Inspected normal dependencies with
`cargo tree --offline --locked -e normal -p browser -p protocol -p script -p transport`.
Neither browser nor protocol pulls in the script VM or transport.
A local comparison against the verification tables found all 21 distinct
case IDs, with S1 split into host and shared checks. The documentation
check validated 33 documents and the single-engine guard passed.
No runtime suites, Mac, network or personal data used in this review.

## Broker DNS lifecycle

**2026-12-21 · Revision 0.11b · F01–F03, N02 · Controlled input**

A ticket now holds the pending DNS pair. This costs one small copy of the
request but binds incoming answers to the active hop. Cancelling or timing
out retires the pair and a rejected address cannot be resubmitted with one
family omitted. TLS receives the validated pin and checks the original name.

The first regression lacked the ticket API. Linux Rust 1.88 then passed
three [resolution tests](../crates/resources/tests/resolution.rs), strict
Clippy and the controlled pipeline with synthetic DNS bytes. Both child
renders matched 7,372,800 RGBA bytes. No DNS traffic or socket access.

## Offline DNS messages

**2026-12-21 · Revision 0.6-dns.1 · F02, S03 · Partial M4, N2**

[ADR 030](decisions/030-offline-dns.md) binds paired A and AAAA messages to
one planned GET. Keeping both replies private until pinning costs a second
message but prevents early selection from hiding a denied answer. A small
owner map handles out-of-order aliases without trusting wire order. Reject
incomplete alias replies instead of issuing follow-up queries. Reuse the
existing address checks and leave the broker and live gates unchanged.

The [tests](verification.md#offline-dns-messages) first failed to compile
without the DNS API. On Linux x86_64 Rust 1.88.0 locked offline debug and
release each passed 12 DNS, two budget and five GET tests. Both rejected
malformed, incomplete, divergent and mixed private answers and exercised
all DNS limits. Resource formatting, strict all-target Clippy and the
single-engine guard passed. The documentation check validated 33 documents.
The dependency tree still contains only local inflate. No live DNS, sockets,
Mac or whole-workspace checks. Next, bind
the [pair to a broker ticket](implementation.md#offline-dns) and exercise
cancellation and deadlines through the controlled TLS exchange.

## Offline action policy

### Synthetic transfers

**2026-12-21 · Revision 0.6-authority.2 · B3–B4, B11–B12, P01–P04, S01–S03 · Partial M2**

Extended [ADR 033](decisions/033-offline-actions.md#synthetic-transfers).
Two compiled samples avoid path access. A single memory stage serializes
collision checks and publication, trading concurrency for straightforward
revocation and cleanup. A failed destination consumes the grant. Ordinary
and private tabs share no completed entries. Only the shell can request
metadata. No automatic opening, profile edits or host file authority.

The transfer tests initially lacked chooser and download APIs. Linux
x86_64 Rust 1.88 passed all 18 [action tests](verification.md#m2-synthetic-transfers)
in both locked offline debug and release runs, including 12 transfer tests.
They verified one selection, stale callback refusal, cancellation and retry,
byte order and progress, duplicate refusal, name and capacity boundaries,
independent clearing and final private close. Strict all-target browser
Clippy, formatting, the single-engine guard and 35-document check passed.
No Mac, native UI, filesystem quarantine or crash tests. B3 and B4 remain
open for [shell evidence](gates.md#m2--shell-and-privacy).

### Foreground decisions

**2026-12-21 · Revision 0.6-authority.1 · B4, B12, N01–N02, S01–S03 · Partial M2**

Added the [trusted shell model](decisions/033-offline-actions.md). One
foreground slot avoids queuing intent across focus changes, at the cost of
a fresh decision after interruption. Reference identities distinguish even
same-address reloads and prompts across owners without global counters.
The reader, native app and entitlements are unchanged.

The six [decision tests](verification.md#m2-foreground-decisions) first
failed to compile without the API. On Linux x86_64 with Rust 1.88, all
six passed. They verify attributed prompts, default denials, a single inert
handoff per confirmation, stale replies, revocation and the 16-document
limit. Strict browser Clippy, formatting, documentation and single-engine
checks passed. No Mac or UI tests. Next, exercise chooser and download
decisions with synthetic bytes. B4 still needs native evidence.

## Fixture worker limits

### Signed worker resource samples

**2026-12-21 · Revision 0.6-limits.2 · S03, V03 · Partial M4**

[Signed measurements](verification.md#signed-worker-resource-samples) on an
18 GiB M3 Pro, macOS 27.2.1 arm64, Rust 1.88 release, App Sandbox only.
The [raw data](../benchmarks/results/mac-limits-2.csv) includes the first run
for each workload. Fresh processes avoid cross-case peak contamination at
the cost of counting startup. Excluding warm-ups, median total CPU was
5,452 µs for layout and 292,483 µs for raster (ranges 5,430–5,476 and
290,871–304,730). Raster transferred 34,718,028 bytes. Maximum observed
RSS was 156,401,664 bytes for a child and 38,404,096 for the driver.
No machine isolation or power control. These samples size candidate limits
and cannot establish an upper bound or a performance change.

The signed harness and strict release protocol Clippy passed. All samples
verified. Process controls, concurrent loads, allocator instrumentation,
shell and broker costs remain open.

### Worker storage probe

The combined Mac suite reproduced the shared empty name after preventing
file growth. A separate development experiment adding a deny-by-default
launcher policy to an ad hoc signed test worker failed before layout,
including a retry with dynamic loader support. No launcher policy entered
the app. A successful isolation test requires both denied side effects and
a working renderer. Public inputs remain blocked.

**2026-12-21 · Revision 0.6-limits.1 · S01–S04, A03 · S1 blocked**

The signed Mac worker created a one-byte file in its own App Sandbox home.
A second process reopened it and observed length one, failing the new
test. The temporary directory did not have a verifiable container suffix,
so the probe checks the sandbox home and uses an exclusive random name.
[ADR 035](decisions/035-worker-limits.md) restricts growth instead of relying
on cleanup. With the restriction, Darwin delivered SIGXFSZ and the second
process still opened and removed the empty file. Metadata remains shared.

On arm64 macOS 27.2.1 with Rust 1.88, [sandbox-test](verification.md#signed-fixture-worker)
passed the strict signature, sole App Sandbox entitlement, controls, six
denials, marker, layout, cancellation, recovery and both pixel comparisons.
Direct links were libSystem and libiconv. Strict all-feature protocol Clippy
passed on Mac and Linux. Linux passed six process tests. No shell, broker
isolation or distribution check. Require a separate storage boundary.

### Renderer process controls

**2026-12-21 · Revision 0.6-limits.3 · S03, A03 · Partial M4**

[ADR 035](decisions/035-worker-limits.md#cpu-and-resident-memory) adds
verified CPU and file limits before dispatch and a parent-side RSS check
during supervision. The signed CPU test first reached its failure cutoff
without a signal. With the limit installed it received SIGXCPU. The first
RSS check rejected a successful raster launch during teardown. A diagnostic
run reproduced ESRCH before waitable exit. Now only that error permits
waiting for the required exit status under the existing deadline.

On macOS 27.2.1 arm64, Rust 1.88, 35 debug and release protocol tests passed,
including the lowered RSS threshold, adjacent byte values and task errors.
The signed harness passed the [probes and workloads](verification.md#signed-fixture-worker).
[Final samples](../benchmarks/results/mac-limits-3.csv) on the same M3 Pro
gave median aggregate CPU of 5,568 µs for layout and 309,381 µs for raster
(excluding warm-ups). Raster child and driver peaks reached 156,450,816
and 38,387,712 bytes respectively. No paired comparison. Linux passed
32 debug protocol tests. Strict all-feature Clippy passed on both hosts.

The RSS check can miss transient spikes. No exact CPU signal timing,
per-allocation accounting, descendant limits, concurrent load, hostile
signal handling or integrated shell verification. S1 storage remains open.

### Script budget boundaries

**2026-12-21 · Revision 0.6-interaction.4 · J01–J02, S03 · Partial J2**

Use the [same clock comparison](../crates/script/src/runtime.rs) for VM
interrupts and task returns. Check supplied instants around 100 ms to avoid
scheduler noise without giving scripts clock control. Bisect recursion
depth per worker because native frames vary with the ABI and optimization.
This costs extra calls and cannot establish the exact stack byte boundary.
A rooted buffer keeps the heap positive control observable. The 64 MiB
limit includes VM state, so even a payload one byte smaller must fail.

The first task-time case returned unknown case. The locked offline Rust
1.88 debug and release suites on Linux x86_64 and signed release on arm64
macOS 27.2.1 passed all 42 invocations. Only the instant 1 ns before the
deadline passed. The 63 MiB buffer fit and requests at 64 MiB and ±1 byte
returned heap failure. Two adjacent successes and two stack errors matched
the measured recursion edge. The Mac repeated strict signature validation,
only App Sandbox, direct libSystem only and six denials. Linux strict
all-target all-feature Clippy and eight count-only traces passed again.
Both fixture hashes passed on each platform. No whole-browser run, exact
allocator or stack byte measurement, native interrupt latency measurement
or public scripting. Next follow the [open J2 and J3 checks](gates.md#m5--offline-interaction).

### Fixture job accounting

**2026-12-21 · Revision 0.6-interaction.3 · J01–J02, S03 · Partial J2**

[ADR 034](decisions/034-job-admission.md) adds promise observation alongside
registration checks. A checkpoint cap alone admitted 1,000 async calls
plus a timer in either order. With 1,001 async calls or thenables the
first job ran and hit the deadline. A caught job refusal followed by timer
exhaustion returned the second failure. Replaced built-ins also interfered
with dispatch. Bind queue operations before scripts, retain the first
refusal and stop on observed overflow before draining the next job.
The secondary budget can reject harmless promises and cannot veto every
native enqueue. No VM patch or new dependency.

Linux x86_64 debug and release and signed arm64 macOS 27.2.1 release on
Rust 1.88 passed all 37 [worker invocations](verification.md#m5-script-experiments).
At 999 and 1,000 all expected continuations ran. Both mixed orders failed
at the excess registration. The two 1,001 cases now stop with job failure
before their first stalled callback. Cancellation and dispatch released
timer capacity. The signed run repeated navigation and silent form checks,
strict verification, only App Sandbox, direct libSystem only and all six
permission denials after positive controls. Both fixture hashes passed
on Mac. Linux all-target all-feature strict Clippy passed. Native shell,
target syscall observation and hard VM admission remain open. Next check
task and allocation boundaries.

## Renderer storage assessment

**2026-12-21 · Revision 0.6-containment.1 · M4 · A03, S01–S04 · S1 blocked**

[ADR 038](decisions/038-renderer-storage.md) compares Apple's Enhanced
Security helper extensions with a Rust renderer compiled to WebAssembly.
Check the native option first because the signed process itself can share
filenames. Apple documents process reuse and leaves container denial
unconfirmed. A module with no imports removes guest filesystem access but
adds a trusted interpreter, needs owner approval and leaves the host exposed.
Neither changes the [observed failure](#worker-storage-probe).

Reviewed Apple, W3C, Rust and Wasmi documentation against the fixture
worker, signing checks and deployment target. On Linux, `python3 tests/documentation.py`
validated 40 documents, all ten external citations resolved and the diff
passed whitespace checks. No implementation, dependency, entitlement or
gate change. No Mac, isolation experiment or public load.
Next, establish whether a signed helper can deny metadata and preserve
fresh processes, resource controls and verified exit before integration.

## M4 broker connector

### Controlled broker I/O

**2026-12-21 · Revision 0.6-connector.1 · F01–F04, N02, S01–S03 · Partial N2–N3**

The separate [broker library](../crates/broker/src/lib.rs) drives one
controlled hop over injected peers. [ADR 037](decisions/037-controlled-connector.md)
records ownership, waits and cancellation. Reuse the DNS parser, scheduler,
exchange and test TLS peer. A synchronous driver simplifies cleanup but
serializes work. A sentinel byte detects oversized datagrams. An 8 KiB
scratch buffer keeps individual TCP reads fixed across record boundaries.
Only the test build needs the independent server and certificate generator.

Initial tests lacked a driver. Two more tests caught a duplicate call
cancelling a resolution and a stale hop claiming its successor's timeout.
Claim the pair before ticking and leave a preexisting owner alone. All
15 [controlled cases](verification.md#controlled-connector) then passed
in locked offline debug and release on Linux x86_64 with Rust 1.88.
A debug test binary replay under `strace -f -qq -e trace=%network` recorded
zero network calls. Package formatting, strict all-target Clippy, dependency
inspection, documentation and single-engine checks passed. No browser
linkage, live operation, Mac checks or workspace suite. Next type-check
the socket boundary separately while keeping activation closed.

### Inactive socket adapter

**2026-12-21 · Revision 0.6-connector.2 · F02–F03, S01–S03 · Partial N2–N3**

Type-check numeric connected UDP and timeout-bound TCP under
[ADR 037](decisions/037-controlled-connector.md#inactive-socket-boundary).
Use standard Rust sockets with no new dependency or permission. An empty
receiver type prevents opening sockets even if the unit build is selected.
The address test performs only a family and port calculation. No live mode.

On Linux x86_64 with Rust 1.88 the first build lacked the adapter and
TCP stall fixture. Locked offline debug and release each passed one unit
and 17 integration cases, including zero I/O on duplicate IDs or literal
hosts and no retry on a TCP stall. All four [test binary traces](verification.md#controlled-connector)
recorded zero network calls. The release dependency file omitted the
socket module. Package formatting, strict all-target Clippy, documentation
and single-engine checks passed. No whole-workspace, target Mac, runtime
socket or sandbox testing. Target verification and the
[activation prerequisites](gates.md#before-adding-network-privilege) remain open.

## Inert response metadata

**2026-12-21 · Revision 0.6-controls.1 · F02–F04, S03 · Partial M4 N2–N3**

The [static classifier](../crates/resources/src/policy.rs) accepts nine
bounded fields on controlled 200 responses. It discards them after checking
the [grammar and assumptions](decisions/041-inert-metadata.md). Keeping
redirects on the original list costs compatibility but avoids extending
authority for a subsequent hop. Tolerate legacy spaces and tabs around
the charset separators only. Stripping all whitespace could turn an invalid
encoding into an accepted one. No new dependency, cache or request fields.

Linux x86_64, Rust 1.88.0. Against the previous policy the new positive
fixtures failed with Policy or MediaType, including the broker document.
All 80 tests passed under `cargo test --locked --offline -p resources`
and again with `--release`. [Bytewise tests](verification.md#static-response-policy)
covered the 256-byte boundary, dates, duplicates, framing conflicts and
policy refusals. After cancellation the fake transport recorded two fresh
identical stylesheet GETs without validators or Referer. The broker charged
all 13 bytes, including the cancelled body. Package formatting, strict
all-target Clippy, fixture checksums, the single-engine guard, validation
of 43 documents and staged whitespace checks passed.

No workspace or Mac run, sockets, live input, cache persistence audit or
claim of general HTTP compatibility. Review these assumptions again with
the [integrated loader](gates.md#m4--static-browsing) before any public use.

## Offline TLS interoperability

### Discarded session tickets

**2026-12-21 · Revision 0.6-trust.3 · M4 component · F03, S03**

The [ticket parser](../crates/tls/src/tickets.rs) accepts split and
coalesced NewSessionTicket messages and returns zero application bytes
for those records. The existing session result preserves the transport
API at the cost of hiding control progress. [ADR 040](decisions/040-tls-interop.md)
records the limits, extension policy and decision to avoid caching.
The shared peer uses named settings so ticket issuance can vary without
changing the original controlled exchanges.

The independent rustls peer initially sent no tickets. Offering PSK-DHE
mode without a PSK triggered issuance and the original session rejected
the records. After implementation, seven and eight tickets preserved
the exact request, response and authenticated EOF. Nine retired the
session. Adjacent size, lifetime and extension limits, all splits of two
sample tickets, malformed inputs, interleaving and KeyUpdate passed.

On Linux x86_64 Rust 1.88 all 32 locked offline TLS tests passed in debug
and release. Eight offline transport tests also passed in debug. Strict
all-target TLS Clippy passed after removing a redundant test allocation.
TLS formatting, documentation and single-engine checks passed. No live
requests, macOS evidence, resumption support or change to public authority.
Review the remaining protocol and isolation requirements before integration
with any live transport.

### TLS signature choices

**2026-12-21 · Revision 0.6-trust.2 · M4 component · F03**

[ADR 040](decisions/040-tls-interop.md) adds SHA-384 with the existing
primitives. Public RSA vectors keep signing keys out of the tree and avoid
a runtime key generator. They exercise the verifier separately from the
full P-384 and P-256 handshakes. Mark the fixtures as binary so Git never
normalizes line endings in raw signature bytes.

On Linux x86_64 Rust 1.88 the P-384 peer initially found no common scheme.
The SHA-384 RSA path and proof cases also failed before implementation.
All 25 locked offline TLS tests then passed, including both PSS proofs
and rejection of PKCS#1 proofs. All six fixture checksums, TLS formatting,
strict all-target TLS Clippy, documentation and single-engine checks passed.
No full RSA peer, public trust path or live I/O tested. Public access remains blocked.

### Offline root selection

**2026-12-21 · Revision 0.6-trust.1 · M4 component · F03, S04**

[ADR 040](decisions/040-tls-interop.md) adds an opt-in static set without
changing the explicit DER constructor used by controlled transports.
Borrowing the pinned slice avoids cloning 112 anchors per flight. Unlike
platform trust, every update requires a reviewed dependency change.

Cargo fetched only the root package for this slice. On Linux x86_64 Rust
1.88 the new handshake case first failed to compile without the constructor.
All 22 locked offline TLS tests then passed. The private peer succeeded with
its anchor and failed under Mozilla trust. Invalid names failed before
ClientHello. The normal TLS tree added only webpki-roots 1.0.12 and kept
rustls and rcgen test-only. Formatting, strict all-target TLS Clippy, docs
and single-engine checks passed. No positive public chain, live I/O, Mac build
or release review. The isolation gate remains closed.

## Controlled broker receipts

**2026-12-21 · Revision 0.6-receipts.1 · A03, B06–B09, F01–F04, N01–N02, S01–S03 · Partial M4**

[ADR 047](decisions/047-broker-receipts.md) replaces the [v1 wire](#controlled-broker-process)
in the offline example. Each success binds a canonical final URL and body to
the pending tab, generation, sequence and role. The host independently checks
the initial target and final origin. It pays for another parse and one base
URL so redirects can never transfer authority. Queries are refused because
removing one could change the requested resource. Only the fragment-free
key or reference crosses the pipe. Local refusals count toward the attempt
ceiling without consuming a wire sequence.

The old response could neither identify a redirect destination nor separate
a stalled child from an ordinary failed image. V2 carries fixed failure codes
and validated status numbers. The existing workspace TLS crate is now a
direct broker dependency for matching certificate errors without inspecting
diagnostic strings. The transport already required it. No external dependency
or lockfile change. Both peers drop the document on every timeout. This
can forfeit remaining images, while 404 still allows subsequent requests.
The new receipt tests first failed to compile against the body-only API.
The initial example also denied the new stylesheet redirect until its
compiled fixture was added.

On Linux x86_64 with Rust 1.88, [broker checks](verification.md#controlled-broker-process)
passed in debug and release, 31 tests plus standalone child checks in each.
Wrong trust sent no GET. HTML and CSS redirects returned their final paths.
Mixed IDs, roles and versions, invalid final URLs, status forgery, origin
changes and query redirects failed closed. A stopped control read reaped its
child. Simulated I/O, header and total deadlines each left a queued request
unread. A stalled image made the next fetch stale. The 404 case still
delivered three later images. Broker formatting, strict all-target Clippy,
documentation and the single-engine guard passed. The normal dependency tree
excluded rustls and rcgen. Release library inputs excluded socket and peer
fixtures. The Linux release trace showed 13 child launches with empty
environments, no network calls and no profile or fixture file opens.

Next verify trusted shell commit and history behavior for B2 and signed
raster integration for B6 static. No Mac, full workspace, sandbox, live
connection or public browsing checks in this slice. Public access stays
blocked.

## Controlled broker process

**2026-12-21 · Revision 0.6-ipc-broker.1 · A03, F01–F04, N01–N02, S01–S03 · Partial M4**

[Private pipes](decisions/042-broker-ipc.md) now carry one controlled
document and up to 64 reference attempts in sequence. One child keeps the
scheduler's final base and budgets across discovery passes. This trades
parallelism for simple cancellation and avoids reconstructing origin state
from renderer input. The [Cargo example](../crates/broker/examples/controlled-broker.rs)
keeps test certificates and the reference server out of normal builds.
The harness pays for a fresh peer on each hop and one I/O thread per
exchange. The watchdog can interrupt blocked pipes independently.

The first process test lacked the IPC entry point. A later TLS cancellation
surfaced as generic failure. A dedicated empty cancellation reply now retires
the generation. Cargo forwarded test filters to the example, initially
causing a failed launch. Filtered test builds now run the whole self-check.

On Linux x86_64 with Rust 1.88, [broker checks](verification.md#controlled-broker-process)
passed in debug and release, 23 tests plus the standalone process checks in
each build. The process delivered exact HTML, CSS and three images after
a redirect. Wrong origins, file references, stale generations, mistyped
media, a local 404, stop, TLS cancellation and attempt exhaustion behaved as
expected. A replayed stylesheet reply failed on an OS pipe. Strict all-target
broker Clippy, formatting and documentation checks passed. Normal dependencies
excluded rustls and rcgen. Release library inputs excluded sockets and peer
fixtures. Each traced run launched six children with empty environments.
No network calls. Child opens covered only runtime libraries, loader cache
and process maps. A trace establishes observed use only.

Next connect the [signed rendering harness](implementation.md#controlled-broker-process).
The expiry test uses a buffered reply and expired deadline. Real stalled
process timing, OS denials, descriptor review, cross-tab scheduling, signed
Mac verification and full workspace tests remain outside this result.
No public loading, entitlement, reader or script changes.

## Provisional reader navigation

**2026-12-21 · Revision 0.6-nav.1 · M2 B2, B5, N01–N02 · Rust fixtures verified**

The [reader](implementation.md#provisional-reader) now uses a single pending
plan and a transferable preparation job through the existing synchronous
entry point. [ADR 046](decisions/046-reader-navigation.md) explains why a
weak reference and a final ticket check replace waiting for old jobs.
The caller still bounds worker concurrency. A viewport change can cost an
extra layout. Dropping the reader retires queued work without a new close
command. The pending label stays separate from the committed address.

On Linux x86_64 with Rust 1.88 and unchanged fixtures from `f7572a4431ee`,
`cargo test --offline --locked -p browser` passed all 64 tests, including
15 new [navigation cases](verification.md#m2-provisional-navigation). The
delayed guide and ready color jobs issued two fixture requests and parsed
twice. Only color committed. Four and five redirects succeeded, six failed.
Tests first exposed a redirect accepted on a fragment and duplicate history
on redirected traversal. Both now pass. A rejected token, synthetic 404,
transport failure, stop, closed tab and stale input preserved the prior
commit. A synthetic idle failure needed explicit reload. No automatic retry.

Browser formatting, strict all-target browser Clippy, fixture hashes, the
single-engine guard, documentation validation and staged diff checks passed.
The native caller remains synchronous. No Mac, workspace-wide or live
checks ran here. [B2 and B5](gates.md#m2--shell-and-privacy) still need
native delivery, draft and certificate handling, worker termination and
unclean restart evidence. Public access remains disabled.

## Evidence index

**2026-12-21 · Revision 0.9a · D0, G4**

The log now links to dated component records. This preserves the original
measurements and limitations without mixing them into current status.
A new documentation check reproduced two misplaced revision tables.
Restored the rows to the revision history and removed an unrelated source
line that split the table. The check validates links, anchors, table shape,
revision placement and decision coverage on each `make check`. It requires
Python 3 and does not fetch external links. It passed all 26 documents after
the repair and `make check` passed 241 tests on Linux with Rust 1.88.

## Controlled HTTPS

**2026-12-21 · Revision 0.9 · F01–F04, N02–N03, S01–S03 · Partial M4**

[Exchange](../crates/transport/src/lib.rs) binds a broker ticket to one
pinned peer and TLS identity. No handshake may release a GET after timeout.
Complete TLS shutdown and HTTP framing are both required. One connection per
hop avoids stale state across redirects at the cost of another handshake.
The reader itself does not link the transport. See [TLS](decisions/020-tls.md)
and [broker policy](decisions/022-offline-broker.md).

The first integration test had no exchange implementation. After wiring,
the synthetic peer saw an exact GET with the query but no fragment, and
the complete color study body returned byte-for-byte. Wrong identity and
trust anchor, timeout, cancellation, premature EOF and data after closure
were rejected. The Linux x86_64 `make check` and arm64 macOS 27.2.1
`make verify` passed 241 tests with Rust 1.88. Both native builds passed
reader, shell, text and shortcuts. The signed fixture worker passed its
positive controls and all six denials. The license copy matched.

No live DNS, sockets, ambient trust, application traffic or public rendering.
Next, exercise the complete controlled path into isolated pixels, bound
aggregate work and review the public security gate separately.
