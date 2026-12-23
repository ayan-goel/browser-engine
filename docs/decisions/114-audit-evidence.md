# 114 · From locked archives to compiler inputs

**Offline evidence · 2026-12-22 · M4 · A03, F03, S04 · Public use blocked**

[ADR 102](102-trial-review.md#dependency-review) recorded a one-time
unpacked comparison. [ADR 105](105-audit-scope.md#candidate-sources)
pinned the inventory and compared selected sources with upstream. Cargo
reads the unpacked directory. An intact archive alone cannot establish
what a compiler reads, and a complete package includes files for other
targets. Keep two separate checks in the [replay](../verification/network.md#audit-coverage).

## Package equality

Take source roots from Cargo metadata after locked offline resolution.
Match each archive against both the lock and the reviewed inventory before
reading members from those same bytes. Require unique regular files under
the exact package prefix. Compare every file byte and the full implied
directory tree, including build scripts, headers, assembly, original
and normalized manifests, tests and data. Cargo 1.88's root `.cargo-ok`
with bytes `{"v":1}` is the only local addition. Reject even an empty
extra directory. In particular, ring's build script checks for `.git`
when selecting pregenerated sources. Reject symlinks and multiply linked
files in the unpacked tree. Checking only Rust files would miss these choices.

Assume trusted tools, configuration, registry parents, workspace, lock and
reviewed rows, and a quiescent cache. Cargo may populate the cache from
archives during resolution. This checks the resulting tree, with no
forensic claim about prior contents, ownership, permissions, timestamps,
concurrent writers or later builds. A new packaging layout or Cargo marker
requires review. No extraction by the checker, network lookup or cache
repair step. Keep local paths and unexpected names out of reports.

## Compiler observations

At `36e6072` on x86_64-unknown-linux-gnu the installed rustc 1.88.0
(`6b00bc3880198600130e1cf62b8f8a93494488cc`, LLVM 20.1.5), Cargo 1.88.0
(`873a0649350c486caf67be772828a4f36bb4734c`) and GCC 13.3.0
(x86_64-linux-gnu, Ubuntu 13.3.0-6ubuntu2~24.04.2) built the broker
and embedded isolator libraries separately in the dev profile. The
[guest recipe](../../tests/build-renderer.sh) uses release Rust for
wasm32-unknown-unknown with the existing 192 MiB maximum. No example,
socket executable, Swift, Mac SDK or signing. The replay runs Cargo build
scripts on trusted local inputs. It executes neither browser nor guest.

| Evidence | Distinct inputs |
| --- | --- |
| [Unpacked packages](../../tests/audit-scope/sources.py) | 1,642 files across 20 archives, excluding 20 Cargo markers |
| rustc dependency files for registry crates and six build scripts | 677 packaged paths across all 20 crates, including 640 Rust files, 34 DER inputs, two cc detection sources and a README |
| GCC `-MMD` for ring | 54 packaged paths across 30 objects, including 16 C, 14 assembly, 22 headers and two inline files |
| Generated files | Four Wasmi IR files reported by rustc and a separate cc flag check in ring's output directory |

[Compiler dependency records](../../tests/audit-scope/inputs.py) expose
Linux selections that Cargo feature lists alone leave ambiguous.
The [baseline](../../tests/audit-scope/linux.txt) hashes sorted distinct
UTF-8 paths with one LF each, starting at the package-version directory.
Require membership in the checked tree before hashing. Hash generated
Wasmi IR **contents** separately. Its packaged generator uses the SIMD
feature when choosing instructions. Check cc's fixed probe bytes and
dependency rule separately from the native objects. Requalification costs
a clean build and may be necessary even for a compiler change.

The Linux assembly consists of 12 pregenerated ELF files and two Fiat
sources. The 16 C files include ring's separate constant-time test
translation unit. Compilation alone establishes no execution or retention
in a linked image. For aarch64-apple-darwin, rustc reports little-endian
macOS. Reading ring 0.17.14's packaged `build.rs` implies 11 common C
files plus `p256-nistz.c`, the separate C test and 11 pregenerated
`ios64` assembly files under ordinary packaged settings. The archive
comparison includes them all. This Linux run never compiled that target.
[ADR 139](139-apple-inputs.md) tests that prediction separately on
Apple Silicon and records release objects and the remapped guest.

Dependency files omit system headers with `-MMD`, arbitrary build script
reads, tool binaries, the sysroot and effective flags. The path hashes
exclude workspace units, object bytes, ordering and multiplicity. They
cannot establish a reproducible binary or bind a signed image to a source
tree. Repeat on a supported toolchain and the actual target with recorded
flags, object identities, guest and signed slices as [ADR 105](105-audit-scope.md#signed-build-and-closure)
requires. No change to ongoing support, isolation or launch requirements.

## What the reports cover

The [three published reports](105-audit-scope.md#original-reports) remain
historical evidence. Cure53 names ring and the original webpki without
a baseline for either. It cannot identify ring 0.17.14's dirty package,
the rustls-webpki 0.103.17 fork or this project's TLS state machine.
SRLabs names Wasmi 0.31.0. Runtime Verification identifies 0.36.0 and
describes later fixes and fuzzing. Neither identifies Wasmi 2.0.6 or
the embedded wrapper and guest. Matching sources supplies inputs for a
reviewer. It establishes no additional independent review coverage.
