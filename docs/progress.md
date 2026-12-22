# Project progress

**Current stage** · M1 verified on the development Mac. M2 and M3 open under the single-engine plan.

Read [the milestone gates](../SPEC.md#milestones) for acceptance criteria and
[the decision index](decisions/README.md) for rationale. Newest entries come first.

## M6 offline performance evidence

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

## M4 offline process boundary

The integrated `make verify` target now requires the signed worker checks.
All 16 protocol tests, formatting and strict all-feature protocol Clippy
passed on Linux after integration.

### Fixture sandbox

**2026-12-21 · 0.6-protocol.3 · A03, S01–S03 · Partial S1–S3**

The [standalone check](verification.md#signed-fixture-worker) builds a
development-only variant of the same fixture worker. An initial signed
command-line binary trapped before serving requests. The background bundle
with a distinct identity launched successfully. Entitlement inspection
initially produced a human-readable dictionary. Explicit XML output allowed
strict comparison of the signed values. [ADR 019](decisions/019-fixture-ipc.md)
records the test-only entry point and remaining isolation limits.

On arm64 macOS 27.2.1 with Rust 1.88.0, `make -f tests/protocol.mk sandbox-test`
passed on the temporary source copy. Strict signature verification, plist
checks and the exact App Sandbox entitlement passed. Only libSystem linked
directly. Positive controls opened both synthetic files and connected to the
harness listener. The worker returned six permission denials for document
and profile read/write opens, loopback connect and listen. The signed build
laid out the two 24 px lines, rejected a stopped result, preserved that frame
on excessive nesting and rendered a fresh replacement. No personal files,
public hosts or profile contents were used.

Protocol tests passed 16/16 on that Mac in debug, both with default features
before adding the probe and with all features afterward. Linux x86_64
Rust 1.88.0 release passed 16/16. Strict all-target, all-feature protocol
Clippy passed on both hosts. Linux protocol formatting, the single-engine
guard and shell syntax passed. The native target refused Linux as expected.
The Mac source, test and manifest hashes matched the worktree. No full
workspace, native reader, distribution or peak usage checks here.

M4 stays open. Next, verify a production launcher, broker and shell recovery,
container isolation across documents, resource budgets and independent
security review. The development sandbox results do not authorize public
documents, scripting or distribution.

### Fixture worker

**2026-12-21 · 0.6-protocol.2 · A03, N01–N02, S01–S03 · Partial S1–S3**

The [worker](../crates/protocol/src/bin/fixture-worker.rs) runs engine HTML,
CSS and styled flow on synthetic bytes. Fixed 10 px advances and a lookup
that always misses isolate wrapping from external fonts and resources.
One process, supervisor and I/O thread per pending tab cost more than a pool
but allow termination even during blocked pipe I/O. The supervisor waits up
to 5 ms between exit checks and wakes on cancellation. The 5 s ceiling
bounds stalled workers with ample headroom for debug fixture builds. See
[ADR 019](decisions/019-fixture-ipc.md) for the authority boundary.

On Linux x86_64 Rust 1.88.0, a regression first accepted a 16,385-byte
request that displaced pending work. The harness now shares the codec's
limit check before replacement. All 16 locked offline [protocol tests](verification.md#offline-fixture-ipc),
strict all-target protocol Clippy, protocol formatting and the single-engine
guard passed. The same text wrapped into two lines at 60 px and one at
320 px. Cancellation, nonzero exit after valid output, stale work, deadline,
launch, parse and layout failures left no eligible failed frame.

The portable harness assumes a trusted executable with no descendants holding
pipes. It blocks on finish and teardown, so it must run off the UI thread.
OS restrictions, resource measurements, shell recovery and the broker remain
unverified. Next, run a signed fixture worker against synthetic denials.
No workspace-wide or native tests in this slice.

### Fixture IPC v1

**2026-12-21 · 0.6-protocol.1 · A03, S01–S03 · Partial S2–S3**

The new workspace crate checks direction, identity and structure before
decoding a single message. [ADR 019](decisions/019-fixture-ipc.md) records
the bounded binary format. Fixed buffers cost stack space and keep allocation
independent of claimed lengths. The fixture limits leave room for wrapping
and per-run geometry while excluding large documents and extreme CSS bounds.
No dependency outside the workspace was added.

Linux x86_64 Rust 1.88.0, locked offline [wire tests](verification.md#offline-fixture-ipc)
passed 7/7 after the initial missing API. An independent request vector,
truncation at each byte, trailing output, stale IDs, invalid lengths, geometry
and malformed text were exercised. Strict protocol Clippy flagged an unbuffered
iterator for the single EOF probe. A one-byte read resolved it. Protocol
formatting, strict all-target Clippy and the single-engine guard passed.
Next, bind the checks to a real worker and exercise cancellation. No target
OS, process, whole-workspace or live integration evidence in this slice.

## Offline resource broker

### Scheduled static loads

**2026-12-21 · 0.6-broker.3 · F01–F04, N01–N05, A03, S03 · Controlled M4 N2–N3 subset**

Added a [single-owner broker](implementation.md#controlled-broker) with
bounded queues, checked peer selection per hop, priority dispatch and
document cancellation. [ADR 022](decisions/022-offline-broker.md#scheduling-and-lifetime)
records the limits, clock and identity tradeoffs. Clone one bounded GET
for the fake transport so the broker retains the authoritative plan while
the caller owns the pin. The driver supplies discovered resource references
to keep HTML parsing outside the transport. No reader or dependency changes.

Linux x86_64 Rust 1.88.0. The broker tests first failed on missing exports.
All 48 tests passed with `cargo test --locked --offline -p resources`
and again with `--release`. The [15 broker cases](verification.md#controlled-broker)
covered intent denial, stale events, header and total stalls, limits
and recovery. The fake recorded five expected GETs, including a changed
peer and a local 404. An invalid pin emitted zero. A second document
still loaded after the first exhausted 64 MiB. The nine fixture checksums,
single-engine guard, package formatting, strict all-target Clippy, local
documentation links and staged whitespace passed.

No full workspace or Mac tests. No DNS, sockets, TLS, decompression,
sandbox, memory measurement or live browsing. N2–N3 and M4 remain open
for integration and review. Next, verify cancellation and identity across
the isolated driver boundary before considering a live transport.

### Document body accounting

**2026-12-21 · 0.6-broker.2 · F03, S03 · Partial M4 N3 and S3**

Charge identity payload spans when the parser consumes them. Waiting until
finish would allow concurrent requests to buffer more than the document
limit. Counting even the valid prefix of a rejected span keeps accounting
independent of read splits but can exhaust the budget on failed responses.
Reuse parser phases to expose validated header receipt without rescanning.

Linux x86_64 Rust 1.88.0. The initial tests failed on missing budget and
header APIs. All 33 locked offline resource tests passed, including the
[five budget and header checks](verification.md#decoded-body-budgets).
Real fixed and chunked bodies reached 64 MiB and the next byte failed.
The 16 MiB per-resource check used counters since identity input stops at
8 MiB. Package formatting, strict all-target Clippy and staged whitespace
passed. No workspace, native, memory or live checks. Next, enforce a single
budget per broker document and release stalled requests.

### Static response policy

**2026-12-21 · 0.6-broker.1 · F02–F04, N02 · Partial M4 N2–N3**

The [static classifier](decisions/022-offline-broker.md) uses the complete
response to reject unknown fields before delivery or redirect. This narrow
allowlist costs compatibility but avoids guessing which policies are safe
to ignore. Keep the framing API separate for transport diagnostics. Report
HTTP status independently of parser errors. Only accepted content carries
bytes and diagnostic formatting omits the body.

Linux x86_64 Rust 1.88.0. The policy tests first failed on missing exports.
All 28 tests passed with `cargo test --offline --locked -p resources`,
including five [policy tests](verification.md#static-response-policy).
Package formatting, strict all-target Clippy and staged whitespace passed.
No workspace, native or live checks. Next, bind each response to a scheduled
request, check deadlines and account for document-wide decoded bytes.

## M4 offline TLS

### TLS path evidence

**2026-12-21 · 0.6-tls.4 · F03, S03 · Partial N2 and S3**

Extend the in-memory peer with an intermediate so path construction matters
on every successful exchange. This costs another generated key per fixture
and exercises chain fragmentation beyond the original direct issuer case.
No production changes. Missing intermediate, client-only certificate usage,
unexpected session ID, unoffered suite and compression were rejected.
Linux x86_64 Rust 1.88.0 passed all 20 [offline cases](verification.md#offline-tls)
in both debug and release, package rustfmt and strict all-target Clippy.
RSA interoperability, independent review and Mac broker integration remain open.

### TLS application records

**2026-12-21 · 0.6-tls.3 · F03, S03 · Partial N2, N3 and S3**

[ADR 020](decisions/020-tls.md) separates traffic keys, enforces a finite
record budget and rejects post-handshake messages. Preserve a read direction
after local shutdown to avoid discarding an outstanding response. Require
authenticated peer closure even for an otherwise plausible body. This
deliberately refuses peers that rely solely on transport EOF.

Linux x86_64 Rust 1.88.0 passed all 18 [offline tests](verification.md#offline-tls)
in both debug and release, package rustfmt, strict all-target Clippy and the
single-engine guard. The memory-only peer received an exact synthetic GET.
The client recovered the exact multi-record HTTP response. Both shutdown
orders, premature EOF, repeated ciphertext, unsupported KeyUpdate, fragment
sizes and the outbound record cap passed. No broker, HTTP parsing, live load,
Mac, peak allocation or independent security review. All M4 gates remain open.

### TLS handshake

**2026-12-21 · 0.6-tls.2 · F03, S03, S04 · Partial N2 and S3**

[ADR 020](decisions/020-tls.md) records the restricted client and dependency
provenance. Buffer bounded fragments to handle legitimate record splits.
A transcript hash avoids retaining the full flight. Record and message caps
bound tiny-fragment and chain costs at the expense of large server flights.
Take ownership on each step so failure cannot retry partially advanced keys.

Linux x86_64 Rust 1.88.0 passed 12/12 [locked offline tests](verification.md#offline-tls),
package rustfmt and strict all-target Clippy. The initial lint run flagged
rustls's deprecated classical provider. A scoped test-only expectation records
why the P-256 peer uses it. The server accepted client Finished even with
one-byte ServerHello fragments. Negative checks include trust, DNS, expiry,
ALPN, record protection, transcript tag, list and message budgets. Cargo's
normal dependency tree excludes rustls and rcgen. No RSA interoperability,
application exchange, external audit, Mac or public network checks. Next
exercise protected data and clean closure.

### TLS framing

**2026-12-21 · 0.6-tls.1 · F03, S03 · Partial N2 and S3**

[ADR 020](decisions/020-tls.md) keeps transport outside the protocol crate.
Check the exact GCM allowance instead of the larger generic ciphertext cap
to bound caller buffering earlier. This couples framing to the only suite.
Linux x86_64 Rust 1.88.0 passed both [offline tests](verification.md#offline-tls),
package rustfmt and strict all-target Clippy. Authentication, application
data, Mac and broker checks remain open. No browser or entitlement change.

## Design workflow

**2026-12-21 · Revision 0.8 · D01, D1 · Planned**

The owner requested a distinctive browser design with deliberate reference
study, multiple mockups and screenshot review. Added the process to the
[contributor rules](../AGENTS.md#design) and the [specification](../SPEC.md#design).
M7 follows engine work so that the final chrome can reflect working workflows.
Checked links, roadmap order and D1 coverage. The combined Mac suite passed
175 Rust tests and both debug and optimized reader, shell, text and keyboard
checks on arm64 macOS 27.2.1. No redesign or visual approval
is claimed.

## Rust frame presentation

**2026-12-21 · Revision 0.7a · A02, R05–R09, N1 · Native integration**

The three bundled pages now use the Rust font and CPU paint pipeline.
The linked color study exercises cascading styles, images and alternative
text. The original pages keep their built-in typography. The bridge replaced
JSON and the platform font callback with versioned C metadata and separately
borrowed RGBA pixels. This removes serialization dependencies and duplicate
text layout. It requires matching C layouts and a copy of each new bitmap
before returning control to AppKit. Mask caches retire with a document.
Generation checks reject stale measurement and paint requests.

The first native color check reported the wrong RGB despite a visually
correct frame. The bitmap was Display P3 while `colorAt` returned generic
calibrated components. Cropping the tagged bitmap and converting through
Core Graphics verified the CSS header within two levels per sRGB channel.
The independent Rust check requires exact bytes. Reviewed both the original
reader and color captures at 2× scale. The signed bundle contained the exact
OFL notice and only App Sandbox.

Linux `make check` and arm64 macOS 27.2.1 `make verify` passed with Rust 1.88,
Swift 6.4.2, all 175 Rust tests, debug and optimized shell and reader tests,
plist lint, signature validation and direct framework checks. Checks include
pixel replay at 1× after 2×, viewport ownership after reader destruction,
zoom and selected-tab state. Physical display switching, broader font scripts,
interactive VoiceOver, public pages and distribution remain unverified.

## Styled fixture

**2026-12-21 · Revision 0.7 · R05–R09, N1 · Portable integration**

The previous main checkpoint `5bf6bcf` passed all 131 Rust tests and the
full Mac suite on arm64 macOS 27.2.1 after the Mac reconnected. The next
fixture initially stayed on the home page. The reader now prepares linked,
embedded and inline styles and typed in-memory assets for The color of a pixel.
Each document retains its decoded images and computed values. This costs
memory but avoids redecoding on resize. Unsupported resources stay local.

Linux Rust 1.88 `make check` passed 132 tests. The styled scene at 320, 1024
and 320 CSS px matched fresh renders. Three image dimensions, a missing
image, suppressed text, CSS colors, address rejection and history passed.
The native host does not yet understand image commands. Keep this fixture
off the home page until the Rust painter and native bridge are connected.

## Image placement

**2026-12-21 · Revision 0.6d · R07–R08 · Partial R4**

Resolve each image from its document handle. Keeping just an index in the
scene avoids copying pixel buffers on reflow but requires the presenter to
hold the matching store. Images break between neighboring fragments and
share reverse hit tests with text. The first geometry test had no image
binding. After wiring, `make check` passed 108 Rust tests on Linux 1.88,
including reflow from alternate text to percentage, height-only and intrinsic
sizes at both reference widths. Browser resource lookup and native drawing
are the next integration step.

## Styled flow

**2026-12-21 · Revision 0.6c · R06–R09 · Partial R4**

The [formatter](../crates/engine/src/styled.rs) turns the R3 style map into
block backgrounds, borders and lines. An explicit stack avoids nesting layout
calls. Closing a block rotates its decoration before the child paint items.
This costs extra moves for deeply nested colored blocks but avoids a second
tree. Mixed-sign sibling margins, fixed height and inline wrapping have
independent geometry tests. Two regressions caught an empty keyboard target
and a line that fit only when measured in separate pieces. Final visibility
now determines link indices and candidate widths use the joined text.

Linux x86_64 Rust 1.88, locked `make check` passed 84 tests including six
style-to-scene checks and reference widths of 320 and 1024. The formatter
is separate from the baseline reader until a styled page is connected.
Inline edge decoration, baseline alignment across different font sizes,
images and native pixel comparisons are still open.

## Image decoding

**2026-12-21 · Revision 0.5-images.1 · M3 R07 and S03 · Decoder slice verified**

Added the document-local image store, noninterlaced 8-bit PNG, zlib framing,
DEFLATE, all five row filters and the two original calibration patterns.
The first build tried png and zune-jpeg. The owner's decision to implement
the decoder from scratch led to removing both before commit. The image module
forbids unsafe Rust, uses only the standard library.
Cargo manifests and lockfile are unchanged. [ADR 010](decisions/010-image-decoding.md)
records the scope and review cost.

The axis cap prevents very thin images from forcing large row buffers.
Matching the node ceiling bounds per-image metadata for tiny frames. An
append-only store avoids eviction and index reuse, at the cost of retaining
each successful decode until document teardown. Reject unsupported inputs
locally. Straight alpha preserves RGB values at zero opacity for exact tests.

On Linux x86_64 with Rust 1.88.0, all 17 [image tests](verification.md#m3-image-decoding)
passed in the locked engine crate and in an optimized standalone rustc build.
All four fixture checksums passed. Engine rustfmt and strict all-target
Clippy passed. Exact PNG pixels, corrupt streams, bounded expansion and
failure recovery passed. Budget tests use arithmetic and seeded occupancy.

A separate optimized rustc harness checked 80 synthetic images against
their original RGBA samples. All matched. Python's zlib encoder produced
two groups of ten compression levels per grayscale, grayscale-alpha, RGB
and RGBA input, with a flush after row 20. Four 4096 × 2048 grayscale
images filled a real 128 MiB store. A fifth 1 × 1 image returned the document
limit error, and every earlier pixel remained opaque black. This checks
retained pixels only. Peak process memory was not measured.

JPEG decoding, layout, alternative text, compositing, cancellation across
navigation and native Mac checks remain separate work. R4, S3 and M3 stay
open. No network, script or distribution gate changed.

## M3 fixture styles

### Box and color values

**2026-12-21 · 0.5-css.3 · R05 and R06 styles · R3 verified on synthetic
fixtures** — The computed map includes dimensions, margins, padding, border
widths and colors. Side shorthands parse as a unit before applying each side
so malformed inputs cannot partially erase valid declarations. Separate border
style metadata preserves solid style even at zero width. Layout receives
numeric widths and a shared color. Resolving percentages here would require
geometry, so the map retains CSS percentages.

Linux x86_64, Rust 1.88.0, unchanged lock. The [R3 command](verification.md#m3-style-reproduction)
passed 25 tests in this revision, including the independent cascade, relative
units, side precedence, missing links and inheritance after a 240-element
subtree. A regression test exposed a comment joining an identifier to a
parenthesis. Function recognition now requires adjacency. Engine formatting,
strict all-target Clippy, local Markdown links and staged whitespace passed.
No external CSS libraries, live loads, native tests, layout checks, or public
input budget review. R4–R6 and integration remain separate work.

### Computed typography

**2026-12-21 · 0.5-css.2 · R05–R06, R3 partial** — The fixture pass resolves
font, line height, whitespace and underline, including heading, link and code
defaults. The same Font type keeps host measurement compatible with M1. The
fixture defaults override its 18 px size. A depth-bounded multiplier stack
preserves unitless inheritance without exposing that metadata to layout.
Length and percentage line heights instead inherit their computed pixels.
Relative products saturate on overflow to avoid nonfinite inherited values.
Two font faces and booleans approximate full font matching and decoration.

Linux x86_64, Rust 1.88.0, unchanged lock, synthetic cases in this revision.
All 15 tests passed with `cargo test --locked -p engine css:: --lib`. Engine
format and strict Clippy checks passed. No native, metrics or geometry checks.
Next, compute dimensions, margin, padding and borders.

### Fixture cascade

**2026-12-21 · 0.5-css.1 · R05, R3 partial** — The independent Rust pass
applies display and colors across embedded, linked and inline rules. See
[ADR 009](decisions/009-styles.md). A stable sort and two importance passes keep
ties in source order at the cost of sorting per element. Iterative child chains
can retry a higher ancestor without recursive backtracking. Opaque nested CSS
blocks avoid splitting on quoted or nested delimiters. Unsupported selector
lists are rejected intact. Metadata stays hidden under author overrides.

Linux x86_64, Rust 1.88.0, unchanged lock, synthetic cases in this revision.
A nested at-rule initially swallowed the following declaration. Recovery now
resumes after its block. All 10 tests passed with
`cargo test --locked -p engine css:: --lib`, plus `cargo fmt -p engine -- --check`
and `cargo clippy --locked -p engine --all-targets -- -D warnings`. No native
or layout checks. Next, resolve typography, relative units and box properties.

## First GIF frame

**2026-12-21 · Revision 0.6-gif.1 · M3 R07, S03 · Partial R4 and S3**

The [GIF decoder](../crates/engine/src/image/gif.rs) produces straight RGBA8
for the first image. Uncovered pixels stay transparent so an offset frame
reveals the document background. This ignores the logical screen's background
color. The decoder checks the trailer or next block marker after image data
and leaves later frames unvalidated. Plain text consumes graphic control
without drawing text. No animation, frame disposal or timing.

Following [ADR 013](decisions/013-one-engine.md), the decoder uses only safe
Rust and the standard library. It reads borrowed sub-blocks and writes directly
into the checked screen buffer. Tracking interlace passes and bit positions
across blocks costs more state than joining the input and sorting rows but
avoids both extra buffers. A fixed 16 KiB of LZW arrays bounds working storage
even for long phrases. A frozen full table permits delayed clears. Rejecting
incomplete data instead of displaying partial output excludes some damaged GIFs.

On Linux x86_64 with Rust 1.88.0, nine initial tests failed against a stub.
With temporary image-store wiring, all 11 [GIF tests](verification.md#gif-calibration)
passed, as did strict Clippy for the engine library and tests, engine formatting,
the single-engine guard and all three fixture hashes. Two local experiments
provided additional checks without adding dependencies.

- Pillow 10.2.0 read the hand-packed calibration pixels as expected. Exact RGBA
  matched for 72/72 synthetic Pillow GIFs, from 1×1 to 512×512 with two, 16 or
  256 indices, interlace on and off, and optional transparent black.
- Each possible single-byte substitution of the 52-byte fixture completed
  without a panic. All 5,478 successes had the declared buffer length. After
  each of 7,782 errors the original fixture decoded into slot zero. This
  exercised recovery without classifying every mutation for conformance.

The production image store now dispatches both recognized GIF signatures.
All 95 workspace tests passed under `make check` on Linux, including the
11 GIF cases. A truncated recognized header returns a malformed-data error.
Placement, cancellation and native presentation remain separate checks.

## Baseline JPEG

**2026-12-21 · Revision 0.6-jpeg.1 · M3 · R07, S03 · Partial R4 and S3**

The [decoder](../crates/engine/src/image/jpeg.rs) handles one baseline
grayscale or YCbCr scan, including subsampling and restart intervals.
[ADR 015](decisions/015-baseline-jpeg.md) records the storage, rounding
and compatibility choices. Hand-coded scans isolate individual coefficient
and marker cases without adding encoded fixtures for every variation.

On Linux x86_64, Rust 1.88.0, the first eight cases failed with an unsupported
stub. The initial implementation disagreed with Pillow 10.2.0 at row 19
of the 90×60 fixture. Independent evaluation of the vertical Cr coefficients
gave 81.48575, rounding to 81. The exact test uses RGB (28, 119, 138) there
and matches Pillow on every other row. No pixel tolerance was introduced.

Using temporary copies of the image store interface and `pattern.jpg`
(SHA-256 `676349703cd29c03e15e7dc7c0eece237ddc3a047613f1421c7bae4b2a75c620`),
all 11 [component tests](verification.md#baseline-jpeg-component-r4-and-s3)
passed in debug and release with locked offline Cargo. Targeted rustfmt and
strict engine Clippy with tests passed. Separate local probes decoded 20
synthetic Pillow images across all four layouts, including optimized tables
and restarts. Flipping each fixture bit once with overflow checks enabled
gave 5,144 complete opaque frames and 4,912 errors with no stored frame.
The probe checks containment only. Pixel accuracy on corrupted inputs remains untested.

Integrated the shared store and dispatch. The mixed-format regression first
reported unsupported for a truncated scan. After dispatch, all 107 tests passed
under `make check`, including precise slot and byte accounting. Navigation
cancellation, layout, peak memory and native checks remain open. No change
to network, scripting, privacy or distribution gates.

## Offline transport

### Response framing

**2026-12-21 · Revision 0.6-transport.3 · F01, F03, N01–N02, S03 · Partial N2, N3 and S3**

Added an incremental HTTP/1.1 GET decoder. It reports one complete boundary,
keeps HTTP error statuses and releases partial bytes on cancellation or error.
[ADR 016](decisions/016-resource-boundary.md#response-framing) records the
framing and storage tradeoffs. Headers retain separate occurrences in order
for future policy checks. Diagnostic formatting omits header and body contents.

Linux x86_64, Rust 1.88.0. Response tests first failed on missing exports.
All 23 tests passed with `cargo test --locked --offline -p resources` in debug
and with `--release`. Cases covered every split and premature EOF of short
valid examples, malformed fields and chunks, cancellation, excess data and
boundaries for 8 MiB payloads, 64 KiB metadata and 100 fields. Strict all-target
Clippy, formatting and single-engine guard passed. Both original site tests
passed in a temporary copy of `site.rs` built with `rustc --test` against
`resources::Url` and `url.document_key()`.

Integrated the resolver in the reader and removed the external URL dependency.
All 131 workspace tests passed under `make check` on Linux. Resolver and peer
verification, scheduling, decompression, response policy, TLS and broker
isolation remain open. Public loading stays disabled.

### Checked GET plans

**2026-12-21 · Revision 0.6-transport.2 · F01–F03, S03 · Partial N2 and S3**

Offline plans resolve style, image and redirect targets against the original
origin. A [separate pinning step](decisions/016-resource-boundary.md#request-plans)
captures the first acceptable endpoint only after the whole supplied set passes.
Only the pinned type emits bytes. Fixed request headers avoid credentials and
header injection at the cost of content negotiation and connection reuse.

Linux x86_64, Rust 1.88.0. Request tests first failed on missing exports. All
12 package tests passed with `cargo test --offline --locked -p resources`, as
did package formatting and strict all-target Clippy. Synthetic cases covered
mixed and changed answers, literal matching, five redirects and rejection of a
sixth, cross-origin denial and exact IPv6 and DNS wire bytes without fragments.
No DNS queries, sockets, TLS, Mac or full workspace run. Next, frame fragmented
HTTP responses and verify cancellation and size limits.

### Resource addresses

**2026-12-21 · Revision 0.6-transport.1 · F01–F02, B06, N03–N05, S03 · Partial N2 and S3**

Added the standalone `resources` workspace member. The canonical URL stores
its serialized form so history, fragment lookup and request targets can borrow
the same bytes. This costs an extra copy of the host but avoids rebuilding
keys. [ADR 016](decisions/016-resource-boundary.md) explains the strict subset
and tradeoffs. The reader migration followed during integration.

Linux x86_64, Rust 1.88.0. The URL suite first failed on missing exports.
All 7 synthetic tests passed with `cargo test --locked --offline -p resources`,
including empty query and fragment distinctions, authority refusals, DNS and
port bounds and the 8 KiB ceiling. Package formatting, strict all-target Clippy
and the single-engine guard passed. No native, full workspace or live checks.
Next, verify all supplied addresses, redirects and wire bytes offline.

## Offline fonts

### Font masks

**2026-12-21 · 0.6-fonts.3 · M3 · R07–R08, S03 · Partial R4–R5**

Added [whole-run masks](implementation.md) with fractional pen positions,
baseline offsets, quadratic subdivision, independent scan budgets and
cancellation between glyphs. [ADR 014](decisions/014-fonts.md) records the
sampling and work limits. The first space–A test expected an 8 px offset.
The fixture's −113 unit kern and 20 unit bearing give 6 px at 32 px.
Corrected the expectation. Visual review at 14, 18, 26, 32 and 46 px exposed
a trailing circumflex over q. Centering the mark's header bounds on the base
advance fixed the 32 px regression (x = 8 instead of 16) and avoided
decoding outlines during wrapping. Rechecked the result visually. Stacked
marks and anchor positioning remain approximate.

Linux x86_64, Rust 1.88. The [focused command](verification.md#reader-cases)
passed 27/27 in debug and release with offline locked dependencies. Strict
engine Clippy and formatting passed. Cases include a two-pixel arch with
independently counted samples, implied points, overlap, cancellation, visible
fallback, Latin-1 runs through 96 px and controlled budget failures. No new
dependencies. No native, workspace, reader integration, peak-memory or timing
claims. Next connect to layout and paint, ship the OFL notice with any bundle
that uses the face, then verify real reader geometry and pixels on macOS.

### Font outlines

**2026-12-21 · 0.6-fonts.2 · M3 · R07, S03 · Partial R4**

Decoded short and long loca tables, simple flags and deltas, compound
matrices, translations and point attachments. Recomputing control bounds
costs a point walk but prevents undersized header boxes from clipping ink.
A single point array keeps attachment indices local to each component.
Reject cycles, oversized transforms (absolute coordinates over 65,536
design units) and excess work across siblings. Skip instructions without
execution. Expose read-only contours to inspect point order and curve flags
independently of paint. The first Clippy run caught unused curve flags
before this inspection API and its test landed.

On Linux x86_64, Rust 1.88, the focused font command passed 15/15 and
strict engine Clippy passed. All 2,602 pinned glyphs decoded, including
empty records. Compared A, O, e and é control bounds with independent
header values. Synthetic tests covered false bounds, rotation, attachment,
truncation, cycles, repeated flags and budget failures. Next rasterize the
verified outlines. No native checks or pixel claims in this slice.

### Font metrics

**2026-12-21 · 0.6-fonts.1 · M3 · R07, S03–S04 · Partial R4**

Pinned Liberation Serif Regular 2.1.5 and its license. The Rust sfnt reader
supports Unicode cmap 4 and 12, short and long horizontal metrics and legacy
pair kerning. [ADR 014](decisions/014-fonts.md) explains the shared pen and
one-face fallback. A bounded binary search keeps lookups small at the cost
of requiring ordered groups. Mark positioning outside Latin-1 is approximate.

On Linux x86_64, Rust 1.88, the initial tests lacked the face API. After
implementation, `cargo test --offline --locked -p engine --lib font::` passed
7/7 including AV at 2694/128 px, source clusters and malformed offsets. Strict
engine Clippy and all four manifest hashes passed. Next verify outline bounds
before painting. No native, packaging, workspace or integration checks here.

## M2 native shell

Integrated the per-tab drafts and navigation with the in-repository resolver.
The first combined native build reused a Swift module cache through a different
path. Swift 6.4.2 reported duplicate modules and crashed. A fresh build directory
passed both the reader and shell checks on arm64 macOS 27.2.1. The full Linux
workspace passed 159 tests after the preceding font integration. Native image
presentation is still pending.

### Reader text interaction

Integration on arm64 macOS 27.2.1 with the Rust font bridge first failed a
drag immediately after scrolling. Prefix widths were bound to the preceding
frame. Refreshing the text projection on each event preserves the selected
range on scroll and uses the current generation. This adds a bounded copy of
fixture text. The reader, shell, text and shortcut checks then passed with
`make native-test`. The post-scroll drag stays in the regression suite.

**2026-12-21 · Revision 0.6-shell.3 · B01–B05, B07, P01 · Partial B1 and P1**

Find, drag selection, copy and ordered accessibility elements use a shared
projection of the painted fixture runs. This keeps AppKit ranges aligned with
Rust bounds without another layout pass. The projection approximates whitespace
between lines and discards selection on reflow. A wrapped link has one action.
Detaching a tab retires the old accessibility tree. A drag consumes its click.
Any fragment visit makes a tab ineligible for reopen, even after branching,
because a retained reader can still have fragment entries in its history.

Offscreen tests reproduced a missed ⇧⌘T, hidden forward fragments surviving
close, stale selection after Home and reload leaving focus on a hidden field. Matching AppKit's
uppercase key equivalents, tracking fragment visits, clearing same-address
selections and returning focus before hiding the editor corrected them. An offscreen key window exercises actual menu
dispatch without activating the desktop. The synthetic checks also cover ⌘N,
⇧⌘N, ⌘T/W, tab switching, ⌘L, zoom, ⌘A, ⌘F/G, ⇧⌘G, Esc, find misses, a
separate pasteboard, link click versus drag, labels and stale actions.

On arm64 macOS 27.2.1, Swift 6.4.2 and Rust 1.88, `make native-test` and
the Swift `-O` self-test linked to the debug library passed using the
`5bf6bcf` integration copy. A temporary prefix-width helper outside the
repository used that revision's metrics. The committed shell calls
`ReaderSnapshot.Run.width(ofPrefix:)` supplied by the Rust font integration.
The single-engine guard and fixture checksums passed. Recheck with the final
Rust bridge. VoiceOver, physical displays, desktop clipboard, post-restart
inspection and the remaining workflow and isolation cases are still open.


### Address editing

**2026-12-21 · Revision 0.6-shell.2 · B01–B04, B07, N03 · Partial B1 and B2**

⌘L resumes the tab's draft. Esc discards it. Losing focus shows the committed
URL to avoid mistaking unfinished input for page identity. Only Return sends
text through `ReaderPage.open` to Rust, avoiding a second URL policy in Swift.
Native editing supports selection, copy and paste. No provider, suggestions,
remote loads or persisted drafts. Fixture loads complete synchronously, so
there is no provisional load to stop.

Checked the Swift changes in a temporary copy of integration revision `5bf6bcf`
on arm64 macOS 27.2.1 with Swift 6.4.2 and Rust 1.88. This branch alone lacks
that revision's Rust resolver bridge. Tests exposed a draft being overwritten
during focus transfer and the field editor restoring the old URL before its
Return action. Restoring drafts after focus and distinguishing Return from
blur corrected both. `make native-test` passed including overflow, labels,
focus, draft suspension, Esc, Return, successful navigation and local HTTPS
denial with forward history intact. Clipboard and live menu dispatch remain
manual. Next verify page find and accessible document actions.

### Fixture windows and tabs

**2026-12-21 · Revision 0.6-shell.1 · B01–B05, P01 · Partial B1 and P1**

Normal and visibly private windows own independent Rust readers. Only the selected
view is attached, so inactive readers keep state without participating in input
or resize. Native tab merging and restoration are disabled. Keeping one eligible
normal reader in memory preserves its history at the cost of one extra page.
A global stack would carry activity between windows. Closing a private tab
discards it immediately and closing a window clears all of its readers.

On arm64 macOS 27.2.1 with Swift 6.4.2 and Rust 1.88, the new checks first
failed to compile against the single reader. Then `make native-test` passed the
original fixtures, independent navigation, zoom, scroll, focus, tab switching,
reopen, private reader disposal and final window close. Reviewed the offscreen
capture. The Mac disconnected before rerunning the reopened title adjustment
and overflow assertion. The Swift syntax and single-engine checks passed on
Linux. Native shortcut dispatch, VoiceOver, display changes and post-restart
privacy inspection remain unverified. Next add local address entry and find.

## CPU compositing

**2026-12-21 · Revision 0.6-paint.1 · M3 R07–R09, S03–S04 · Partial R4, R5, N1 and S3**

[CPU paint](decisions/021-cpu-paint.md) replays fills, borders, images and
text with one CSS-to-device transform. Use opaque white with dark reader
text and blue links so pixels stay independent of system appearance.
Author colors take priority. A translucent background preserves focused
text contrast on white. An inset ring keeps focus visible on opaque images
at the cost of covering edge pixels. A font-relative underline with a
one-pixel minimum keeps the cue visible at low zoom without parsing another
font table. It may cross descenders.

The first test overestimated the top row of a 32 px A by one. The pinned
1352-unit height reaches the last sample in row 13. A separate regression
reproduced a two-row scroll jump as the baseline crossed zero. Ties now
snap toward positive infinity instead of away from zero. Per-run snapping
keeps fractional advances but does not support subpixel origin phases.

On Linux x86_64 Rust 1.88.0, using the font module and regular face from
`34d0e6e` locally, all 15 [paint tests](verification.md#m3-cpu-compositing)
passed in debug and release. Cached frames matched fresh output byte for
byte across scroll, focus, scale, resize, recolor and text edits. Cases
include the original reader at 0.5× through 6×, styled PNG placement,
transparent GIF, partial alpha, clip edges, all eight faces, cancelled
frames, cache eviction and frame limit arithmetic. Engine formatting,
strict locked all-target Clippy, single-engine guard and all 12 local
manifest checks passed. The shared OFL notice matches upstream after
whitespace cleanup. Staged whitespace and 20 new local links passed with
the font decision from the same test revision.

Integrate the font module before building this slice. Native presentation,
bundle license inspection, full workspace checks, generation rejection and
peak memory measurement remain open. No network, script or release change.

## Display list

**2026-12-21 · Revision 0.6b · R08 · Partial R4–R5**

Rust emits ordered text and fill items. Each carries document bounds, an
optional effective clip and a link identity. Storing bounds twice adds snapshot
bytes but keeps cursor, focus and reverse hit tests independent of text layout.
A regression covers clipping at the exact edge of a foreground non-link that
covers a link. The old run-only scene lacked this representation.
`make check` passed 36 tests on Linux Rust 1.88. The Mac debug native suite
passed after switching presentation to the list. Styled boxes, images and the
in-repository glyph rasterizer remain to be connected.

## Local address submission

**2026-12-21 · Revision 0.6a · B06–B09, N03–N05 · Partial B2**

The native view accepts local references through the same provisional history
path as links. A command prefix keeps input separate from control actions
without widening the C interface. The host rejects embedded NUL before C
conversion. A 4 KiB cap bounds normalization and excludes very long fragments.
The first regression reproduced ignored addresses. Afterward, `make check`
passed 35 tests on Linux with Rust 1.88 and `make native-test` passed on arm64
macOS 27.2.1, including a NUL-suffixed address followed by a valid read.
The editable chrome and multi-tab submission workflow remain separate work.

## Single engine

**2026-12-21 · Revision 0.6 · G1–G4, N03–N05, S01–S02**

The owner chose one in-repository engine. [ADR 013](decisions/013-one-engine.md)
records the full policy. The development app packages the Rust reader with a
new bundle identity, no network or file entitlements and no access to the old
profile. The previous live browsing shell and its checks were removed together.
Its results cannot qualify the new M2. The [original progress log](https://github.com/ayan-goel/browser-engine/blob/ff739d5/docs/progress.md)
preserves the earlier attempts, limitations and decisions.

The new source guard detected the previous host and entitlements before removal.
Afterward, `make check` passed on Linux x86_64 and `make verify` passed on
arm64 macOS 27.2.1 with Rust 1.88 and Swift 6.4.2. Both original checksums and
34 Rust tests passed. Debug and optimized reader checks, strict signature
validation and plist lint passed. The bundle links no external browser framework.
Inspection showed only App Sandbox. The signed app itself has not had an
interactive desktop run at this revision.

Next, build the shell on Rust documents and verify style resolution, image
decoding, font parsing and flow independently. Public access, scripting and
distribution remain disabled.

## Reader zoom

**2026-12-21 · Revision 0.5a · B05, R08–R09 · Partial R5**

Standalone reader zoom now reflows at the CSS viewport width. Integer zoom
steps avoid drift. Keeping history offsets in CSS pixels simplifies reflow,
at the cost of transforming viewport input, cursor rectangles and scrolling.
Display scaling remains independent. The focused Rust test first failed on
unchanged geometry. After implementation, `make check` passed 34 tests on
Linux Rust 1.88.0 and `make native-test` passed on arm64 macOS 27.2.1,
including a zoomed link click after scrolling and reset to original geometry.
Physical display switching and pixel comparisons remain open.

## Restart baseline

**2026-12-21 · Revision 0.5 · Planned** — G1–G4, M2–M6.

The owner resumed implementation. The [original plan](https://github.com/ayan-goel/browser-engine/blob/38179f4/SPEC.md#implementation-plan)
separates portable reader checks from native host verification. This lets R3 and
image decoding proceed without treating an unfinished native workflow as a
reader dependency. Integration still needs a logged-in Mac.

Fresh main at `ff739d5` contains the referenced sources and fixtures. Both
SHA-256 checks passed, local documentation links and anchors resolved and
`make check` passed on Linux x86_64 with Rust 1.88.0 (9 browser and 23 engine
tests, locked dependencies). No native checks rerun in this baseline.
Next, exercise M2 recovery and develop M3 against deterministic local inputs.

## Offline reader

**2026-12-21 · Revision 0.2 · R1 and R2 passed** on the development Mac.

### Toolchain and local navigation

Rust 1.88 and Swift 6.4.2 are installed on arm64 macOS 27.2.1. Cargo resolved
the lock offline. Swift type-checked AppKit and the bridge header. Four focused
Rust tests passed for exact fixture lookup, relative links, fragment identity,
Back/Forward, denied navigation and branch replacement. URL parsing uses the
url crate instead of path concatenation. Keeping history changes provisional
until the page is ready prevents a broken link from losing the forward stack.

### R1 and R2

The two original documents in `tests/fixtures/` have verified checksums. Byte,
irregular and whole input agree on tokens, tree, visible runs and links. The
immutable arena rejects foreign handles. Tests caught decoded-size expansion
after NUL replacement, run-width differences from kerning, a wrap crossing an
inline style boundary and an error disappearing when the banner caused a resize.
Each has a regression test. `make check` passed formatting, strict Clippy and
32 tests (23 engine and 9 browser). The reader links AppKit directly.

[ADR 007](https://github.com/ayan-goel/browser-engine/blob/ff739d5/docs/decisions/007-reader.md) covers the static bridge. Incremental UTF-8
decoding feeds a bounded normalized buffer before tree building. The parser
implements a subset of named references and error recovery. No progressive
paint, DOM mutation, full HTML5 correction, CSS or public pages. Layout wraps
at ASCII whitespace. Preformatted and unbreakable text can clip.

### Native checks

Debug and optimized AppKit self-tests passed scroll, reflow, keyboard and mouse
activation, fragment targeting, history, recovery and raster checks. Inspecting
the first capture exposed page drawing over the toolbar, then an oversized Back
button. Clipping to the viewport, an opaque toolbar background and fixed control
widths corrected both. Composited pixel and sizing tests now guard the result.
Verified the final release capture visually. No tests on other macOS versions.
