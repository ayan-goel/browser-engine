# Process boundaries and rendering

## Offline fixture IPC

For S2 and the transport portion of S3, run
`cargo test --offline --locked -p protocol --test wire`. The [synthetic vectors](../../crates/protocol/tests/wire.rs)
pin v1 framing, unexpected directions and IDs, every truncated prefix,
trailing messages, invalid UTF-8, numeric limits and lengths. Check both
accepted maxima and rejection before any partial write. This does not verify
OS isolation or authorize untrusted documents.

Run `cargo test --locked --offline -p protocol` for the codec, [worker and tab scenarios](../../crates/protocol/tests/process.rs)
and [supervisor cases](../../crates/protocol/src/supervisor/tests.rs). Expect two
24 px lines at 60 px and one at 320 px. Try stale stop and finish, an old
response on a current pipe, truncated or duplicate input, a nonzero exit
after a complete frame and a child that holds stdout open. A shortened test
deadline exercises termination while fixed instants check the real threshold.
Verify manual recovery after HTML nesting and output limits. Portable Cargo
workers are ordinary development executables. Use synthetic inputs only.

### Signed fixture worker

On a logged-in Apple Silicon Mac with the locked Cargo dependencies cached,
run `make -f tests/protocol.mk sandbox-test`. The [standalone script](../../tests/protocol-sandbox.sh)
builds the release test variant offline. It signs a temporary background
app, verifies its identifier and strict signature, checks the signed dictionary
contains only App Sandbox and prints linked libraries. Inspect those libraries
and confirm the three positive controls, six permission denials, two laid-out
lines, cancellation, failed replacement and manual recovery.

The harness creates an empty document and a synthetic profile history file
in a fresh private directory under `/private/tmp`. It opens both read/write
and tests a numeric loopback listener on an ephemeral port. The signed
worker must receive permission errors opening each file for reading and
writing, connecting to that listener and creating its own loopback listener.
Missing files, connection refusals, failures to launch or missing reports fail
the check. Temporary files and the signed bundle are removed on exit.
Cargo build products remain under `target/protocol-test`. macOS may retain a
development sandbox container. No real browser profile is involved.

This exercises an ad hoc signed test bundle launched by the standalone
harness. Repeat S1–S3 through the actual shell and broker before M4.

The signed CPU probe must terminate with SIGXCPU. Its independent
five-second loop cutoff fails the test if the signal never arrives.
On macOS run `cargo test --offline --locked -p protocol --lib` for the
[RSS boundary](../../crates/protocol/src/supervisor/resident.rs), task
retirement versus permission denial and the one-byte threshold with
a live child. This avoids creating real system memory pressure.

The [storage probe](../../crates/protocol/src/bin/fixture-worker/storage.rs)
requires the expected sandbox home. The first launch exclusively creates
an empty marker named with the temporary directory suffix. Require its
creation acknowledgement and SIGXFSZ on the one-byte write. A second
launch must open the marker, unlink it and verify zero bytes. A missing
marker or unexpected denial warrants review. This reproduces a **failed
isolation requirement** even when the test passes. A forced interruption
between launches could leave an empty synthetic marker.

## Signed worker resource samples

The same sandbox command requires Python 3 for [synthetic grayscale PNGs](../../tests/protocol-images.py).
Keep the eight comma-separated rows in the order of the [recorded samples](../../benchmarks/results/mac-limits-3.csv).
The [driver](../../crates/protocol/examples/sandbox-check/usage.rs) checks the results
before reporting any sample. Each case runs once to warm OS caches and
three times for observations, with a fresh driver every time.

- Layout fills 16 KiB of input at width 4,096 and checks 8,192 words.
- Raster uses four sequential workers for sheet and image discovery, a
  white 2,048 × 2,048 viewport and its replacement. Check both reference
  lists, the old frame, three new image interiors and a white control.
  Supply 64 KiB linked CSS and three images totaling 128 MiB decoded.
  Pad the replacement to 64 resources and a 1 MiB payload.

