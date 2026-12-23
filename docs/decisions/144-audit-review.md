# 144 · Dependency self-audit for the personal browser

**2026-12-22 · M4 · A03, F03, S04 · Partial offline evidence**

At `f03f7528581be7a7bed8c249290982fe5ae614c6` use the
[locked inventory](../../tests/audit-scope/reviewed.txt) and
[Apple release observations](139-apple-inputs.md#combined-renderer-replay).
The lock and crates match `fb22b50`. The [signed record](140-signed-evidence.md#combined-build-at-fb22b50)
covers that earlier fixture build only. This self-audit covers the changed
inputs and the specific integration checks below. Historical third-party
reviews provide context only.

The [later Apple replay](139-apple-inputs.md#combined-renderer-replay)
at `15882cb` changed only the guest row. Rechecking the comparison with
the complete new record reproduced the same source delta report. Its
scope still excludes the new workspace code.

## Additional published evidence

Two downstream projects publish named cargo-vet assessments.
[Safe-to-deploy](https://github.com/mozilla/cargo-vet/blob/540fa98fcd22e9a4b5af77fc8be75ddaa4408145/src/criteria/safe-to-deploy.txt)
requires reasoning about unsafe blocks and powerful imports. It explicitly
allows less than a full logic review. A delta concerns the change between
two releases. Neither record specifies our target, feature set, archive
hashes, signed files or integration.

- [Mozilla, Alex Franchuk](https://github.com/mozilla/cargo-vet/blob/540fa98fcd22e9a4b5af77fc8be75ddaa4408145/supply-chain/audits.toml#L231-L235)
  assessed **ring 0.17.11 → 0.17.14**, mentioning generated code, naming
  changes and assembly calls. This reaches our version. The file supplies
  no full ring baseline. The separate [publisher trust](https://github.com/mozilla/cargo-vet/blob/540fa98fcd22e9a4b5af77fc8be75ddaa4408145/supply-chain/audits.toml#L695-L699)
  entry supplies no review of those bytes.
- [Bytecode Alliance, Wasmtime](https://github.com/bytecodealliance/wasmtime/blob/02fda6edc6f58d9fbaeebe7f5711824af3da7781/supply-chain/audits.toml#L4777-L4809)
  records Pat Hickey's **rustls-webpki** 0.100.1 and delta to 0.101.4.
  Alex Crichton's separate 0.103.10 → .12 → .13 → .15 → .16 sequence
  has no connecting review there and ends before **0.103.17**.
  The same file's [Wasmi 0.20.0](https://github.com/bytecodealliance/wasmtime/blob/02fda6edc6f58d9fbaeebe7f5711824af3da7781/supply-chain/audits.toml#L5960-L5973)
  is explicitly an author's own safe-to-run assessment. Downstream
  publication does not make that entry independent.

Retain these third-party delta statements as limited evidence. Do not
import trust settings, infer a baseline from the unversioned Cure53
scope or treat a library maintainer's release notes as an external
audit. [ADR 105](105-audit-scope.md#original-reports) pins Runtime
Verification's Wasmi starting revision. Its later fix checks and fuzzing
do not identify a later full source baseline.

## Exact path comparison

The [offline replay](../verification/network.md#review-deltas) compares
raw file bytes at the same relative path. Count a move as removal and
addition. The cost is overstating churn after reorganizations. This
avoids silently assigning a review to similar code. Counts are neither
executed paths nor percentages audited.

| Input | Equal | Changed | Added | Removed |
| --- | --- | --- | --- | --- |
| ring 0.17.11 → 0.17.14, whole packages | 289 | 81 | 21 | 7 |
| Of those, Apple object source paths | 24 | 0 | 0 | 0 |
| rustls-webpki 0.103.16 → 0.103.17, whole packages | 26 | 10 | 1 | 0 |
| Wasmi 0.36.0 → 2.0.6, wasmi | 1 | 48 | 62 | 218 |
| Same, core | 1 | 4 | 23 | 3 |
| Same, collections | 0 | 11 | 4 | 1 |
| Same, ir | 0 | 0 | 25 | 0 |

For Wasmi, map the four current packages to `crates/{wasmi,core,collections,ir}`
at the review commit. Compare `src/`, `build/` and `build.rs`, including tests
under those paths. Exclude manifests, standalone suites and generated outputs.
Only `wasmi/src/foreach_tuple.rs` and `core/src/hint.rs` match. The
historical tree has no `crates/ir`. The new package contributes ten
source files and fifteen build inputs. Keep its four generated outputs
in [the compiler record](../../tests/audit-scope/apple.txt) separately.

### Linux test inputs

In [both test profiles](../verification/network.md#review-deltas) on
x86-64, rustc reported the following distinct package paths for the six
libraries. The same seven webpki source changes all appear in the compiler
inputs. Wasmi included `dispatch/backend/loop.rs` alone of the two backends.
The four generated IR digests matched the Apple record. These are test
graphs with dev dependencies. Path membership establishes neither code
execution nor Apple linkage.

| Library | Equal | Changed | Added |
| --- | --- | --- | --- |
| ring | 91 | 41 | 15 |
| rustls-webpki | 22 | 6 | 1 |
| wasmi | 1 | 46 | 55 |
| wasmi_core | 1 | 4 | 20 |
| wasmi_collections | 0 | 9 | 4 |
| wasmi_ir | 0 | 0 | 10 |

## Integration risks and controls

### ring and the record layer

All 13 C and 11 assembly sources named in the Apple record match the
older package. Identical translation units on disk can still produce
different objects. The build script, generated `prefix_symbols.h` and
`prefix_symbols_asm.h`, Rust bindings and P-256 call sites changed.
`src/aead/aes_gcm/aarch64.rs` is new. No earlier objects were compared.
Recheck preprocessing, target flags, library selection and the linked
broker after changes. The Apple library replay cannot establish what
the signed example or a future production broker actually calls.

- [ClientHello](../../crates/tls/src/hello.rs) generates a fresh ephemeral
  key and random field through SystemRandom. Either failure propagates
  before [begin](../../crates/tls/src/handshake.rs) returns bytes.
  No entropy fault was injected on Darwin.
- [Traffic](../../crates/tls/src/record.rs) owns a separate sequence per
  direction and key epoch. A retry after a failed operation could reuse
  state. The sequence advances before the ring call and refuses a 4,097th
  record. [Session](../../crates/tls/src/session.rs) takes both directions
  before a step and restores them only on success. [Application tests](../../crates/tls/tests/application.rs)
  exercise a repeated record, subsequent send refusal, the write ceiling
  and truncation. The [test peer](../../crates/tls/tests/support/mod.rs)
  also uses ring. Interoperability cannot independently validate the
  underlying implementation.

### webpki and the caller

The last delta leaves seven source paths and four metadata files.
[cert.rs](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/cert.rs#L301-L308)
recognizes and unwraps an SCT extension during certificate parsing, even
without a timestamp query. Include `x509.rs`, `sct.rs`, `end_entity.rs`,
`lib.rs`, `trust_anchor.rs` and `verify_cert.rs` in parser regression
review. A timestamp or issuer key alone cannot establish transparency.

Of 16 changed paths under `crates/tls/src` since `258b29d` in ADR 105,
four affect the ordinary library. The remaining changes are test code.

- [Identity](../../crates/tls/src/certificate.rs) selects trust before
  processing the chain. [Admission](../../crates/tls/src/certificate/admission.rs)
  checks server usage and DNS name and supplies a [path veto](../../crates/tls/src/certificate/status.rs)
  over leaf and selected intermediates. Unused intermediates must not
  determine trust. The [alternate issuer test](../../crates/tls/src/certificate/status/alternate.rs)
  distinguishes a certificate exclusion from a shared-key exclusion.
- The [exclusion bytes](../../crates/tls/src/certificate/status/ccadb.bin)
  are a fixed snapshot. A miss cannot establish current status. On public hops with
  no lists, a successful path and name check still ends in refusal. Even
  [complete synthetic lists](../../crates/tls/src/certificate/status/crls/admission.rs)
  end in missing transparency. Keep this distinction on every redirect.
  A public session still lacks both authenticated evidence sources.

### Wasmi and the host

The Apple flags list both `wasmi_use_tail_calls` and `portable-dispatch`.
The [dispatch selector](https://github.com/wasmi-labs/wasmi/blob/73043945031ca07ab283bcad9d0d45c0c01cb4c7/crates/wasmi/src/engine/executor/handler/dispatch/mod.rs#L1-L14)
chooses `backend/loop.rs` and excludes `backend/tail.rs` with this feature.
Inferring the backend from the build script alone would direct review
to the wrong implementation. Repeat dispatch, generated IR, fuel and trap
checks after any feature, compiler or translator change.

The [host](../../crates/isolator/src/lib.rs) parses a build-supplied module
before installing store limits. Fuel cannot bound that parsing or the
host's allocations. The input restriction matters even with no imports.
It rejects all imports before instantiation, installs the limiter and fuel
before start and creates a fresh store for each request. The 192 MiB limit
covers guest memory. A reply copy and interpreter overhead still need
separate process accounting. The [host tests](../../crates/isolator/src/tests.rs)
cover malformed modules, an unused import and invalid output ranges.
They establish neither target peak memory nor OS isolation.

Keep the [trial and launch checks](../gates.md#before-adding-network-privilege)
open. Record remaining target evidence and repeat this self-audit after
changes. No external engagement, new privileges, public loads, scripting
or distribution authorized here.
