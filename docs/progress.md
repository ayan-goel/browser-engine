# Project progress

**Current stage** · M1 and M3 passed for the controlled fixtures. M2 remains open.
M4 components run on controlled input. Public access, scripts and distribution
remain disabled in the app.

See [milestones](../SPEC.md#milestones), [decisions](decisions/README.md) and
[earlier evidence](progress/2026-12-21.md). Newest entries come first.

## Launcher access checks

**2026-12-22 · Revision 0.22 · M4 · A03, S01–S03 · Test only**

[Two positive controls](decisions/049-launch-study.md#external-access-checks)
first opened both synthetic files for reading and writing, connected
to the temporary loopback listener and bound a second socket. After
signing, the service required all six permission denials before opening a
session. Each child required the same denials before releasing its reply.

On arm64 macOS 27.2.1, `make launcher-test` passed for the service and
all 29 children returning data. The cancellation case never received
input. The driver detected no additional connections or file changes.
All three signing mismatches, exact replies and storage controls passed.
The color page took 213.480 ms with probes enabled in this run. No
production authority, browser wiring, live networking or gate change.
The study does not cover UDP, IPv6, other services or native compromise.

## Launcher storage controls

**2026-12-22 · Revision 0.21 · M4 · A03, S01–S03 · Test only**

The [launcher](decisions/049-launch-study.md#cross-tab-storage-control) leaves
a unique empty marker after the first tab. All three native wrappers for
the second tab must see it. A separate probe module must fail all seven
guest operations in each of three instances before a reply can leave the
process. This checks denial despite a shared name. It also shows exactly
why the native host remains trusted.

The initial run stopped on the first scan. The inherited sandbox with an
empty environment did not resolve the marker using the child's home lookup.
Using the build machine's fixed study container and a per-build UUID
restored the native positive control. Two runs on arm64 macOS 27.2.1
passed 30 children, exact replies, guest denials and three signing controls.
The final run left no test markers and returned the color frame in
218.288 ms including probe work. On Linux, `sh tests/isolated.sh` and
optimized strict Clippy with the probe feature passed. Native external
access on this route and public readiness are separate checks.

## Offline trust filter

**2026-12-22 · Revision 0.20-trust-filter.1 · M4, F03, S04 · Offline only**

[ADR 056](decisions/056-trust-filter.md) narrows ordinary broker trust
from 112 to 109 anchors. Exclude all three dated keys even for old chains
to avoid adding a certificate parser. Pin the complete input separately
so an equal-size substitution cannot silently change trust. Reuse the
immutable result across flights at the cost of retaining one filtered
list per process. Explicit fixture trust and webpki checks are unchanged.

The [membership regression](../crates/tls/src/certificate/roots/tests.rs)
first failed on the original unfiltered set. All five trust tests then
passed, including key renaming, reordering, drift and exact preservation
of the one `.tr` constraint. Offline, the cached roots archive matched
the lock and the license matched the bundled copy. Python hashlib and
OpenSSL checked all 112 PEM fingerprints and exported key contents
against the cached source. The independently computed snapshot digest
and all three certificate and key pins matched ADR 056.

On x86_64 Linux with Rust 1.88.0, `cargo test --locked --offline -p tls -p transport -p broker`
passed 79/79 in debug and 79/79 with `--release`, none ignored, plus
the controlled example in both builds. The ordinary driver rejected the
private chain after one ClientHello with no GET or retry. In a disposable
copy, flipping the first byte of the snapshot pin from `0xbf` to `0xbe` produced
two certificate failures after synthetic DNS, both with retired tickets,
zero TCP opens and zero writes. Both interleaved private fixture loads
succeeded. No test override in the product.

All ten optimized binaries passed under `strace -f -qq -e trace=%network`
with zero network calls. Scoped formatting and strict all-target Clippy,
normal broker dependency inspection, the release library input check,
six RSA checksums, source guard, documentation and staged diff checks
passed. No Mac, full workspace, live or public-chain check. Current
policy, alternate paths, constrained-name behavior, dependency review
and the [remaining gates](gates.md#before-adding-network-privilege) stay open.

## Native delivery and relaunch

**2026-12-22 · Revision 0.20 · M2 · B2, B5, P01–P04, N01–N02**

The signed profile driver now waits off-main for the specific delivery
created by each ordinary and private visit and by explicit saved-tab
selection. Checking immediately would see the previous address. A stale
delivery group cannot satisfy the wait. Same-document fragment checks
remain synchronous. Signed host sources passed Swift type checking.

Linux `make check` passed 441 Rust tests. On arm64 macOS 27.2.1
`make verify` passed 444 Rust tests plus native checks, including both
builds of the navigation suite, three signed profile launches, four
separate one-shot renderer replies, 30 launcher children and all three
identity controls. Native launch and storage evidence remains limited to
synthetic profiles and offscreen windows. M2 remains incomplete and public access stays disabled.

## Broker trust review

**2026-12-22 · Revision 0.19-broker-review.1 · M4, F03, S04 · Public use blocked**

[ADR 054](decisions/054-broker-trust.md) compares `1e4ce8d` with Mozilla
policy 3.1, CCADB, Firefox source and the upstream generator. All 112
compiled anchors matched the Websites entries, including the one applied
name constraint. Three lack NSS issuance cutoffs. Prefer excluding them
for a future trial even at the cost of older valid paths. No trust,
dependency, permission or gate change.

On x86_64 Linux with Rust 1.88.0 the [target trees](verification/network.md#trust-maintenance)
had 20 distinct registry packages including build dependencies. All archive
checksums matched the lock and index. The roots license matched byte for
byte. All eight font and six RSA fixture checksums passed. The comparison
used Python 3.12.3 and cryptography 41.0.7 on public certificate data.

`cargo test --locked --offline -p tls -p transport -p broker` passed
75/75 in debug and 75/75 with `--release`, none ignored. The controlled
example passed in both builds. Default trust rejected the private chain with
no GET or retry. Replaying all ten optimized binaries under
`strace -f -qq -e trace=%network` showed zero network calls. The release
broker library input list excluded the socket adapter. The source guard,
documentation validation (79 files) and staged diff check passed.

Next, verify distrust and positive path cases offline and complete the
[remaining reviews](decisions/054-broker-trust.md#maintenance-and-scope).
No public-chain acceptance, live product traffic, advisory or audit
assessment, Mac build, full workspace suite or distribution check.

## Offscreen action workflows

**2026-12-22 ET · Revision 0.19-fixture-actions.1 · M2 partial · B11–B12, D01, S01**

The [Mac scenarios](verification/shell.md#offscreen-action-workflows) drive the
existing Rust model from AppKit buttons. The [standalone build](decisions/055-fixture-actions.md)
avoids test switches in the reader. It keeps one displaced prompt so stale
button actions reach Rust after retry. Window selection hides the old
panel and revokes its request. No privileges, product controls or real
transfers were added.

**D01.** Studied Chrome's local Notifications and Automatic Downloads
settings for the distinction between asking and granting access. Used the
macOS SDK's NSAlert hierarchy and the reader Library's native button layout.
Applied the frontend and Blob designs guidance to two local HTML mockups.
A centered question with stacked buttons put the origin below the action.
Chose a fixed origin and mode row above a separator, then the question,
consequence and trailing actions. This costs a row and keeps identity
stable across choices. No Return shortcut approves a request.

**Evidence.** On arm64 macOS 27.2.1, Swift 6.4.2 and Rust 1.88.0,
`make fixture-actions-test` passed both B4 and B3 in a private temporary
copy containing the four browser workspace packages and bundled fixtures
from `1e4ce8d`. The ordinary and private windows showed only
`fixture://reader` for a document with a fragment. Background, pop-up,
unknown, unsolicited, unapproved and stale requests failed. One mock
handoff succeeded. Both samples delivered once each. Cancellation at
three bytes allowed a fresh six-byte completion under the same name.
A late cancel and a case-only collision left that result intact.
`nm -gU` found both test entry points in the checks executable and neither
in the debug browser archive.

Reviewed all 36 captures across nine states at 360 and 480 points, light
and dark. The header, choices and error text fit at both widths. AppKit
supplied its current button shape and colors. On Linux x86_64, Rust 1.88
passed 18/18 locked offline browser action tests in both debug and release.
Standalone rustfmt and strict Clippy, documentation validation, the source
guard and staged whitespace checks passed.

**Open.** The harness supplies gestures and selection. Real shell routing,
visible focus, VoiceOver, OS quarantine and crash cleanup remain unverified.
No full workspace or signed host run here. B3, B4 and M2 remain open.

## Signed styled page replay

**2026-12-21 · Revision 0.19 · A03, R07–R09, S02–S03 · Offline**

The [signed launcher](decisions/049-launch-study.md#styled-fixture-replay)
runs stylesheet discovery, image discovery and the final color page in
separate children. Build-time inputs let the client check every reply
against a native render without granting authority over paths or bytes.

On arm64 macOS 27.2.1, `make launcher-test` passed with 30 different
children. The two discovery replies matched in 15.234 and 12.415 ms.
The final 7,373,277 bytes including 7,372,800 RGBA bytes and the link
geometry matched in 203.510 ms. These are single observations. All
36 protocol tests passed on Linux along with strict Clippy, formatting,
fixture generation and documentation checks. Runtime broker delivery,
access denials on this path and public use remain open.

## Full-size launch requests

**2026-12-21 · Revision 0.18 · A03, R08–R09, S02–S03 · Offline**

The first large request failed at operation 26 under the original
single-write restriction. The [launcher](decisions/049-launch-study.md#full-size-pipe-writes)
now handles partial writes under a single deadline. An unused image
changes the input size while keeping all drawing and hit expectations fixed.

On arm64 macOS 27.2.1, `make launcher-test` passed 27 distinct children
and 26 exact frames. Payloads of 1,048,575 and 1,048,576 bytes took
16.058 and 16.288 ms respectively on this run. The launcher refused
1,048,577 bytes before spawning. The cancellation, recovery and duplicate
checks passed. These are individual observations, with no claim about
decoder costs, sustained throughput, general IPC or public isolation.

## Broker trust selection

**2026-12-21 · Revision 0.17 · F02–F03, S01–S03 · Offline**

The broker now carries the [compiled root policy](decisions/040-tls-interop.md#broker-integration)
through paired DNS and the pinned TLS exchange. Shared controls contain no
anchor. Only the separate fixture driver takes one. This makes the choice
explicit at each call while sharing authentication and ticket retirement.

Linux Rust 1.88 passed all 110 tests across broker, protocol, transport and
TLS in debug and release, plus the controlled child checks. The private
chain produced one ClientHello with the original SNI, a certificate failure,
no GET and a retired ticket on the default path. Fixture loads still passed
with their own root. Strict Clippy, formatting, source guard, normal dependency
inspection and documentation checks passed. No socket, privilege or IPC
change. A valid public chain, signed integration and the independent trust
review remain open.

## Special-purpose address review

**2026-12-21 ET · Revision 0.16-address-review.1 · M4 · F01–F02, N2 · Offline**

[ADR 052](decisions/052-special-addresses.md) compares both IANA registries
with `15c3b9e`. The shared filter now denies three IPv4 /24s and one IPv6
/48 for AS112 and AMT. IANA marks these services globally reachable.
Excluding them keeps protocol services out of the candidate set at the
cost of blocking any legitimate HTTPS sites on those addresses.
Keep static rules and repeat the comparison before public use.

All three [regression tests](../crates/resources/src/dns/tests/special.rs)
failed before the fix. The first unexpected literal and DNS pin were
`192.31.196.0`. A late denied answer also left a usable peer. A separate
XML comparison matched all 51 prefix rows in the tests and their neighbor
expectations. Probing first, middle and last addresses once per distinct
position within each prefix yielded 12 of 127 samples admitted before the
fix and zero after, for both literals and mixed supplied answers.

On x86_64 Linux with Rust 1.88.0, `cargo test --locked --offline -p resources`
passed 83/83 in debug and 83/83 with `--release`, none ignored. Resource
formatting, strict all-target Clippy, the single-engine guard, documentation
validation (77 documents) and the staged diff check passed. The
[offline cases](verification/network.md#special-purpose-addresses) use
synthetic A and AAAA messages. No product lookup, socket, Mac or full
workspace run. The real resolver, pinned peer and original TLS identity
still need joint verification. Public loading remains disabled.

## Launcher identities

**2026-12-21 · Revision 0.16-launch-identity.1 · M4 · A03, S01–S03, V03 · Test only**

[ADR 050](decisions/050-launch-identity.md) adds XPC signing requirements
before resume and checks the fixed Raster executable before every spawn.
The launcher could not read the enclosing app under App Sandbox. A separate
client executable failed to start. A trial entitlement expression also
interrupted the valid handshake. Kept the original three executables, exact
signed entitlement checks and sandbox boundaries. Use a signed build UUID
with the client identifier to avoid circular signing. The launcher and
Raster have exact CDHash pins. The UUID can be copied, ad hoc signatures
do not authenticate a publisher and verification by path precedes spawn.

On `15c3b9e` plus this change, `make launcher-test` passed on arm64 macOS
27.2.1, Rust 1.88.0 and Swift 6.4.2. The [positive run](../tests/launch-study/identity.csv)
verified all signatures and entitlements, 25 distinct children, 24 exact
307,266-byte frames, cancellation before input, recovery and duplicate
refusal. The handshake took 117.594 ms and the first validated frame took
140.980 ms including startup. After three warm-ups, 20 serial requests
had a median of 19.919 ms (19.290–20.416 ms). The median limits outlier
influence. No paired performance claim.

All [three controls](verification/renderer.md#disposable-renderer-launcher)
passed without a frame. The client mismatch gave a static requirement
failure plus XPC interruption (4097) against the same signed launcher.
The launcher mismatch gave XPC signing failure (4102). Raster mismatch
gave the distinct pre-spawn refusal and zero timings. No timeout or skip.
Shell syntax, the single-engine guard, documentation and staged diff checks
passed. The full suite and one-shot baseline were outside this check.
Production identity, atomic launch verification, storage isolation and
access denials on this path remain open. No gate or privilege change.

After integration with the 0.19 page replay, all 30 children and three
identity controls passed on the same Mac. The first validated frame took
137.463 ms and the full color page took 217.161 ms. The preceding 0.19
tree passed 436 Rust tests on Linux and 439 on Mac with all native checks.

## Signed profile relaunch

**2026-12-21 · Revision 0.16-relaunch.1 · M2 partial · P01–P04**

The [signed host](verification/shell.md#signed-native-host) now runs three
times against one fresh test folder. Clearing before the first exit hid
whether saved tabs could survive for deliberate selection. The extra
launch costs another shell self-test but checks actual process separation
without changing the app or [Library policy](decisions/044-native-library.md).
Ordinary and private windows visit the same guide. A private-only color
visit also distinguishes a leak of a numeric document key. The ordinary
label is a positive byte control for the private fragment and rejected
rename. A synthetic failed child diagnostic reproduced marker disclosure
in the harness. The driver now checks captured streams before reporting
any failure and exercises that order with a contaminated control.

The second process opens just the middle saved tab, queues Clear in the
same main-actor turn as a save and checks both revisions. A synced copy
of the pre-clear file simulates an abandoned complete replacement. The
third launch checks recovery and refusal of reads and edits against
truncated v1 and future headers in separate directories. This keeps fault
injection out of production code. The Rust children exit after file sync
before rename and after rename before directory sync. The latter uses the
real staging method and an explicit filesystem rename. A separate test
keeps the lock and substitutes a pipe for the final sync descriptor.
This forces an error after actual replacement without a volume fault.
Reload sees cleared tabs and the previous revision cannot save again.

**Evidence.** On x86_64 Linux and arm64 macOS 27.2.1, Rust 1.88
passed all 16 tests in `cargo test --locked --offline -p browser profile::`.
On that Mac with Swift 6.4.2, `make signed-host-test` passed the three
launches (76, 77, 0), marker checks, selection, queued clear, recovery
and invalid files. App Sandbox alone, the external controls, six denials
per launch and four retiring one-shot renderers passed. Re-running
`python3 tests/macos/verify-host.py` with the diagnostic regression
control passed against the same signed binaries. Linux browser formatting
and strict Clippy for browser tests without dependencies passed. The
documentation checker validated 76 files.

**Limits.** Offscreen test windows, synthetic records and captured host
output only. No personal profiles, system log inspection, migration,
power-loss simulation or native sync failure. Full workspace verification
remains separate. No production or gate change. See [remaining cases](gates.md#m2--shell-and-privacy).

## Native fixture replacement

**2026-12-21 · Revision 0.16-async-shell.1 · M2 · B2, B5, B01–B09, B13, A01–A02, N01–N02**

The app now dispatches trusted fixture replacements from the real reader.
[ADR 051](decisions/051-native-navigation.md) keeps the session on the main
actor and bounds work across windows. A detached job prepares with its own
painter. Waiting for it on the input stack would block stop and replacement.
Esc, denial and closure retire work, including a reader kept for reopen.
The [header](../crates/platform-macos/Reader.h) carries a separate pending
label. Chrome and Library still use the committed URL. Existing tests and
signed-host callers wait for the requested delivery before inspecting state.

The initial C regression exposed an immediate history commit. A Mac check
then caught stale actions during same-address reload. Retire link actions
and pointer presses at commit because input can arrive after reload starts.
Early checks of late results also caught a legitimate resize from showing
the error banner. Finish layout before comparing frame generations so the
check still rejects any extra publication. The app creates its shared queue
on the main actor as required by Swift isolation.

On `15c3b9e` plus this change, with the same compiled fixtures and Rust 1.88,
[focused checks](verification/shell.md#m2-provisional-navigation) passed on
x86_64 Linux (31 reader and bridge tests). On arm64 macOS 27.2.1, Swift
6.4.2, `make native-test` and the optimized reader self-test passed all eight
groups in unordered windows. Guide returned after color without changing the
frame or adding history. Stop, denial, retained close, background completion,
queue replacement and refusal, preserved scene and both stacks, simulated
idle loss and explicit recovery passed. The optimized build used only
`cargo build --release --locked --offline -p browser` and the Makefile's
Swift flags with `-O`. The signed host sources passed Swift type checking
with `HOST_PROBE`. Browser formatting, strict all-target Clippy, the single-engine
guard, documentation validation (77 documents) and the staged diff check passed.

This covers the delayed fixture path only. No visual changes, new external
input or gate changes. Native redirects, visible provisional indicators,
actual process termination and unclean relaunch review remain open.
The full workspace, signed launches and manual checks were outside this run.

## Launcher integration

**2026-12-21 · Revision 0.16 · A03, R08–R09, S02–S03, V03**

Added the disposable renderer experiment to `make verify`. The serial
launcher stays alive, and each renderer still handles just one operation.
Keep the original one-shot XPC check as a separate control for process
retirement and permission denials. A fast fixture alone cannot establish
production readiness. No change to the app bundle or public access.

Linux `make check` passed 431 Rust tests. On arm64 macOS 27.2.1,
`make verify` passed 434 Rust tests, the native shell checks, both signed
launch paths and the isolated render comparisons. All 25 launch IDs had
distinct child PIDs. The first validated frame took 131.482 ms including
startup. Each of the 20 measured requests took less than 17 ms. Cancellation
returned no frame and the following request matched the reference.

## Offline launch study

**2026-12-21 · Revision 0.6-launch-study.1 · M4 · A03, R08–R09, S02–S03, V03 · Test only**

The [dedicated XPC launcher](decisions/049-launch-study.md) stayed alive
for one client while a fresh signed child ran the fixed Wasmi module for
each raster. This avoids repeated XPC startup without retaining a renderer
or extending the deadline. The cost is a trusted intermediary sharing its
sandbox with the tool. The SDK marks `libproc.h` private, so this experiment
uses live high-water checks in a test wrapper and an independent peak check
at reap. No changes to the existing shell, renderer, one-shot test or builds.

On arm64 macOS 27.2.1 with Rust 1.88.0 and Swift 6.4.2, the
[initial run](verification/renderer.md#disposable-renderer-launcher) on `d7c04c2`
plus this change verified all three ad hoc signatures and exact entitlements.
The first XPC handshake took 95.664 ms. The first validated 320 × 240 frame
arrived in 112.822 ms including that cost. The launch was cold for this
connection. OS caches were not flushed. After three warm-ups, 20 sequential
[observations](../tests/launch-study/measured.csv) on the same optimized
build gave these nested timings. The median limits startup outlier influence.

| Interval | Median (ms) | Min–max (ms) |
| --- | ---: | ---: |
| Spawn setup through return | 0.3395 | 0.251–0.407 |
| Pipe setup through reap | 13.674 | 12.104–15.114 |
| XPC call through validation | 13.8545 | 12.264–15.342 |

All 25 PIDs differed. All 24 completed frames matched all 307,266 bytes
including header, pixels and hits. The controlled stop reaped a child by
SIGKILL before input, explicit recovery matched and the duplicate was
refused. A temporary one-byte parent RSS ceiling rejected the first child
after spawn with no result row. No timeout, skipped sample or automatic retry.
Documentation validation (76 documents), the single-engine guard, shell
syntax, Rust formatting and the staged diff check passed.

This is a single-build feasibility result. No paired speedup, tail latency,
security acceptance or production claim. The shared native container,
runtime identity, access denials through this path, broader workloads and
mid-paint cancellation remain open. No public traffic or gate change.
The full browser suite was outside this study.

## Resident memory review

**2026-12-21 · Revision 0.15a · S03–S04**

The launcher study identified a private Darwin query in the fixture supervisor.
Confirmed its status against [Apple's header](decisions/035-worker-limits.md#production-constraint).
A source search found the call only in the protocol supervisor. The locked
normal dependency trees of `browser` and `isolator` exclude that crate.
Kept the existing 256 MiB sampled ceiling and flagged the production gap.
Documentation and dependency review only. No new launch or OS test.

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
  matching check. The variants allowed reuse, omitted exit, admitted a second
  connection, skipped the access check or ignored stop. Entitlements were unchanged.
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
run leaves its synthetic folder in the test container. Public loading remains disabled.

**Integration verification, revision 0.15.** On the combined source tree
based on `7120b07`, `make check` passed 431 Rust tests on x86_64 Linux and
`make verify` passed 434 on arm64 macOS 27.2.1. Both hosts also passed the
five optimized isolator tests with `host-probe`. The Mac driver confirmed
four separate processes denied all six operations and exited. Both native
builds, Library and restart checks, the separate script worker, the signed
interpreter, three full-size raster comparisons and the bundled font notice
passed. No public traffic or production relaunch claim.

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

## Integrated checkpoint

**2026-12-21 · Revision 0.14 · D0, G1–G4**

Main at `7a74813` passed 431 Rust tests on Linux and 434 on the development
Mac (Apple Silicon macOS 27.2.1, Rust 1.88, Swift 6.4.2). The native Library
passed ordinary and private window checks. Debug and optimized self-tests,
the separate signed host, interpreter probes, controlled broker and three
exact frame comparisons passed. The [revision history](contracts/revisions.md)
and component logs below retain earlier failures, fixes and measured limits.

The browser opens three bundled pages. The [guest](progress/2026-12-21-containment.md#guest-storage-denial)
cannot access the native host's filesystem. The [native control](progress/2026-12-21-containment.md#worker-storage-probe)
still sees empty filenames across launches. Public activation needs a complete
signed launch review and the remaining [gate checks](gates.md). No network
entitlement was added. QuickJS runs only controlled offline experiments.
No release or public compatibility claim.

The old chronological file mixed parallel workstreams. Splitting the detailed
records by subsystem keeps the current checkpoint short. Linked contracts,
implementation notes, verification recipes and archived results are separate.
The updated documentation check passed for all 75 documents, including
links and anchors, table structure and the decision index.

## Component guides

- [Styled documents and acceptance](progress/2026-12-21-acceptance.md)
- [Library, navigation and profile](progress/2026-12-21-records.md)
- [Isolation and resource controls](progress/2026-12-21-containment.md)
- [DNS, TLS and HTTP](progress/2026-12-21-transport.md)
- [Document delivery and workers](progress/2026-12-21-pipeline.md)
- [QuickJS and DOM interaction](progress/2026-12-21-script.md)
- [Decisions and readiness reviews](progress/2026-12-21-review.md)
- [Rendering measurements](progress/2026-12-21-measurement.md)