IPC bytes count both directions from encoded request sizes and validated
reply lengths including headers. Darwin `getrusage` covers driver setup,
test serialization, requests and checks, plus all waited child CPU
(user and system microseconds). Report driver and largest child peak RSS
separately in bytes. Peaks can occur at different times and include shared
mappings. Exclude the generator, signing and other harness cases. This
does not measure allocation count, simultaneous RSS, or the native shell.
Use this for resource sizing only, never as a paired performance claim.

## Offline raster worker

For R05–R09 and the v2 exchange, run
`cargo test --locked --offline -p protocol --test color -- --nocapture`.
The [comparison](../../crates/protocol/tests/support/color.rs) sends the
pinned color page, sheet, PNG, JPEG and GIF through a real pipe. Independently
prepare those fixtures with the engine in process. Require the styled header,
three images, alt text and return link. Compare all 7,372,800 RGBA bytes
at 1,024 × 1,800, scale one, scroll zero. Check link hits across the viewport
at each pixel center in and immediately above and below the link rows.
This checks parity on each host, without an independent rendering oracle.

Run `cargo test --offline --locked -p protocol --test raster_wire` for
[v2](../../crates/protocol/tests/raster_wire.rs). Check wrong roles, aliases,
version and operation mismatches, every truncated prefix, forged budgets,
opaque pixels, exact dimensions, target filtering and reverse occlusion.

Run `cargo test --offline --locked -p protocol --test raster_process` for
[real raster children](../../crates/protocol/tests/raster_process.rs). Verify
exact resource names and roles, inert unsafe targets, image fallback, repeated
CSS at 65,535 through 65,537 bytes, replacement, cancellation, stale IDs,
maximum viewport and preservation after HTML and frame metadata failures.

## Controlled document pipeline

Run `cargo test --locked -p protocol --test color -- --nocapture` for both
deliveries and `make verify` for the signed Mac worker. Expect one localized
404 and two exact color comparisons. Inspect normal dependencies of the worker
and browser separately to ensure the peer and signing probes remain test-only.

## Responsive packets

With Rust 1.88.0 and cached dependencies, run the
[width comparison](../../crates/isolator/tests/media_width.rs)
from the repository root. Repeat both test commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p isolator --features embedded --test media_width -- --test-threads=1
cargo test --offline --locked -p protocol --test discovery --test page_policy --test page_window
```

For widths 63, 64 and 65 require the v1 label to be short, long and
long respectively. Both discovery protocols return only base in the
sheet phase. Ignore the print sheet and hidden image. In the image
phase a permitted style element hides full.gif through 64 px. The
linked sheet exposes small.gif through 64 px. When the element is
blocked both names survive at the two smaller widths in source order.
At 65 px expect only full.gif.

The link is 16 px wide below 64 px and 32 px otherwise. Its height
is 9 px when attributes apply and 6 px otherwise. Red indicates
the permitted narrow style, blue the linked default. Check the
four-column GIF against its rotating red, green, blue and transparent
palette over white. Compare every visible destination and both bands
at offsets 0 and 3. With both styles allowed compare v2 pixels and
destinations to the complete v4 frame. On resize with only small.gif
attached require the first image pixel to be white at 65 px. Check
that returning to 63 px restores the original frame. Only supplying
the newly discovered full.gif may turn the missing pixel red.

## Isolated discovery

Run `cargo test --locked -p protocol --test discovery --test color -- --nocapture`.
Verify that a linked sheet with integrity metadata cannot trigger a
fetch or affect image visibility, even if the test supplies its bytes.
The worker must reject base or policy changes, unsafe or duplicate reply names,
stale operations and more than 64 distinct names. A hidden image must produce
no candidate. Compare the received document and assets with the local table
before the raster checks. The same pipeline runs during signed verification.

## Import-free build experiment

On a development machine with Rust 1.88's `wasm32-unknown-unknown` standard
library and Node 24 with the Wasm interpreter, run `sh tests/module.sh`.
The [smoke test](../../tests/module.mjs) checks imports, lifetime, growth and
separate memory, layout, image and sheet discovery, a solid pixel and a
link reply. For [contents](../decisions/137-display-contents.md), compare
v2 raster replies with the unwrapped control below and at the depth
and text-run limits. One more wrapper must produce only a document error.
One more scalar must produce only a layout error. It takes no remote
input. The test tool is never packaged.

## Signed XPC fixture checks

`make signed-host-test` embeds the [renderer test service](../../tests/macos/xpc/main.swift)
and runs a [bounded client](../../tests/macos/ChildChecks.swift). Check that the
host and helper have distinct bundle identifiers and each has App Sandbox
only. Require two real connection interruptions, no reply during the second,
working sibling navigation and a fresh matching frame after explicit recovery.
Check all 307,200 RGBA bytes, the full-page blocker and the top-left
64 × 32 link to `guide.html` against the [fixed drawing](../../tests/macos/FixtureFrame.swift).
Mutate header fields, dimensions, noninitial pixels, opacity, hit metadata,
target and complete length. Reject zero and stale identities. After
`sh tests/build-renderer.sh`, run
`BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm" cargo test --offline --locked -p isolator --release --features host-probe --lib`.
An over-depth guest failure must leave the entire output buffer untouched.
The test-only XPC client is separate from the production application.

