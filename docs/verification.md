# Verification guide

Record actual results in [progress](progress.md). An executable suite proves
only the assertions it runs. [Milestones](../SPEC.md#milestones) also require
the remaining manual, safety and compatibility evidence. Use the
[M2–M5 checklist](gates.md) to find the next check for each case.

## Reproduction

Run `make check` for documentation (Python 3), the single-engine guard, fixture checksums, Rust formatting,
Clippy and locked workspace tests. Run `make verify` on a logged-in Apple Silicon
Mac for those checks, debug and optimized native self-tests, signed app build,
strict signature validation, plist lint and direct dependency inspection.
Review `target/frameworks.txt` and `codesign -d --entitlements - target/Browser.app`.

The original Field Notes fixtures are project-authored. The native test writes
`target/reader.png`, doubles zoom, activates a scrolled link and checks reset,
reflow, keyboard and pointer navigation, fragments and visible error recovery.
Manually test ⌘+/−/0 and moving the window between displays.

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

## M3 image decoding

Run `shasum -a 256 -c tests/fixtures/SHA256SUMS` and
`cargo test --locked -p engine --lib image::` at the repository root.
Run `cargo test --locked --offline -p inflate` for shared codec tests including
the Huffman checks and [gzip vectors](../crates/inflate/tests/gzip.rs).
To verify image decoding without Cargo, run

```sh
mkdir -p target
rustc --edition 2024 -O --crate-name inflate --crate-type lib crates/inflate/src/lib.rs -o target/libinflate.rlib
(cd crates/engine/src && printf 'pub mod image;\n' | rustc --edition 2024 --extern inflate=../../../target/libinflate.rlib --test -O -o ../../../target/standalone-image-tests -)
./target/standalone-image-tests
```

Both patterns are original project test data with no third-party content or
separate license. Pillow 10.2.0 encoded the initial synthetic RGB matrices.
The PNG is 120 × 60 with three solid 20-row bands, RGB (239,106,68),
(249,200,78) and (30,118,138) from the top. Require exact opaque RGBA for
every pixel. The 90 × 60 baseline JPEG reverses the order (quality 95,
no chroma subsampling). The decoder checks describe its expected pixels below.

Exercise all five PNG filters, transparency, invalid chunks, checksums,
truncation, bad codes and compressed output shorter or longer than declared.
Check failure leaves the prior index valid and budgets unchanged. The
document limit test seeds the byte counter close to the ceiling, so it
establishes accounting only. R4 layout, painting, navigation cancellation
and S3 peak memory require separate integration checks.

## M3 style reproduction

Run `cargo test --locked -p engine css:: --lib` for R3. Synthetic HTML and CSS
in [cascade](../crates/engine/src/css/tests.rs),
[typography](../crates/engine/src/css/typography_tests.rs) and
[box](../crates/engine/src/css/box_tests.rs) tests exercise the computed
map without font measurement, disk resources or network access. Geometry and
pixel checks remain separate.

### GIF calibration

After integrating the image module, run
`cargo test --locked -p engine --lib image::gif` and check that all 11 cases
run. The original [pattern.gif](../tests/fixtures/pattern.gif) is project
test data with no third-party material or separate license. Its
[checksum](../tests/fixtures/SHA256SUMS) pins a 4×3 GIF89a image. Read rows
as `RGB.`, `GB.R`, `B.RG` with opaque full-intensity primaries and transparent
black dots. The hand-packed LZW codes are 4, 0, 1, 2 at three bits then
3, 7, 3, 0, 8, 6, 5 at four bits, least significant bit first.
Verify the screen dimensions and exact channels before layout. Synthetic
cases cover clipped or empty rectangles, both palettes, pass order, extensions,
dictionary limits, malformed streams, truncation and remaining RGBA bytes.

### Baseline JPEG component (R4 and S3)

With the image store, JPEG dispatch and pinned `pattern.jpg` in place, run
`cargo test --locked -p engine image::jpeg` and repeat with `--release`.
Check that the [JPEG tests](../crates/engine/src/image/jpeg/tests.rs)
actually ran. Compare all 90×60 RGBA pixels exactly. Row 19 uses the direct
cosine result documented in the test. The hand-coded scans cover grayscale,
subsampling, clipping, padding and restart markers. Verify that truncated,
unsupported and over-budget frames never yield partial pixels. Check store
accounting and layout separately after integration.

## Offline transport

Run `cargo test --locked --offline -p resources` for the isolated subset of N2,
N3 and S3. Check equivalent origins, unsupported destinations, exact fixture keys,
relative paths, escaped separators and limits with the synthetic URL cases.
Compare exact GET bytes and numeric peers, reject mixed answer sets, retry the
policy with changed answers after redirects and stop before a sixth hop.
Feed fixed and chunked responses whole, bytewise and across every split.
Check truncated and malformed input, cancellation, status preservation, extra
bytes and below/at/above the payload, framing and field count ceilings.
These tests have no resolver, socket or browser privileges.

## Styled document

The project-authored `color.html` and `color.css` use the three calibration
images above. Their checksums are in the same fixture manifest. Run
`cargo test --locked -p browser color_page` for the reference-width replay.
The Mac checks write `target/color.png` and verify a flat interior pixel in
the header after converting the display profile to sRGB. Expect 120×60 PNG, 90×60 JPEG, 64×48 enlarged GIF, a visible alternative
and no metadata or hidden marker. Never resolve the sheet as a document.

## TrueType fonts

Run `cargo test --locked -p engine --lib font::` for the isolated R4 font cases.
Check the [pinned assets](decisions/014-fonts.md) with the fixture manifest.
At 16 px the AV pair advances 2694/128 px including kerning. Check UTF-8
clusters, composed accents, fallback, invalid ranges and resource limits.
Decode all 2,602 glyphs and check control bounds before comparing ink.
The pinned é reaches 1,424 design units above the baseline and e reaches 965.
The synthetic quadratic arch covers 10 of 16 samples in each of two pixels.
Check counters, fractional offsets, mask cancellation and independent work
limits. Repeat with `--release` before the test filter.

## Native shell

[Shell checks](../crates/platform-macos/ShellChecks.swift) exercise independent
windows and tabs, private disposal, last-tab close, overflow, reopen, draft suspension,
Esc, Return and denied navigation with intact forward history offline.
Manually test ⌘+/−/0 and moving the window between displays. Check that the
File and Document menus affect only the key window. Close an ordinary tab,
switch to a private window and verify ⇧⌘T stays unavailable there.

## M3 CPU compositing

With the [font implementation](decisions/014-fonts.md) present, run
`shasum -a 256 -c tests/fixtures/SHA256SUMS`, then
`cargo test --locked -p engine --lib paint::` and
`cargo test --locked --release -p engine --lib paint::`.

The [replay suite](../crates/engine/src/paint/replay_tests.rs) checks synthetic
styled content and the bundled reader. For R5, compare the scene and every
output byte with fresh layout and paint after viewport or content changes.
Check the expected border, padding and image colors independently. Other
paint cases exercise masks for all eight faces, fractional clips, negative
bearings, scroll across zero, focus, alpha, cancellation and resource limits.
Before distribution, verify the [license](../crates/engine/src/font/fixture/OFL.txt)
is present in the built bundle. These tests do not exercise presentation.

[Shortcut checks](../crates/platform-macos/ShortcutChecks.swift) supply an
offscreen key window for native menu dispatch. [Text checks](../crates/platform-macos/TextChecks.swift)
exercise find, link drag versus click, a separate test pasteboard, accessibility
labels and stale action rejection. Verify VoiceOver reading order, wrapped link
activation and normal copy and paste with synthetic text on the desktop.

## Offline fixture IPC

For S2 and the transport portion of S3, run
`cargo test --offline --locked -p protocol --test wire`. The [synthetic vectors](../crates/protocol/tests/wire.rs)
pin v1 framing, unexpected directions and IDs, every truncated prefix,
trailing messages, invalid UTF-8, numeric limits and lengths. Check both
accepted maxima and rejection before any partial write. This does not verify
OS isolation or authorize untrusted documents.

Run `cargo test --locked --offline -p protocol` for the codec, [worker and tab scenarios](../crates/protocol/tests/process.rs)
and [supervisor cases](../crates/protocol/src/supervisor/tests.rs). Expect two
24 px lines at 60 px and one at 320 px. Try stale stop and finish, an old
response on a current pipe, truncated or duplicate input, a nonzero exit
after a complete frame and a child that holds stdout open. A shortened test
deadline exercises termination while fixed instants check the real threshold.
Verify manual recovery after HTML nesting and output limits. Portable Cargo
workers are ordinary development executables. Use synthetic inputs only.

### Signed fixture worker

On a logged-in Apple Silicon Mac with the locked Cargo dependencies cached,
run `make -f tests/protocol.mk sandbox-test`. The [standalone script](../tests/protocol-sandbox.sh)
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

## Static response policy

Run `cargo test --locked --offline -p resources --test static_policy`.
The [synthetic HTTP messages](../crates/resources/tests/static_policy.rs)
exercise each media destination and redirect status, invalid fields,
unsupported policies on both paths, wrong origins, HTTP failures and
truncation. No bytes are sent or rendered.

Run `cargo test --locked --offline -p resources --test metadata --test broker`.
The [bytewise fixtures](../crates/resources/tests/metadata.rs) check the
[accepted syntax](decisions/041-inert-metadata.md), mixed-case duplicates,
empty and 255–257 byte values, invalid dates, excess ages, conflicting
directives, unsupported policies, framing conflicts and redirect refusal.
Check exact repeat GETs after cancellation in the
[fake transport](../crates/resources/tests/broker/static_page.rs). No
referrer or validator may appear and cancelled bytes remain charged.
Repeat the package tests in release mode as described below.

### Decoded body budgets

Run `cargo test --locked --offline -p resources --lib --test decoded`.
The [integration tests](../crates/resources/tests/decoded.rs) feed
64 MiB of identity payload and try another byte across concurrent decoders.
Verify framing is free, discarded output stays charged and a different
document has an independent balance.

Run `cargo test --locked --offline -p inflate -p resources` and repeat with
`--release`. The [content coding tests](../crates/resources/tests/coding.rs)
try every split of fixed and chunked gzip and deflate messages, cancellation,
invalid checksum, raw DEFLATE, unknown and stacked codings and surplus
bytes. Check the original wire headers alongside decoded output.
[Boundary cases](../crates/resources/tests/coding_limits.rs) straddle the
8 MiB encoded and 16 MiB decoded limits with a skipped gzip name and repeated
dynamic blocks. Cancel previous responses and run out of document budget
inside a match. [Broker cases](../crates/resources/tests/broker/coding.rs)
check failed and redirected output stays charged and cannot bypass policy.
These checks do not establish peak memory or worst-case CPU time.

### Controlled broker

Run `cargo test --locked --offline -p resources --test broker` for the
controlled N2–N3 subset. Repeat the complete resource package tests
with and without `--release`. Use the project-authored synthetic HTTP
inputs in this revision and the [pinned PNG](../tests/fixtures/pattern.png).
Check the fixture manifest before comparing bytes.

- [Admission and hops](../crates/resources/tests/broker.rs) must reject
  live intent, callbacks, submissions, premature reads, mixed answers,
  origin changes, a sixth redirect and stale or foreign tickets.
- [Scheduling](../crates/resources/tests/broker/scheduling.rs) must
  honor FIFO priority ties and continue past a saturated origin. Check
  eight per document and origin, sixteen overall, queue and context
  limits, slot reuse, close, replacement and cancellation.
- [Clock cases](../crates/resources/tests/broker/timing.rs) straddle the
  inclusive deadlines by one millisecond. Expire stalled pins, headers,
  bodies and queued requests. Reject clock reversal.
- The [fake transport](../crates/resources/tests/broker/static_page.rs)
  must record five exact GETs for a redirect, HTML, CSS, missing image
  and valid PNG, including a different checked peer on the second hop.
  Check terminal media, policy and framing failures, repeated explicit
  requests, no fallback, zero sends on rejected pins and an independent
  allowance after another document exhausts 64 MiB.

No OS denial, real peer binding, cache persistence audit, target memory
measurement, browser integration or TLS is demonstrated by these checks.

## Offline TLS

Run `cargo test --offline --locked -p tls` with the locked crates cached.
[Framing](../crates/tls/tests/framing.rs) checks short headers, unknown
types and payload bounds before allocation. No DNS, sockets or system roots.

The [handshake tests](../crates/tls/tests/handshake.rs) exchange records with
a [memory-only rustls server](../crates/tls/tests/support/mod.rs). Each run
generates fresh synthetic ECDSA keys, a root, an intermediate and a leaf for
`fixture.test`. No durable fixture, private key or network endpoint.
Use a correct system clock. Check that the peer receives SNI and HTTP/1.1,
accepts client Finished, and that wrong roots, names, expired leaves, absent
intermediates, client-only usage, unoffered selections, missing ALPN and
record corruption fail. Unit cases isolate transcript verification
and declared limits. Verify `cargo tree --locked -p tls -e normal` excludes
the rustls stack and rcgen. Check that only the exact webpki-roots data
version is present and that bundled trust rejects the private chain.
See [dependency scope](decisions/020-tls.md) and [signature policy](decisions/040-tls-interop.md).

Exercise P-256 and P-384 chains against the synthetic server. Run
`shasum -a 256 -c crates/tls/tests/rsa/SHA256SUMS` from the repository root.
The [RSA tests](../crates/tls/src/certificate/rsa.rs) use project-generated
public vectors. Python cryptography 41.0.7 generated two 2,048-bit keys in
memory, a private test CA and a server certificate for fixture.test signed
with PKCS#1 SHA-384, valid 2020–2120. It signed the RFC 8446 server proof
over SHA-256 of the ASCII text `fixture` with both hashes and paddings.
PSS uses matching MGF1 and digest-length salt. Require PSS to succeed and
PKCS#1 to fail for both hashes. No private keys retained or Python runtime
needed for these tests.

[Application cases](../crates/tls/tests/application.rs) compare the exact
synthetic request and response, exercise each shutdown order, reject unclean
EOF, repeated records and KeyUpdate, and test payload and record ceilings.
The peer emits 7, 8 and 9 tickets with early data hints in short records.
Require no ticket bytes, exact subsequent data and clean closure through
eight tickets, then terminal rejection above the cap. Confirm the hello
offers PSK-DHE mode without identities or early data. Check [ticket cases](../crates/tls/src/tickets/tests.rs)
at adjacent sizes, lifetimes and extension counts, across arbitrary splits,
and with malformed lengths and duplicate or misplaced extensions. Require
failure on interleaved application data or closure during a partial ticket.
Repeat the package command with `--release`. These checks cover neither
HTTP semantics nor live networking, isolation, elapsed time or peak memory.

## Controlled HTTPS

Run `cargo test -p transport --locked`. Inspect the [synthetic exchanges](../crates/transport/tests/exchange.rs)
for exact request bytes, authenticated closure, an expired ticket before GET,
wrong trust, early EOF and an extra record after closure. The peer lives in
memory. No HTTP message in the test requires a live host or system trust root.

[Stream tests](../crates/transport/tests/stream.rs) use six transport read
strides, chunked HTTP and a complete Guide fixture. Include premature EOF,
extra data before client Finished and excessive record headers.

### Offline rendering baseline

For partial G4 and V03 evidence, run the [Linux baseline](../benchmarks/README.md)
on a clean checkout. Run `cargo test --offline --locked -p engine --example offline -- --test-threads=1`
and repeat with `--release` before `--example`. Verify generated node counts,
the over-limit refusal, real frame and resize checks, corrupted reference
rejection, bounded controls and statistics. Use `sh benchmarks/run.sh` to
collect six sequential cases. Verify each process peak, the raw stage sums,
sample counts and summaries. Preserve the complete report. This does not
exercise the paired target builds above.

## M5 script experiments

Use Rust 1.88 and a C compiler. Fetch locked dependencies before going offline.
Run `cargo test --offline --locked -p script -- --nocapture` for the
[worker suite](../crates/script/tests/supervisor/mod.rs). On Apple Silicon
run `sh crates/script/macos/check.sh` to exercise a signed release copy.
Require strict signature verification, only App Sandbox, no system renderer,
and permission denials on both read and write opens of both synthetic files,
a loopback connection and a bind after positive controls. The probe feature
is test-only. It never receives a script or opens a personal profile.

Expect a killed native stall, rejected unknown case, separate deadline, stack,
heap and queue failures, 999 and 1,000 successful timer and job registrations,
1,001 rejected, bounded rescheduling and a fresh working timer after failures.
Check the forbidden globals and rejected module import. The portable suite
alone supplies no OS isolation evidence. See [limitations](decisions/023-script.md).

For R03 and J02 run `cargo test --locked -p engine --lib html::`.
Check [edits](../crates/engine/src/html/dom/edits.rs) for retained handles,
reciprocal links, stale documents and atomic rejection at resource limits.

### M2 fixture records

Run `cargo test --locked --offline -p browser profile::` for the isolated
[policy tests](../crates/browser/src/profile/tests.rs). Check default-off
capture, exact keys, private rejection, local search, rename and removal,
history and preference clearing, stale tickets and ordered lazy candidates.
The same filter runs [storage cases](../crates/browser/src/profile/storage_tests.rs)
in fresh temporary directories. Check busy and unsafe paths, truncated and
complete staging files, byte preservation on version or damage errors, stale
saves and reopen after clearing. The codec checks all truncations of a maximal
record and malformed payloads with matching checksums. Keep the B3 UI and
P1–P2 real restart, crash and privacy inspection cases separate.

## Offline raster worker

For R05–R09 and the v2 exchange, run
`cargo test --locked --offline -p protocol --test color -- --nocapture`.
The [comparison](../crates/protocol/tests/support/color.rs) sends the
pinned color page, sheet, PNG, JPEG and GIF through a real pipe. Independently
prepare those fixtures with the engine in process. Require the styled header,
three images, alt text and return link. Compare all 7,372,800 RGBA bytes
at 1,024 × 1,800, scale one, scroll zero. Check link hits across the viewport
at each pixel center in and immediately above and below the link rows.
This checks parity on each host, without an independent rendering oracle.

Run `cargo test --offline --locked -p protocol --test raster_wire` for
[v2](../crates/protocol/tests/raster_wire.rs). Check wrong roles, aliases,
version and operation mismatches, every truncated prefix, forged budgets,
opaque pixels, exact dimensions, target filtering and reverse occlusion.

Run `cargo test --offline --locked -p protocol --test raster_process` for
[real raster children](../crates/protocol/tests/raster_process.rs). Verify
exact resource names and roles, inert unsafe targets, image fallback, repeated
CSS at 65,535 through 65,537 bytes, replacement, cancellation, stale IDs,
maximum viewport and preservation after HTML and frame metadata failures.

## Offline CSS color vectors

For R05, V02 and X1, follow the [corpus instructions](../tests/wpt/README.md).
Check the hashes first and repeat the Cargo command with `--release` before
`--test`. Check the vector summary separately from Cargo's test count. Run
`cargo test --offline --locked -p engine --lib css::` for earlier regressions.

Report all selected rows, mismatches, unexpected passes and skips. Record any
crash or external timeout as an incomplete run. There is no per-row watchdog.
See [ADR 027](decisions/027-offline-wpt.md) for the limits of this evidence.

Verify project-authored HTML using
`shasum -a 256 -c crates/script/fixtures/SHA256SUMS`. The
[event case](../crates/script/fixtures/event.html) starts at Go and idle.
Require CTUP for capture, target, upward bubbling and promise, plus end
from the appended span. The prevented action and cancelled timeout add
nothing. Two equal deadlines and one later timer produce CTUPAMBL with the
microtask M between A and B. Compare every 320×100 RGBA pixel to a static
reference. For navigation, require the old document owner to expire with
a pending callback and a fresh timer queue to leave only new visible.

For J2 also run the [active timer](../crates/script/src/navigation.rs).
The control must paint leavingJob then leavingJobTimer. Require exactly
the byte T from inside the active callback and no stderr. The supervisor
must kill and reap that worker within the watchdog path, then launch a
fresh worker. An ordinary deadline exit fails this check. Reuse the same
element ID, verify no pending timers or submissions and compare newPage
with the entire static frame after the new timer. Other cases permit no
output on either stream.

For J3 the [form fixture](../crates/script/fixtures/forms.html) must
produce one GET and one POST with one cancelled attempt on explicit action. Compare exact bytes
in the [worker assertions](../crates/script/src/requests.rs). Check repeated
names, omissions, line breaks, non-ASCII bytes and spaces. Require zero
submissions on replacement. Check 8,191, 8,192 and 8,193 encoded bytes,
cumulative input edits and the ninth submission. Fetch must render waiting
before fixture response once. Invalid paths, origins, methods, options and
oversize encodings yield 13 rejections without a successful read or form.
Reopening the fixture immediately, after a different page and in a fresh
worker must restore default values with no submissions. In form-mismatch,
change only the observed POST copy. Require status 15 with both streams empty.

### Offline request observation

For additional Linux x86_64 evidence after the script tests, run each of
forms, form-mismatch, form-reopen, form-bounds, fetch, denied, timer-control
and replacement as `$name` below. Use strace 6.8 summary mode only, with
an empty environment. Never log arguments, buffers or worker output.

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

For an interrupted writer, run
`cargo test --offline --locked -p browser profile::storage::restart`.
The [child test](../crates/browser/src/profile/storage/restart.rs) commits a
clear and exits with status 77 after syncing the next candidate. The parent
checks captured output for a private marker, reopens without the lock held,
rejects stale work and verifies that only the committed bookmark survives.

The Rust filter also tests [ABI validation](../crates/browser/src/profile/native/tests.rs)
and ownership after replacement. Run `make native-test` on the Mac, then
`make release && target/release/Reader --self-test`. Require the final
`Profile checks passed.` line. The [native checks](../crates/platform-macos/ProfileChecks.swift)
create a fresh owner-only temporary directory, compare committed bytes across
denials, exercise local search, reopen the store and reject an outdated save
after clearing. They do not select a personal profile or order a window.

## Controlled document pipeline

Run `cargo test --locked -p protocol --test color -- --nocapture` for both
deliveries and `make verify` for the signed Mac worker. Expect one localized
404 and two exact color comparisons. Inspect normal dependencies of the worker
and browser separately to ensure the peer and signing probes remain test-only.

## Isolated discovery

Run `cargo test --locked -p protocol --test discovery --test color -- --nocapture`.
The worker must reject base or policy changes, unsafe or duplicate reply names,
stale operations and more than 64 distinct names. A hidden image must produce
no candidate. Compare the received document and assets with the local table
before the raster checks. The same pipeline runs during signed verification.

## Reader acceptance replay

Use `cargo test --locked -p browser acceptance` to check navigation counters,
the independently derived reference-width geometry and retained document
updates. Use `cargo test --locked -p engine --lib malformed_recovery` for
split recovery and budget failures. Compare physical display behavior separately.

### Offline DNS messages

Run `cargo test --locked --offline -p resources --lib --test requests`
and repeat with `--release` for partial N2 and S3. The [wire tests](../crates/resources/src/dns/tests/mod.rs)
use fixed, synthetic bytes only. Check the exact questions, wrong IDs,
flags and sections, every truncated prefix of both direct replies, a
single empty family, both empty, mixed private answers and fresh redirect
IDs. Verify the original HTTPS authority and port survive [compressed
aliases](../crates/resources/src/dns/tests/aliases.rs). Reject cycles,
conflicts, orphan records, invalid targets and pointers into address data.
[Boundary tests](../crates/resources/src/dns/tests/limits.rs) exercise
below, at and above each DNS ceiling. No external lookups, broker ticket
integration, live peer verification or resolver cancellation are exercised.

Run `cargo test --offline --locked -p engine --lib styled::` for R4.
Check block image size, centering, sibling margins, ID and linked border
hits at both widths. Compare fallback and decoded block advances with a
declared height shorter than the parent line height.
For inline flow, check exact fit and a one-pixel overflow with closing
padding, leading and trailing collapsed spaces, nested decorations across soft
and forced breaks, linked padding, overlapping siblings and post-wrap IDs.
Check opaque nested fill and ink samples with the pinned CPU painter.
Repeat inline layout on one DOM with absent and decoded images. With two
declared sides, compare the link bounds, ID, following text and total
advance at both widths. With one side, check the transition from measured
alt text to the decoded aspect ratio. Never emit an unavailable image index.

### M2 foreground decisions

Run `cargo test --locked --offline -p browser actions::tests` for B4.
Check the committed origin, mode and fixed capability. Try unapproved,
denied, unsolicited, background, unsupported, pop-up and duplicate requests.
Replay a reply across owners and after deselection, stop, replacement,
reload, failed navigation or closure. Only an approved current handoff
may succeed once. Exercise 15, 16 and 17 documents and reuse capacity.
The harness models trusted input. Mac prompt presentation, input provenance
and shell event routing remain separate checks.

### M2 synthetic transfers

Run `cargo test --locked --offline -p browser actions::` in debug and with
`--release`. For B3 and B4 verify one upload delivery, cancellation at the
chooser or destination, wrong-capability refusal, safe names and explicit
reveal after completion only. Check exact chunk contents and progress, then
interrupt a partial transfer and retry the same name. Late events must leave
the retry intact. Reject duplicates including case variants. Exercise
63/64/65 byte names, 65,535/65,536/65,537 byte bodies and 7/8/9 completed
entries. Check independent clears and private teardown with two private tabs
and one ordinary tab. No host filesystem, network or viewer is involved.
Keep actual OS quarantine, restart and native integration checks separate.

The signed CPU probe must terminate with SIGXCPU. Its independent
five-second loop cutoff fails the test if the signal never arrives.
On macOS run `cargo test --offline --locked -p protocol --lib` for the
[RSS boundary](../crates/protocol/src/supervisor/resident.rs), task
retirement versus permission denial and the one-byte threshold with
a live child. This avoids creating real system memory pressure.

The [storage probe](../crates/protocol/src/bin/fixture-worker/storage.rs)
requires the expected sandbox home. The first launch exclusively creates
an empty marker named with the temporary directory suffix. Require its
creation acknowledgement and SIGXFSZ on the one-byte write. A second
launch must open the marker, unlink it and verify zero bytes. A missing
marker or unexpected denial warrants review. This reproduces a **failed
isolation requirement** even when the test passes. A forced interruption
between launches could leave an empty synthetic marker.

### Signed worker resource samples

The same sandbox command requires Python 3 for [synthetic grayscale PNGs](../tests/protocol-images.py).
Keep the eight comma-separated rows in the order of the [recorded samples](../benchmarks/results/mac-limits-3.csv).
The [driver](../crates/protocol/examples/sandbox-check/usage.rs) checks the results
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

The [boundary cases](../crates/script/src/runtime/boundaries.rs) check the
100 ms deadline at offsets −1, 0 and +1 ns. Only the first may proceed.
Keep the infinite task and microtask interruptions as independent checks.
Require a rooted 63 MiB buffer in the reported 64 MiB VM heap. A single
64 MiB request and both neighboring byte lengths must fail with heap
status because VM state consumes part of the budget. For recursion require
a successful 32 calls and stack failure at 8,192. Bisect that interval and
replay two successes followed by two stack errors across the boundary.
Neither recursion depth nor a buffer length measures total bytes consumed.

The [async cases](../crates/script/src/budgets.rs) await one shared
fulfilled promise. Require 999 and 1,000 continuations to finish. At
1,001 async calls or thenables require job failure (13) before the first
deliberately stalled job could time out (10). Mix 1,000 async continuations
with one timer in either order and check which registration failed.
Expect 1,999 completions across two tasks after a cancellation. Check
first-failure retention, conservative rejection accounting and queue
operations after built-in methods change. These checks do not measure
native queue length.

## Signed native host

Install the [module target](#interpreted-worker) first. Run `make signed-host-test` on the development Mac or include it with
`make verify`. The [test build](../tests/macos/host.mk) compiles
[probes](../tests/macos/HostChecks.swift) under a separate app identifier.
Expect positive controls, six explicit denials and a verified restart.
The test uses an exclusive random folder in its own container. An interrupted
run can leave that test folder. Do not substitute a personal application path.

## Import-free build experiment

On a development machine with Rust 1.88's `wasm32-unknown-unknown` standard
library and Node 24 with the Wasm interpreter, run `sh tests/module.sh`.
The [smoke test](../tests/module.mjs) checks imports, lifetime, growth and
separate memory, layout, image and sheet discovery, a solid pixel and a
link reply. It takes no remote input. The test tool is never packaged.

### Controlled connector

Run `cargo test --locked --offline -p broker` and repeat with `--release`.
Use the [memory channels](../crates/broker/tests/support/mod.rs) only.
Check [peer binding](../crates/broker/tests/driver.rs), the exact GET after
one-byte writes and reads, both DNS answers, datagram limits, explicit
trust, authenticated EOF and policy refusal. [Lifecycle tests](../crates/broker/tests/driver/lifecycle.rs)
exercise cancellation before and during I/O, redirects, duplicate owners,
sibling expiry and inclusive operation, header and total deadlines.
Check `cargo tree --locked --offline -p broker -e normal` excludes rustls
and rcgen as direct or transitive server dependencies. No OS sockets,
actual resolver verification or target isolation evidence in these tests.

Verify duplicate IDs and numeric hosts issue no queries, a stalled TCP
read retires its channel and the IPv4 and IPv6 local address calculation
selects port zero. Never run the socket methods. Build with
`cargo build --locked --offline --release -p broker` and confirm
`target/release/libbroker.d` excludes `crates/broker/src/sockets.rs`.
On Linux, run each broker test binary directly under
`strace -f -qq -e trace=%network` and expect zero network calls.

## Signed XPC fixture checks

`make signed-host-test` embeds the [renderer test service](../tests/macos/xpc/main.swift)
and runs a [bounded client](../tests/macos/ChildChecks.swift). Check that the
host and helper have distinct bundle identifiers and each has App Sandbox
only. Require two real connection interruptions, no reply during the second,
working sibling navigation and a fresh matching frame after explicit recovery.
Check all 307,200 RGBA bytes, the full-page blocker and the top-left
64 × 32 link to `guide.html` against the [fixed drawing](../tests/macos/FixtureFrame.swift).
Mutate header fields, dimensions, noninitial pixels, opacity, hit metadata,
target and complete length. Reject zero and stale identities. After
`sh tests/build-renderer.sh`, run
`BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm" cargo test --offline --locked -p isolator --release --features host-probe --lib`.
An over-depth guest failure must leave the entire output buffer untouched.
The test-only XPC client is separate from the production application.

Require the unsandboxed control to succeed at all six file and socket
operations before either signed launch. Expect four frames from four
different processes, each with six permission errors recorded after
painting. Within one process a repeated call must be refused explicitly and
a competing connection must fail. A stop must return no frame. Every
returned process must exit unprompted and be gone when the driver checks.
No connection may reach the listener and neither external file may change.

Allow about a minute. macOS waits about 10 s before relaunching an exited
service, so the six launches dominate the run. Do not shorten the client's
15 s wait or treat a timeout as a refusal.

## Interpreted worker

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

### Controlled broker process

Run `cargo test --offline --locked -p broker` in debug and with `--release`.
The [wire tests](../crates/broker/src/ipc/tests.rs) check header rejection,
stale replies on a pipe, truncation, role and budget boundaries, cancellation
and expiry with a buffered result. The [receipt tests](../crates/broker/src/ipc/tests_v2.rs)
reject mixed v1/v2 traffic, invalid identities, wrong roles, impossible
statuses, decorated or noncanonical final URLs and origin changes. Check
below, at and above the 8 KiB final URL limit. The [control tests](../crates/broker/src/ipc/control_tests.rs)
stop an acknowledged but unanswered pipe exchange and verify child exit.
Simulate timed-out I/O, header and total deadlines with a followup already
queued. Require one timeout and no further dispatch.

The [example checks](../crates/broker/examples/controlled/checks.rs)
run separately without a test harness. Expect successful exit after exact
fixture comparisons, relative CSS after a redirect, policy and media
rejections, local 404 recovery, cancellation during TLS, stopped and obsolete
generations, and exhaustion of 64 attempts. Test filters still run this
whole example. Require `/old/start` and `/old/sheet` to return their final
canonical addresses. Check `/wrong-cert` emits no GET, `/status` reports
503, and `/transport`, `/policy` and `/protocol` are distinct. Deny both
`/cross-origin` and `/query-redirect`. After `stall.png`, require timeout
then a stale followup. After `absent.png`, require successful images.

Build the [example](implementation.md#controlled-broker-process) and run
`strace -f -qq -e trace=%network,open,openat,creat,execve target/release/examples/controlled-broker`
on Linux. Review child launches and startup opens. Expect zero network calls
and no fixture or profile file opens. Check the normal broker dependency tree
and release library inputs as in [controlled connector](#controlled-connector).
Runtime observation alone cannot establish OS denials or signed renderer parity.

Run `cargo test --locked -p broker --lib pool` and check that 32 concurrent
contenders cannot exceed one origin's eight slots. The separate-process
harness tests actual control children, denial, cancellation and reuse.

### M2 provisional navigation

Run `cargo test --offline --locked -p browser reader::` with the bundled
fixtures. The [late completion test](../crates/browser/src/reader/provisional.rs)
pauses guide layout on a worker until color commits. Expect two fixture
requests, two parses and one commit. Run the [redirect cases](../crates/browser/src/reader/provisional/redirects.rs)
at four, five and six hops and 4,095–4,097 input bytes. Compare the pending
label and committed URL separately. Check denial, stop, tab drop, stale
input, generation exhaustion, history traversal, reload and resize during
preparation. Verify that [synthetic failures](../crates/browser/src/reader/provisional/failures.rs)
and an over-limit HTML token leave the visible document intact. These tests
do not exercise asynchronous delivery through the native shell.

### Native Library

Run `make native-test`, then `make release && target/release/Reader --self-test`
on the Mac. Require both `Library storage checks passed.` and
`Library controls passed.` before the final profile result. The
[coordinator checks](../crates/platform-macos/LibraryChecks.swift) use a
temporary parent, reopen after clearing during an in-flight save and force
a stale edit from a second coordinator. The [control checks](../crates/platform-macos/LibraryControlChecks.swift)
use unordered windows, a simulated key window and sheet content without
presenting a sheet. Inspect `target/library-*.png` for full keys, visible
actions, readable validation and empty states at 440 and 520 points.
Check the ordered duplicate keys and single-tab selection after reopening.

For a separate visible check, use a clean disposable Mac account. Confirm
that ⇧⌘L and ⌘D follow the active ordinary window, Esc cancels and ⌘L
resumes a suspended draft. Try a 16-tab save and a 17th tab, a fragment,
an unsuccessful navigation and a private window. Restart, inspect both
preferences and review the saved list before opening just one entry.
Clear history and verify the next launch retains bookmarks alone among
the three lists. Check focus traversal, VoiceOver and the thin toolbar at
minimum width. Never run this manual check against a personal profile.
