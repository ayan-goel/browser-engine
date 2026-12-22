# Isolation and image costs · 2026-12-22

## Interpreted image admission

**2026-12-22 · Revision 0.30-image-admission.1 · M4 · A03, R07, S03 · Partial S3**

The wasm32 v2 raster now asks the engine for validated output pixels and
expansion counts during the existing parse. [ADR 068](../decisions/068-image-admission.md)
keeps sparse GIFs eligible and counts padded JPEG blocks and PNG filter
bytes. A blanket reduction of decoder dimensions would break the mixed
store control. A guest refusal now uses ordinary missing-image layout.
The native path, 500 million fuel, 192 MiB guest memory and public gates
are unchanged.

At `8345fc9` the new Linux host tests reproduced three traps and the
third alias still painted. With admission, the [release checks](../verification/image-costs.md#native-wasmi-host)
passed on x86_64 Linux with Rust 1.88.0, Python 3.12.3 and zlib 1.3.
Engine image tests passed 41/41, protocol admission 3/3, native raster
process 5/5 and embedded Wasmi 2.0.6 host 6/6. The two filtered suites
excluded 118 and 3 unrelated cases respectively. None ignored.
Each 4000 × 4000 solid matched the missing-image control across all
44,928 RGBA bytes and all hit regions, including text, alt text, two
links and a later PNG. Native controls painted the solids. The mixed
128 MiB raster, exact-name reuse, aliases and late failure charges passed.
An initial 510 × 510 PNG cost 262,222 units, 78 above the estimate,
and correctly fell back. Use 500 × 500 for the positive control to leave
compression margin. The near-limit JPEG and GIF also painted.

Release guest SHA-256
`43b4f16ee61e704c2cee495cecf8449e005083a82bc99716ee5f5ec45b87d05b`.
The [standalone comparison](../verification/image-costs.md#fixed-interpreter-profile)
under Node 24.22.1 with `--wasm-jitless` checked every pixel of all three
solids outside Wasmi and matched 10/10 frames through Wasmi. Three pattern
checksums, scoped formatting, strict release Clippy for engine and protocol
libraries and tests, the embedded test and wasm32 module, the source guard,
validation of 96 documents and staged whitespace checks passed.

The estimate can reject valid images and cannot guarantee remaining fuel
for arbitrary streams or the rest of a page. No Mac, full workspace, signed
launcher, live traffic, mid-decode cancellation, timing or concurrent memory
checks. Verify those resource and recovery cases before public use.

## Image decoder costs

**2026-12-22 · Revision 0.28-image-review.1 · M4 · R07, A03, S03 · Partial S3**

[ADR 065](../decisions/065-image-costs.md) reviews the three decoders at
`fb96163`. The new [mixed test](../../crates/engine/src/image/tests.rs)
uses sparse GIF screens to reach the real store limit without large
encoded fixtures. JPEG and PNG share that budget. A truncated final
image and a one-pixel excess consumed no slots. Unlike a seeded counter,
this requires 128 MiB of live pixels. No retained-byte discrepancy found.
Keep temporary storage visible separately and preserve existing limits.

On Linux x86_64 with Rust 1.88.0, the optimized standalone wasm32 image
suite returned zero (40 tests). The three pattern hashes, targeted
rustfmt and strict wasm32 engine Clippy with tests passed. All 93
documents validated. A separate standalone run also checked every pixel
of three 4000 × 4000 solid images. All matched. Python and zlib 1.3
generated these locally using the [reproduction](../verification/image-costs.md).

The release renderer SHA-256 was
`e517a8983ea5fc384ab6065e013cd8ebe99f9a308e14ae832f61fcfdd7008eef`.
Node 24.22.1 with `--wasm-jitless` ran the wasm32 test host, which used
Wasmi 2.0.6 with the unchanged profile. Seven of ten v2 cases matched
all 400 RGBA bytes each, including the full store. The three full solid
images each exhausted fuel with no frame. The documented reproduction
matched these outcomes. Fresh small requests succeeded after each trap.
No native builds, signed launches, live traffic, timing, peak RSS,
mid-decode stop or integrated recovery checks. Verify those limits and
local failure handling before public input. All gates remain unchanged.

## Launcher access checks

**2026-12-22 · Revision 0.22 · M4 · A03, S01–S03 · Test only**

[Two positive controls](../decisions/049-launch-study.md#external-access-checks)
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

The [launcher](../decisions/049-launch-study.md#cross-tab-storage-control) leaves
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