Require the unsandboxed control to succeed at all six file and socket
operations before the three signed host launches. Expect four frames from four
different processes, each with six permission errors recorded after
painting. Within one process a repeated call must be refused explicitly and
a competing connection must fail. A stop must return no frame. Every
returned process must exit unprompted and be gone when the driver checks.
No connection may reach the listener and neither external file may change.

Allow about a minute. macOS waits about 10 s before relaunching an exited
service, so the six launches dominate the run. Do not shorten the client's
15 s wait or treat a timeout as a refusal.

## Embedded XPC raster

Run `python3 -B tests/xpc-raster/test_evidence.py` and repeat with
`-BO` on either host. Check missing and changed pairing fields, invalid
pins and guest placement using synthetic data. On an Apple Silicon Mac
with the existing offline Rust 1.88.0 toolchain, Wasm target and Swift
tools, use a private checkout and run the following separately.

```sh
sh tests/xpc-raster/run.sh debug
sh tests/xpc-raster/run.sh release
```

Each run builds the normal release guest and one host profile. Require
fresh ad hoc roles, App Sandbox alone, both static requirements, the
isolator's normal dependency graph and one exact guest in the service
only. The client must pass the existing corruption checks and match all
307,266 bytes including header, dimensions, pixels, hits and link. Within
the same five seconds require an empty spent reply from the same
activation. A timeout, error, changed activation or guest failure fails
the run. Keep build UUIDs, CDHashes and the guest SHA-256 with the
[results](../progress.md#embedded-xpc-raster).

Only with the existing local development signing approval, append
`--development` to each of the two build commands. This separate
[development pair](../decisions/175-signed-xpc.md) requires the same
reference and spent response. It must also verify the signed team
and leaf, the responsible constraint and the final service pin. Keep
identity data inside the private build. Do not retry as ad hoc on failure.

For the underlying bridge, run the `host-probe` library test above
in both debug and release. Use the same environment and features for
`cargo clippy --offline --locked -p isolator --features host-probe --lib -- -D warnings`.
Keep the [evidence boundary](../decisions/169-xpc-raster.md#lifecycle-limits)
separate from the signed host controls.

## Disposable renderer launcher

On a logged-in arm64 Mac, use the Rust 1.88 target and cached dependencies
below, Swift, Clang, Python 3 and the system signing tools. In a temporary
checkout run `make launcher-test` or `make verify`. The launcher target
writes `target/launcher.csv` on success. The
[driver](../../tests/launch-study/check.py) checks Swift and Rust controls
using two synthetic files and one loopback listener. Both must succeed at
all six operations. The [script](../../tests/launch-study/run.sh) then
builds offline, verifies local
signatures and runs the background client directly. It removes its temporary
bundles. Build products remain under `target` and macOS can retain test
containers. No browser window or profile is needed.

Require explicit permission denials in the service before handshake and
in each of the 30 workers returning bytes. The external driver must see
unchanged fixture files and no additional incoming connection.
Require a zero exit and 32 distinct children under one launcher. Keep rows
1–3 as warm-ups and use 4–23 for a descriptive median and range. Row 24
must be killed before receiving input and row 25 must recover. Rows 26–27
add unused resource bytes to reach one byte below and exactly at the 1 MiB
payload limit. Require `EMSGSIZE` and no child for one byte over. A repeated
operation must get an explicit refusal. The first 26 frames must match the
[existing oracle](../../tests/macos/FixtureFrame.swift) exactly. Rows 28–30
must reproduce the stylesheet list, image list and complete 1024 × 1800
raster generated by the [native reference](../../crates/protocol/examples/launch-page.rs).
For all three require native marker access, then seven unsupported guest
operations across three probe instances in each worker. Fail if the
launcher cannot remove its marker. Rows 28–30 include these
checks. A missing reply, late result or signature failure fails the run.

Operation 31 is the oversize refusal and has no CSV row. After the page
report in the combined build, check [paint cancellation](../decisions/071-paint-checkpoint.md)
in both targets. Require the five isolator checks and the [progress pipe checks](../../tests/launch-study/pipe-check/Progress.c).
Reject missing, short, surplus, zero, unchanged, decreasing, completed or
late progress and any frame byte after stop. The isolator test prints the
two painted pixel counts. A failed calibration can print a nearby pair
for review. That pair cannot satisfy the test. Rebuild the final guest
and verify the pinned observation on both hosts. The embedded suite also
requires [modern RGB under all four policy masks](../../crates/isolator/tests/modern_rgb.rs). Operation 32 must accept two growing partial
counts from its own worker, confirm SIGKILL and return no bytes. Require
an early 33 and repeated 32 and 33 to fail without a spawn. Only an
explicit in-order 33 may return the exact 320 × 240 frame, including
both hit regions, under a new PID. Require the same launcher and the
original five-second deadline per operation.

The [packet controls](../../tests/launch-study/client/RequestChecks.swift)
run outside the timed rows. Require refusal of a packet on row 27 and
a number alone on rows 28–30. At row 28 send the valid row 29 packet
early, a 31-byte prefix and one byte over the 32-byte header plus 1 MiB
ceiling. On each styled row change the role, tab, document, request and
last body byte individually. Require an empty reply and no child. Packet
refusals return PID −2, zero child time and `EINVAL` for row errors,
`EMSGSIZE` for size errors or `EBADMSG` for byte differences. The correct
row must still succeed. On the first scan, also supply the correct count
with a missing pipe, short stream and one extra byte. Require `EBADMSG`
for each, bringing the total to 25 refusals. Run the [pipe checks](../../tests/launch-study/pipe-check/main.swift)
as part of either launcher target. Exercise invalid counts and descriptor
types, expired reads, truncation, surplus and a complete 1 MiB transfer.

Require three separate signed controls on stderr before accepting the CSV.
Each changes one identity expectation in the same local build. All retain
the exact entitlement checks. Require no result row from any control.

| Mismatch | Required observation within 5 s including startup |
| --- | --- |
| Client signed build UUID | Same launcher CDHash as the successful run. The signed app must fail its client requirement with `errSecCSReqFailed` and the handshake must end in XPC interruption (4097). Interruption alone is ambiguous. |
| Expected launcher CDHash | XPC code signing requirement failure (4102) instead of a handshake reply. |
| Expected Raster CDHash | Successful handshake, then `errSecCSReqFailed` mapped to PID −1, no frame and zero spawn and child timings before any launch. |

No timeout or ordinary spawn error counts as a mismatch. The
[signing checks](../decisions/050-launch-identity.md) assume a trusted,
unchanged build. See the [recorded run](../../tests/launch-study/identity.csv).

All columns ending in `_ns` use the monotonic clock. The first row separates
connection creation through handshake from time to the first validated
frame including that handshake. Each request spans the call through client
validation, including the per-request signature check. Rows 28–30 also
include loading and comparing the signed packets. Child time spans
pipe setup through reap and includes spawn setup through return from
`posix_spawn`. These times nest. Do not sum them.
See [ADR 049](../decisions/049-launch-study.md) for the test boundary and
[raw results](../../tests/launch-study/measured.csv) for the reference run.
Keep `make signed-host-test` separate.

## Local development signing

With explicit owner authorization and one existing Apple Development
identity, run `make development-test` on an Apple Silicon Mac. The
separate bundle in `target/development` is for the offline check only.
Require the same sandbox grants, three matching replies, manual recovery,
the static same-ID ad hoc refusal and a failed runtime connection when the
service expects another certificate. Never accept a timeout as evidence.
Keep signing material out of logs and source control.
[ADR 100](../decisions/100-local-identity.md) defines the scope.

## Packaged renderer

On arm64 macOS run `make packaged-test` after installing the Wasm target.
It is also part of `make verify`. The [driver](../../tests/packaged/verify.py)
starts with the fixed `--verify-renderer` diagnostic in the opt-in
`target/isolated/Browser.app`. Require the sandbox-only grants for the
app and XPC service and inheritance only on Raster. Require the ordinary
launch interface, public usage APIs and no private sampler. Compare all
three replies through EOF on separate PIDs under the same launcher.
Each must complete within five seconds including validation.

Independently re-sign temporary copies with a different client build,
an incorrect service pin, an incorrect raster pin or one changed raster
reference pixel. Require the expected refusal at the right step. Only
the last case may match the first two replies. The interrupted client
case also requires a changed build attribute and unchanged service hash.
The same driver runs `--verify-renderer-tab`, `--verify-renderer-stop`
and `--verify-renderer-close`. Require three exact matches in each
unchanged build and a sibling read before first delivery. Compare
`target/isolated/packaged-top.png` and `target/isolated/packaged-end.png`.
Require distinct captures, a visible return link and successful Back.
A stopped or retained and reopened tab must reject the verified image.
The changed-pixel copy must match only the two scans, reject the raster
and retain the original address and history. The active case `--verify-renderer-active` must match only the two
scans, stop the raster after request delivery and confirm reap without
receiving frame bytes. A held completed result is insufficient here.
It must then match operations 4–6 from new children on the same launcher
after an explicit read. Reject output that orders recovery before the
stop receipt.
Check the [pipe controls](../../tests/packaged/Transfer.c) for an open
writer, expired deadline, forbidden data, EOF and invalid descriptor.
The [caller-loss control](../../tests/packaged/Owner.c) requires EOF
from an exited process during incomplete input and output, a confirmed
kill and a second wait returning ECHILD. It uses a private test tool
outside XPC. No test may activate a window, load the Library or use a user
destination.
See [ADR 083](../decisions/083-packaged-renderer.md) for the scope.

## Offline page launcher

On a logged-in arm64 Mac with the same prerequisites as the packaged
renderer, run `sh tests/launch-pages/run.sh` from the repository root.
The [standalone run](../../tests/launch-pages/run.sh) uses offline Cargo,
ad hoc signatures, no windows and no profile. It removes temporary
bundles, leaving build caches under target. macOS can retain test containers.

Require the [C control](../../tests/launch-pages/Child.c) to confirm
terminal waits for valid and malformed replies, Stop, expiry and nonzero
exit. A forbidden caller byte must remain invalid after it has been read.
The [signed receiver](../../tests/launch-pages/Admission.swift) must
return Refused, zero PID and no body for malformed or repeated calls.
The [client](../../tests/launch-pages/main.swift) checks both scans,
title and offset, a mismatched window, policy refusal, both typed errors,
two confirmed active stops, recovery on the same launcher, payloads
one byte below and at 1 MiB, local rejection above it and no counter
wrap. Require the 2,048 × 2,048 frame to pass the Rust reader.
Each spawn in that run must use a different PID.

Check the [three changed signatures](../../tests/launch-pages/verify.py)
on separate copies. Require 4097 for a changed caller UUID with the
original service hash and 4102 for a wrong service pin. Send a malformed
request so the first incoming message would be a refusal without progress.
A wrong tool pin must terminate admission with Untrusted and no spawn.

## Bound Raster service

On arm64 macOS 14.4+ with a corresponding SDK, run
`sh tests/launch-pages/run.sh --bound-raster`. Require all the
[offline page checks](#offline-page-launcher) against the signed service.
Verify that the launcher imports the launch requirement and resource
query and excludes pathname spawn, direct waits, kill and private sampling.
Repeat the default run separately to check the unchanged ownership model.

The [standalone control](../../tests/launch-pages/bound/run.sh) also
runs without XPC. Require both Swift optimization settings to pass,
including exact usage boundaries, an inheritable descriptor above 99,
empty environment, root directory, argument and pipe checks, a stalled
reply, deadline expiry, malformed data, nonzero exit and confirmed cleanup.
A tool ignoring SIGTERM must return no bytes and no permission to reuse.
After its delayed exit, require a termination notification and ECHILD.

Preflight a private copy and substitute a same-ID helper with a different
CDHash. Require either Untrusted with zero PID or Unconfirmed with a
positive PID and no bytes in either case. Both tools must return valid
replies under their own pins. This tests the owner's response only.
Use the separate [diagnostic check](../verification.md#launch-binding-check)
to attribute a signature termination. See [ADR 128](../decisions/128-bound-raster.md).

## Paint timing diagnostics

Use the scoped host checks in [Raster wait ownership](#raster-wait-ownership).
Both fixed observations must pass in both profiles. The diagnostic tests
the nearest lower and higher points first, in 4,000-unit steps on either
side of each failed pause. A mode 2 or mode 8 review message reports a
failing test. It cannot change the signed worker or permit a merge.
For a negative control, use a disposable checkout with the same guest.
Move both initial pauses 12,000 units later in that copy only. Require
both fixture tests to fail, a separate message for each mode, and all
other tests to pass. Repeat the unchanged controls after any calibration.

## Raster wait ownership

Use Rust 1.88 and the existing wasm32 target. On Linux and Apple
Silicon build the ordinary guest and run the scoped host checks.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
for profile in dev release; do
    cargo test --offline --locked --profile "$profile" -p isolator --features paint-checkpoint --lib --bin isolated-renderer -- --nocapture
    cargo clippy --offline --locked --profile "$profile" -p isolator --features paint-checkpoint --lib --bin isolated-renderer -- -D warnings
done
```

On a logged-in arm64 Mac with macOS 14.4+ and a corresponding SDK,
run the following serially. Each invocation builds a fresh ad hoc pair
with unique roles. The guest stays optimized across both host profiles.

```sh
for profile in debug release; do
    sh tests/launch-pages/run.sh "$profile"
    sh tests/launch-pages/run.sh "$profile" --bound-raster
    sh tests/launch-pages/run.sh "$profile" --paint
    sh tests/launch-pages/run.sh "$profile" --paint --bound-raster
done
```

Require the [ordinary](#offline-page-launcher) and [bound](#bound-raster-service)
checks without a paint marker in either executable. The C control must
reject automatic reap. [Simulated waits](../../tests/launch-pages/Wait.c)
use no real PID. Check interruption, lost ownership, failure to signal,
one forced signal, missing and excessive readings, the exact cleanup
cutoff and late wait handling.

Only the two paint builds carry the marker. Require the [signed witness](../../tests/launch-pages/Paint.swift)
to complete operation 31, receive progress only on 32, then close the
lease or cause its sole writer to exit 73. Require zero returned bytes.
The default must return Stopped, then match operation 31 except for the
new operation number on explicit 33. The bound build must return
Unconfirmed, then Refused without a child. See [ADR 151](../decisions/151-raster-owner.md)
for the proof and limitations.

## Interpreted worker

Check the [candidate inventory](network.md#audit-coverage) separately
from the worker run. The [published reports](../decisions/105-audit-scope.md#original-reports)
cover older Wasmi releases. The [Linux compiler replay](../decisions/114-audit-evidence.md#compiler-observations)
checks the four generated Wasmi IR files separately from the registry
sources. The [Apple replay](network.md#apple-release-replay) repeats
the comparison and checks the remapped guest on the target. Its hashes
apply only to that separate library recipe.

Run the [native Wasmi checks](image-costs.md#native-wasmi-host) separately
for image admission under the fixed profile. The signed native worker
still decodes its three large PNGs. The guest should refuse their expansion
locally and preserve the rest of the raster.

Install the Rust 1.88 `wasm32-unknown-unknown` standard library with
`rustup target add wasm32-unknown-unknown` for the selected toolchain. Fetch
locked dependencies, then run `sh tests/isolated.sh`. It builds only a local
module. On macOS it signs a fresh worker bundle and verifies its entitlements.
Check denied host imports, separate memories, fuel, cancellation, restart
and three exact frame and hit comparisons including a separate broker process. Inspect `target/interpreter-tree.txt`.
The separate native metadata probe must still run.

Check that the signed interpreter reports seven denied operations in each
of three guest instances. Absence, timeout and refused connection do not
count. A native control must see the empty file before and after all probes.
Build the ordinary module separately from the fixed denial-test module.

## Page restrictions

Run `cargo test --release --offline --locked -p protocol --test page_policy --test page_wire --test page_window`.
After `sh tests/build-renderer.sh`, run
`BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm" cargo test --release --offline --locked -p isolator --features embedded --test page_style`.
Check both inline restrictions independently and together. Require the
expected image names and pixels and no response to unknown bits. Meta
http-equiv must still produce a document refusal. Verify the linked
sheet, title, hit regions and separate windows with the native controls.

## App reply validation

Run `sh tests/pages.sh` on Linux or macOS with a C11 compiler. It builds
`cargo rustc --offline --locked --release -p protocol --features page-abi --lib --crate-type staticlib`
and links a C caller against the actual [header](../../crates/platform-macos/Renderer/Pages.h).
Require exact limits, status codes, clearing on refusal, and valid owned
results after overwriting both input packets. The negative cases include
every truncated prefix, trailing bytes, misbound IDs, roles, lengths, title,
opacity, geometry, regions, name syntax and duplicates.

## Interpreted page costs

Run `sh benchmarks/page-cost.sh` for [five synthetic sizes](../../benchmarks/page-cost.md).
Compare each completed reply to the native oracle. Record every trap and
timeout. Use the ordinary guest for `sh tests/isolated.sh`, including
the [64 KiB page](../../crates/isolator/tests/page.rs), both scans and
first, middle and last frames. Require no reply for the first excess byte.
Run `cargo test --release --locked --offline -p render-module --lib` to
exercise size classes, zeroing, alignment and reallocation across the
System boundary. Keep the [paint checkpoint](../decisions/071-paint-checkpoint.md)
on the release Wasm module. Never use the study copy for an app build.

## Dense page frames

These cover [ADR 249](../decisions/249-crisp-pages.md). Run
`cargo test --locked --offline -p protocol --test page_scale --test page_window`,
`cargo test --locked --offline -p session --test density` and
`cargo test --locked --offline -p engine --lib paint::canvas_tests`. Build the
guest, then run `cargo test --locked --offline --release -p isolator --features embedded --test page_scale -- --test-threads=1`.
Add the `cost-probe` feature and `--nocapture` to print fuel, guest memory and
whether fuel ran out for each call.

Require the scale 1 frame to equal the plain one byte for byte, dense bands to
join exactly at six scales, scans and frames to agree on a media query, and
refusal of an unknown scale, a larger window or the other tag. The largest
document at 2,048 × 2,048 must match the native engine in the guest. One page
must fail dense and pass plain. The session must then ask exactly once more.
