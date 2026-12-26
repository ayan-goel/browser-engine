# Verification guide

Record actual results in [progress](progress.md). An executable suite proves
only the assertions it runs. [Milestones](../SPEC.md#milestones) also require
the remaining manual, safety and compatibility evidence. Use the
[M2–M5 checklist](gates.md) to find the next check for each case.

## Reproduction

Run `make check` for documentation (Python 3), the single-engine guard,
fixture checksums including [certificate status](../crates/tls/tests/status/SHA256SUMS),
the [signer metadata tests](../tests/composition/test_pins.py),
[artifact controls](../tests/composition/test_artifacts.py),
[certificate linkage controls](../tests/composition/test_linkage.py),
[owned child receipts](../tests/owned-launch/test_receipts.py),
[access evidence controls](../tests/composition/access/test_controls.py),
[native report controls](../benchmarks/test_native.py),
[viewport replay](../benchmarks/test_viewport.py),
[allocation controls](../benchmarks/test_viewport_alloc.py),
[recorded target comparisons](../benchmarks/test_apple.py) and the
[example tests](../crates/engine/examples/viewport/tests.rs), Rust formatting,
Clippy and locked workspace tests. These checks use no signing identity.
On Linux, [broker process tests](verification/network.md#controlled-broker-descriptors)
require glibc 2.34 or later.
Run the [historical CT reference](verification/network.md#historical-ct-reference)
separately on Linux with OpenSSL 3. Run the [offline Apple trust study](verification/network.md#offline-apple-trust-study)
separately on Apple Silicon. The separate
[Mac signature checks](verification/network.md#offline-mac-signature-checks)
use the pinned local libcrypto archive. Neither make target runs these studies.
Run the [offline CRL staging tests](verification/network.md#offline-crl-staging)
separately with the installed OpenSSL command.
For `make verify`, use a logged-in Apple Silicon Mac and the
[additional Rust target](verification/renderer.md#interpreted-worker).
This also runs debug and optimized native checks, independent signed host
and worker tests, signature validation, plist lint and framework inspection.
The [native navigation proof](verification/shell.md#native-fixture-replies)
runs the self-tests again with fixed fixture replies and Rust counters.
The [offscreen action checks](verification/shell.md#offscreen-action-workflows)
and [reader action controls](verification/shell.md#reader-action-controls)
run in separate executables with synthetic input.
The [launcher check](verification/renderer.md#disposable-renderer-launcher)
measures first-frame latency and fresh child lifetimes separately. It
requires invalid styled packets and three controlled signing mismatches
to fail before launch. Require separate pre-input and partial paint stops
with explicit recovery.
The suite also runs the [signed broker study](verification/network.md#signed-offline-broker)
for synthetic v2 delivery and file and loopback denials in the service.
The [combined client](verification/network.md#combined-page) must also pass,
including [signed tab recovery](verification/shell.md#signed-tab-recovery).
The [paired signed clients](verification/network.md#concurrent-signed-pages)
run under `make pressure-test` and in `make verify`.
Review `target/frameworks.txt` and `codesign -d --entitlements - target/Browser.app`.

The [packaged renderer check](verification/renderer.md#packaged-renderer)
verifies a second offline build without the launcher study's tool probes.
Run the [v4 launcher](verification/renderer.md#offline-page-launcher)
separately for general packets from the compiled fixture client.
Run the [bound Raster variant](verification/renderer.md#bound-raster-service)
separately on macOS 14.4+ to exercise Foundation ownership.

The original Field Notes fixtures are project-authored. The native test writes
`target/reader.png`, doubles zoom, activates a scrolled link and checks reset,
reflow, keyboard and pointer navigation, fragments and visible error recovery.
Manually test ⌘+/−/0 and moving the window between displays.

The [embedded XPC raster](verification/renderer.md#embedded-xpc-raster)
is a separate opt-in test. No make target activates it.

## Effects on the Mac

macOS creates a container in `~/Library/Containers` for every sandboxed
test app and keeps it. On 2026-12-24 Ayan approved these signed runs with
containers named `local.browser-engine.*` only, synthetic data and no
network. Everything else stays inside the project or a private temporary
folder. Never point a control at his home folder.

Derive each bundle identifier from [one fixed label](../tests/study-id.sh)
per suite and variant, never from a random value. Random names left 665
containers in three days. Run one copy of a suite at a time. Exact code
hash pins, not fresh names, tell two builds apart. Removing old containers
needs his separate approval. `StudyBuild` values may stay random because
they name no container.

## Signed service composition

Run `sh tests/single-engine.sh` from the root with Python 3 and the locked
Cargo dependencies cached. The [role check](../tests/isolation_roles.py)
runs in the source guard without artifact arguments. To repeat just that
check, run `python3 -B tests/isolation_roles.py`. It resolves offline Cargo
trees for the arm64 Mac reader, composition host, broker library, broker
with example dependencies and native interpreter, plus the wasm32 guest.
Require exact workspace crate and feature sets, Wasmi only in the interpreter,
the reference TLS peer only in the example graph and no QuickJS. Require
Boolean App Sandbox alone in the host and service input and only inheritance
added in the tool input. Drift must fail before crediting a build.

These are selected dependency graphs and plist inputs. Cargo does not inspect
Swift or C linkage, compiler cfg flags, final signatures or sandbox behavior.
Compare the actual recipes, signed contents, role-specific denials and limit
results against the [five-role matrix](decisions/109-isolation-matrix.md).

On an Apple Silicon Mac with the Wasm target, run `make composition-test`
separately or as part of `make verify`.
With separate local signing approval, also run `make signed-composition-test`.
Require distinct Broker and Launcher rejection receipts from the two
[caller checks](decisions/107-composed-pins.md) after the success run.
Run `python3 -B tests/composition/test_pins.py` for the metadata and
receipt controls alone on either platform.
[ADR 096](decisions/096-signed-pages.md) explains the boundary.
Each run also builds a second copy that counts launches and repeats the
[load](../tests/composition/Load.swift) on it. Require 97 renderer workers
started, 97 gone and one at most, and 10 broker children started, 10 gone and
eight at most. The process listing is a cross-check that can only fail a run.
Run `python3 -B tests/composition/test_load.py` for its controls alone.
Require independent signatures, sandbox grants and nested pins, two exact
windows of the redirected page with its title and one missing image,
typed certificate, HTTP and connection failures, a stale response after Stop,
both inline CSP restrictions through every phase, and a restored Back frame.
All destinations are fixed synthetic inputs. No normal reader or personal
profile is involved. Compare the [reviewed inputs](verification/network.md#audit-coverage)
with the actual signed artifacts. The separate [Linux replay](decisions/114-audit-evidence.md#compiler-observations)
checks registry and generated sources. The
[Apple release replay](verification/network.md#apple-release-replay)
also checks native objects and the embedded guest.
Keep [signing evidence](decisions/105-audit-scope.md#signed-build-and-closure)
specific to the target build.

### Development launch rules

The [development study](decisions/168-team-seal.md) requires the same local
approval and prerequisites as the signed composition. On Apple Silicon
run `sh tests/composition/run.sh --signed-composition --team-seal`.
Expect the ordinary signed session and its two refusal controls, then
verification of all four combined team and role rules and a matching
session on the copy. The ordinary evidence capture is a separate run.
Keep signer inputs, temporary packages and tool diagnostics private.

### Service signing study

On Linux or macOS run `python3 -B tests/service-seal/test_metadata.py`
and repeat with `-BO` for optimized Python. These controls use only
synthetic display text and plist fields. In a private physical checkout
on Apple Silicon with the macOS 27.2 SDK and cached Wasm target, run
the [separate build](../tests/service-seal/run.sh) with the first eight
hex digits of the current session in uppercase. For example,

```sh
sh tests/service-seal/run.sh debug 416E11E1
sh tests/service-seal/run.sh release 416E11E1
```

The frame comparison controls must pass before the signed client runs.
A failed client reports a [bounded category](decisions/161-service-seal.md#diagnosing-a-failed-fixture)
and exits nonzero. Record any failure, even if a separate replay succeeds.
Each invocation adds a fresh UUID suffix. Require five strict ad hoc
signatures, matching grants, the two responsible app and two parent
rules, one signed build pairing and four exact nested pins. Require the
offscreen [client](../tests/service-seal/main.swift) to match the fixed
URL, title and first 1,048,576 RGBA bytes against the ordinary reference.
Keep the guest, reference and ring optimized in both profiles. No identity
selection, external input, access probes or refusal trials. See
[ADR 161](decisions/161-service-seal.md) for what the checks establish.

### Verifier linkage audit

For [ADR 158](decisions/158-link-audit.md) run
`python3 -B tests/composition/test_linkage.py` and repeat with `-BO`.
On Apple Silicon, `make browser`, `make packaged-test`,
`sh tests/packaged-broker/run.sh` and the composition checks above
require the inspected browser binaries to exclude both test verifiers.
Run the [Apple evaluation](verification/network.md#offline-apple-trust-study)
and [libcrypto harness](verification/network.md#offline-mac-signature-checks)
as positive controls in both profiles. Check that the correct verifier
appears in each and the other stays absent. A change in symbol visibility
or load paths requires review before accepting a result.

### Signed artifact evidence

Only with local development signing approval, use a clean checkout
with no previous target cache and the existing Wasm toolchain. Run
`sh tests/composition/run.sh --signed-composition --evidence` on arm64
macOS. Preserve the single ARTIFACTS line only on exit zero. Check the
reported tree against the intended commit with
`git rev-parse HEAD^{tree}`. The output must also include both independent
caller refusals. Use `python3 -B tests/composition/test_artifacts.py`
on either host for the [portable controls](decisions/140-signed-evidence.md).
No ordinary build or ad hoc run selects an identity.

To check the stored [observation](decisions/140-signed-evidence.md#cold-build-at-2b9f6ae),
compare the recorded tree to `git rev-parse 2b9f6ae^{tree}` in a full
clone. Check the lock digest with `git show 2b9f6ae:Cargo.lock | shasum -a 256`.
Replaying the build can produce different signed file hashes.

### Composed access checks

On Apple Silicon with the same prerequisites, run the ordinary
`sh tests/composition/run.sh` and separately
`python3 -B tests/composition/access/run.py`. The latter builds a private
ad hoc signed test app without a signing account, profile or AppKit
activation. Do not reuse its compiled endpoints. Both packages must pass
the five signature, entitlement, pairing and pin checks. The ordinary
one must lack the Swift access guard key and signed test fields. Require
no probe socket imports in the ordinary Launcher and both ordinary tools.
See [ADR 129](decisions/129-composition-access.md#controls-and-failure-conditions)
for why imports alone cannot identify instrumentation in Browser or Broker.

In the [instrumented build](decisions/129-composition-access.md) require
both unsandboxed controls before and after the signed run, six denials in
each role, no additional connection and unchanged external fixtures.
Require a mismatched scan and skipped broker operation to yield empty
failures, followed by the original page, Stop and Back checks. These
receipts describe only the test entry points. A failed launch, timeout
or absent receipt fails verification.

With explicit local signing approval and one valid Apple Development
identity on arm64 macOS 14+, also run
`python3 -B tests/composition/access/run.py --signed`. It needs both caller
rejection receipts and the same denial evidence. Both services must import
the hold, watch, live identity check, signal and wait of the
[confirmed launch](decisions/236-worker-contract.md) and no Foundation launch
requirement or private sampler. This replaces the [bound variant](decisions/132-signed-access.md).
Never substitute an ad hoc run for this check.

On either platform run `python3 -B tests/composition/access/test_controls.py`
for the portable evidence checks. Require both a real queued connection
and a simulated late arrival to fail the [50 ms quiet check](decisions/129-composition-access.md#listener-timing).
On Linux, with `STUDY_ROOT` and
`STUDY_PORT` unset, also run the test entry parser and missing-control
checks in both profiles from the root.

```sh
mkdir -p target/access-tests
for level in 0 3; do
    rustc --edition=2024 -D warnings --test -C opt-level=$level \
        tests/composition/access/raster.rs -o target/access-tests/cases &&
        target/access-tests/cases || exit 1
done
```

## Launch binding check

On Apple Silicon with macOS 14.4+ and a matching or newer SDK, run
`make launch-binding-test` separately. The [runner](../tests/launch-binding/run.sh)
creates a private temporary bundle, signs two helpers ad hoc with the
same identifier and seals their distinct hashes in the driver. This
unsandboxed test runs offscreen without a signing account, entitlements,
network input or browser profile. macOS can record a launch constraint violation in diagnostics.

Reject missing and malformed pins and require `errSecCSReqFailed`
for the wrong static pin before spawn.
[Run A](../tests/launch-binding/main.swift) with its pin. Preflight A
again, then rename the private B copy over the private A copy before
launch. Require a POSIX `EPERM` error (direct or underlying) or
the [corroborated signing termination](decisions/104-launch-binding.md#observed-launch-refusal-on-apple-silicon)
and immediate EOF without either byte. Launch B at the same path under
its own pin. Both positive cases need the exact byte followed by EOF
and normal exit zero. Each operation has one five-second acceptance
deadline starting before preflight. No timeout or unexplained signal
counts as a pass. See [ADR 104](decisions/104-launch-binding.md)
for limits on applying this result to the services.

The separate [bound broker study](verification/network.md#bound-broker-study)
uses the same launch constraint in Broker.xpc. Run it independently to
check the limits of cooperative termination.

## Suspended child study

On Linux or Mac, run `python3 -B tests/owned-launch/test_receipts.py`
to check synthetic transcripts. On Apple Silicon with macOS 14+ and
the command line tools, separately run these from the repository root.

```sh
sh tests/owned-launch/run.sh debug
sh tests/owned-launch/run.sh release
```

Each [run](../tests/owned-launch/run.sh) builds a fresh offscreen app
and two ad hoc signed, sandbox-inheriting helpers. No signing account
or running browser is required. Verify six ordered receipts per build.
Fields are case, dynamic OSStatus, entry and ready bytes (`-` for none),
terminal kind and code, whole milliseconds spent waiting after SIGTERM
before decision, CPU microseconds and peak resident bytes from wait4.

Require AR and BR with exit zero. Both wrong-pin cases require −67050,
no bytes and confirmed SIGKILL. The two Stop cases require AR, then
SIGTERM within 250 ms or a pending wait through 250 ms followed by
SIGKILL, respectively. All six require EOF. See
[ADR 133](decisions/133-owned-launch.md) for the difference between
withholding the parent's resume and enforcing a launch constraint.

## Single-use owner study

On Linux or Mac, check the synthetic import and receipt controls with
`python3 -B tests/atomic-owner/test_evidence.py`. Separately, from the
root on Apple Silicon macOS 14.4+ with a matching or newer SDK, run

```sh
sh tests/atomic-owner/run.sh debug
sh tests/atomic-owner/run.sh release
```

Each [build](../tests/atomic-owner/run.sh) checks the worker object
imports, signs a fresh offscreen driver and owner ad hoc and verifies
their signatures and sandbox grants. Require two static pin refusals
before three constrained launches. Each owner must exit zero after one
terminal worker wait. Read the result as mode, verified row count, exit
kind and code, whole milliseconds spent waiting after SIGTERM, CPU
microseconds and peak resident bytes. Expect eight rows and exit zero,
four rows and signal 15 within 250 ms, then four rows and signal 9
after at least 250 ms pending. Require both output pipes to reach EOF
and positive worker usage within S03 in each case.

The [study](decisions/141-atomic-owner.md) exercises the checked owner
and its copied image. It does not repeat the separate launch substitution
or read diagnostic reports. No signing account or service is needed.

## Cooperative release study

On Linux or Mac, check the one-use state transitions and the ordered
[receipts](../tests/owned-admission/check.py) from the repository root.

```sh
mkdir -p target/owned-admission
for opt in -O0 -O2; do
    cc -std=gnu17 "$opt" -Wall -Wextra -Werror tests/owned-admission/test_gate.c \
        -o target/owned-admission/test && target/owned-admission/test || exit 1
done
python3 -B tests/owned-admission/test_check.py
```

On Apple Silicon with macOS 14+ and command line tools run both
offscreen builds separately. Each creates a fresh ad hoc signed
sandboxed parent and one inheriting tool under a unique identifier.
No account, external controller or browser is involved.

```sh
sh tests/owned-admission/run.sh debug
sh tests/owned-admission/run.sh release
```

Require 13 ordered rows per build. Fields are case, dynamic OSStatus
(or `none`), events, preapproval read calls, total read calls, page
writes, bytes received, exit code, CPU microseconds and peak bytes.
Require entry H in every case. Early closure and both pin mismatches
end with E before assignment. Only the mismatches return −67050.
Partial assignment, stale operation, wrong challenge, malformed tag
and truncation end with D. Late delivery ends with L. After a grant G
require D on repetition, R on revocation, T on timeout or Y on approval.
Require zero early reads throughout. Only Y allows a single read, write
and echoed byte. Every case needs output EOF, exit zero and positive
per-child usage within the fixture limits. See [ADR 142](decisions/142-release-handshake.md)
for the limits of this evidence.

## Worker contract study

On Linux or Mac, check the [admission rules](../tests/worker-contract/policy.h)
and the evidence checker from the repository root.

```sh
mkdir -p target/worker-contract
for opt in -O0 -O2; do
    cc -std=gnu17 "$opt" -Wall -Wextra -Werror tests/worker-contract/test_policy.c \
        -o target/worker-contract/test && target/worker-contract/test || exit 1
done
python3 -B tests/worker-contract/test_check.py
```

On Apple Silicon with macOS 14+, command line tools and exactly one local
Apple Development identity, run each profile. There is no ad hoc mode.
A run takes about 90 seconds, opens no window and uses only a private
temporary bundle. It forks 110,000 short children to wrap the PID space.

```sh
sh tests/worker-contract/run.sh debug
sh tests/worker-contract/run.sh release
```

Require the final `Worker contract evaluation passed`. Case fields are
name, dynamic OSStatus, markers, confirmed, released, published, ending,
grace in ms, CPU microseconds and peak bytes. The [harness](../tests/worker-contract/harness.py)
swaps files only inside its bundle and kills only processes it started.
See [ADR 236](decisions/236-worker-contract.md) for the limits. The
[next study](#verified-launch-study) repeats these cases with the real workers.

## Verified launch study

This runs the [accepted worker contract](decisions/236-worker-contract.md)
with the interpreted renderer and the compiled-reply broker child. It uses
the production owners in [C](../crates/platform-macos/Renderer/Launcher/PageHeld.c)
and [Rust](../crates/broker/src/pool.rs) and the services' own identity check.
Run it on Apple Silicon with macOS 14+ and exactly one Apple Development
identity. It opens no window. Its only listener is a loopback port that
proves the access probe works outside the sandbox.

```sh
python3 -B tests/verified-launch/test_check.py
sh tests/verified-launch/run.sh debug
sh tests/verified-launch/run.sh release
```

Require the final `Verified launch study passed`. The [checker](../tests/verified-launch/check.py)
lists the exact receipt for each case. Renderer fields are identity status,
receipt, whether it names the child, whether the page was sent, whether
a frame came back and whether the child was reaped. Broker fields are
identity status, page, part, close, ending, CPU microseconds, peak bytes,
the next tab and whether a child is left.

A test build of each worker has [deliberate](../crates/isolator/src/faults.rs)
[faults](../crates/broker/examples/controlled/faults.rs). The run stops if an
ordinary worker contains one. The latency lines describe one busy Mac and
are not a limit.

For the services themselves, run the [composition](#signed-service-composition),
[access](#composed-access-checks), [page service](verification/renderer.md#raster-wait-ownership)
and [broker owner](verification/network.md#signed-rust-broker-owner) suites.

## D0 · Documentation

Check local paths, anchors, tables, case IDs, decision index and status claims.
Inspect `git diff --cached --stat` and `git diff --cached --check`. Verify the
remote commit after pushing.

## D1 · Browser design

For D01, record the browser and design-system references, the mock alternatives,
and why the selected direction fits the product. Compare screenshots to the
mockups at narrow and wide sizes in light and dark appearance. Check private
windows, crowded tabs, focus, long addresses, keyboard operation, errors and
empty states. Verify that the address and security indicators remain legible.

Start from the [Galley captures](decisions/246-galley.md#captures) and
[offscreen checks](verification/shell.md#native-shell). In a visible window,
check active window buttons, dragging and double-clicking the top row, full
screen, the tabs over a narrow page with and without Reduce Motion, rulers, both menus and the spoken
order in VoiceOver.

## Test environment

Use a temporary profile, synthetic content, deterministic clock, pinned fonts,
fixed locale and explicit scale. Disable unsolicited network access. Keep a
stable fixture manifest with provenance, content hashes, expected outputs and
license information. Use a controlled test broker for network scenarios. Never
add a test exception to production certificate or destination policy.

The first document links to a second page by a relative URL, contains a long
paragraph, a heading with a fragment ID and enough text to scroll. The second
page links back to that fragment. Include a missing resource and a malformed
variant. Use a separate styled fixture for layout and a separate synthetic
account for session tests. Never use a personal profile.

## Reader cases

| Case | Requirements | Exercise and pass condition |
| --- | --- | --- |
| R1 | R01–R04, G1 | Disable networking. Feed complete, single-byte and irregular chunks. Tokens and tree match across chunking. The visible text excludes metadata and script source. Invalid bytes yield stable replacement text. |
| R2 | R04, R08, N01–N02 | Scroll, resize, follow the wrapped link, go Back and activate a fragment by keyboard. The right text reflows, scroll position returns and fragments require no new request. No clipped area activates a link. |
| R3 | R05 | Compare computed values for conflicting specificity, importance, inheritance and source order. Invalid CSS leaves adjacent valid rules intact. Unsupported selectors never match extra nodes. |
| R4 | R06–R07 | At 320 and 1024 CSS px, compare expected box positions, line breaks and intrinsic image sizes. A missing image displays its alternative text. Check missing glyph fallback and combining characters. |
| R5 | R08–R09 | Replay scroll, zoom, scale change, recolor, text edit and resize. Compare full and incremental geometry and pixels. Scrolling produces no parse and recoloring leaves geometry intact. |
| R6 | R02–R03, S03 | Try malformed tags, duplicate attributes, deep nesting and stale handles. Verify deterministic recovery within limits and a controlled error beyond each budget. A stale handle cannot resolve to a replacement node. |

## Daily workflow cases

Use synthetic destinations at M2. Exercise controls and policy without opening
network connections or granting file authority. Repeat against approved isolated
transports when those gates open. Record unsupported capabilities individually.
Use the [focused M2 runs](m2-readiness.md#focused-m2-runs) and
[scope review](m2-readiness.md) to distinguish native, test-only and desktop
evidence. The B6 scenario below grants no permission to run excluded live
workflows under [ADR 036](decisions/036-broker-authority.md).

| Case | Requirements | Exercise and pass condition |
| --- | --- | --- |
| B1 | B01–B05 | Operate two windows and several tabs using only shortcuts. Verify focus, find, zoom, screen-reader labels, tab closure, reopen and scale changes. Background updates leave the selected tab untouched. |
| B2 | B06–B09, N01–N02 | Enter hosts, queries, forbidden URLs and malformed input. Delay A, complete B, then finish A. Only B commits. Inspect request counts, redirect display, history branching, stop and certificate failure. |
| B3 | B10–B11 | Bookmark, rename, find and remove. Choose an upload. Download, cancel and retry with a duplicate filename. Only selected files are visible, no partial file survives cancellation and nothing launches automatically. |
| B4 | B12 | Request access from foreground, background and unsupported contexts. Verify the displayed origin, single-use grant, revocation, pop-up blocking and confirmation before an external handoff. |
| B5 | B13, A01–A02 | Terminate content during loading and during idle. Other tabs remain responsive. Recover manually, then simulate an unclean quit. No crash-loop reload occurs. |
| B6 | G2, B01–B13 | At M4 read static documentation in a fresh profile. At M6 search with a configured provider, read documentation, sign into a controlled web app, edit a form, play media, download and restart. Verify session continuity and record unsupported real-site workflows separately. |

## Profile cases

| Case | Requirements | Exercise and pass condition |
| --- | --- | --- |
| P1 | P01–P03 | Open the same controlled origin in normal and private windows. Verify separate state, empty private reopen history after closure and no private markers in application records, logs or restore data after restart. |
| P2 | P02–P04 | Clear history during a pending save. Interrupt migration and snapshot replacement. Boot with a newer schema. No deleted entry returns, incomplete data never replaces the last valid snapshot and a newer profile remains untouched. |

## Engine and resource cases

| Case | Requirements | Exercise and pass condition |
| --- | --- | --- |
| N1 | N03–N05, G3 | Compare the pinned styled fixture with independent expected geometry and pixels. Denied destinations issue zero requests. A permitted fixture read commits once. |
| N2 | F01–F03, N03–N05 | Check the live-mode gate, exact-origin rules, redirected requests and changed DNS answers using a controlled transport. Block disallowed addresses before connecting. Confirm a submitted form, callback or unsupported page never triggers fallback. |
| N3 | F03–F04 | Stall a response, exceed decoded limits, cancel a navigation and return disallowed content types and policies. Verify typed failures, localization of missing resources, released queue slots and no persistent cache writes. |

## Isolation and scripting cases

| Case | Requirements | Exercise and pass condition |
| --- | --- | --- |
| S1 | S01–S02, A03 | Inspect bundle entitlements and linked frameworks. Verify denial of unauthorized file, network and profile access. Terminate the test renderer and verify shell recovery. Exercise the actual isolated worker before M4 or M5. |
| S2 | S01–S03 | Reject invalid, obsolete, oversize and unauthorized IPC messages at the receiver. No grant, history write or visible frame can be created from a stale sender. |
| S3 | S02–S04 | For each applicable budget check below, at and above its limit. Inspect peak allocation, cancellation and recovery. Record target OS, distribution settings, dependency review and any missing release checks. |
| J1 | J01–J02 | In an isolated fixture, mutate a node through an event handler. Assert listener order, prevented defaults, promise order, timer order and final rendered text. |
| J2 | J01–J02, S03 | Exhaust execution, stack, heap and queued-job budgets separately. Confirm interruption and responsive shell. Navigate during a timer and verify the old callback cannot affect the new document. |
| J3 | J03, N04 | Submit synthetic GET and POST forms and run fixture fetches. Compare encoded requests with expected values. No socket opens and no body is persisted, replayed or transferred. |
| X1 | V01–V02 | For each proposed feature, pin standards tests and a repro fixture. Publish expected and unexpected failures, skips and denominators. Require all declared cases and earlier regressions to pass before marking it supported. |
| X2 | V03–V04, S01–S04 | Review the added capability, update the threat model, repeat relevant isolation and performance checks and document rollback. Public scripting stays off unless separately approved and verified. |

## Comparing builds

1. Use release builds, identical machine, OS, fonts, viewport and power settings.
   Record commit IDs, toolchain, input sizes and cache state. Separate cold starts
   from steady state. Keep stage costs separate.
2. Use fixed local fixtures and synthetic 1,000, 10,000 and 100,000-node documents
   within resource limits. Measure from bytes available to first contentful frame
   separately from network and application startup. Record stage times, memory,
   request counts and the number of nodes revisited per change.
3. Start with three warm-up runs and 20 alternating paired samples for steady-state
   medians. Alternating reduces drift and the median limits outlier influence.
   Collect at least 100 observations before reporting a descriptive p95 for frame
   latency. Retain the raw runs and label these sample counts as initial choices.
4. Report absolute values, paired changes, dispersion and sample counts. Label
   unavailable metrics. Repeat noisy results before drawing conclusions. Establish
   a noise range on unchanged builds before selecting a regression threshold.
5. For visual changes, check structure and geometry before pixels. Default to exact
   output on a pinned software renderer. Document any platform tolerance with a
   repeatable reason. Review differences before updating a reference image.

## Recording results

Record date, revision, case IDs, command or manual steps, environment, fixture
revision, expected and observed results, failures, skips and evidence location in
[progress](progress.md). Use sanitized local artifacts. When a case fails, preserve
a minimal reproducer and the last passing version if known. Mark a case verified
only for the configuration actually exercised.

## Component guides

- [Native shell and profile](verification/shell.md)
- [Rendering and compatibility](verification/rendering.md)
- [Broker, HTTP and TLS](verification/network.md)
- [Process boundaries and rendering](verification/renderer.md)
- [Script execution and forms](verification/script.md)

The [packaged broker](verification/network.md#packaged-broker) is a
separate offscreen Mac check. Its controlled XPC host and denial builds
are outside the ordinary reader and the existing signed studies.
