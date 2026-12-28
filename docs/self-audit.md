# Personal browsing self-audit

**2026-12-28 · Third pass for one static trial. Final identity and launch remain open.**

**2026-12-26 · Second pass over the code that changed since f03f752 · M4 remains blocked**
**2026-12-22 · First pass · Source f03f752**

Scope covers the dormant public broker and the isolated guest. Inputs
include untrusted URLs, DNS answers, peers, encoded documents and late
service replies. Protect local resources, origin identity, privacy, the
last committed frame and availability. The [acceptance criteria](gates.md#personal-self-audit)
apply to a specific build. This first pass covers source and offline
controls, with earlier target evidence identified separately.

## Static trial preparation review

**December 28 · Offline, personal Mac only.** See [ADR 307](decisions/307-preparation-review.md)
for the required build and review sequence. The latest product code
reviewed here is `5a683eb7`, tree `232e273b95fb504499e8ac84f4d3d79e12d8ad75`.
The additional restart cases change only the offline test entry and
driver. This review covers preparing one static candidate under
[ADR 301](decisions/301-trial-signing-consent.md). It does not accept
M4 or authorize an outbound request.

### Target and identity

Compared both signed offline records at `23dae68b` and `5a683eb7`.
The host changed to enforce [confirmed release](decisions/305-confirmed-release.md).
Both records had the same direct imports per role, tool versions, guest
and lock. Keep the individual executable hashes and CodeDirectory values
local. Each build seals new identifiers for pairing. Compare against
the matching build's own signed pins, never a different build's hashes.

| Input | Observation |
| --- | --- |
| Target | arm64 macOS 27.2.1, SDK 27.2, minimum 14.0, release |
| Compiler | Rust 1.88.0, Swift 6.4.2, Apple Clang 21.0.0 |
| Cargo.lock SHA-256 | `98737647067f0cdf1a868ad75494a489b33af6e716973fcbef6ccc624b56e3bc` |
| Raster guest | 4,489,038 bytes, SHA-256 `e3c01726c508d189691e9ef47eed94934315e003e5b6b0f5f70e9b4080d6f89d` |
| Direct system imports | Browser 25, Broker 11, Network 2, Launcher 11, Raster 2 |

The [dependency comparison](#december-28-offline-review) covers the
same lock and native inputs. Retain the [toolchain decision](decisions/251-rust.md),
the known OS update gap, the [accepted parent check](decisions/236-worker-contract.md)
and its early-wake limitation. These observations apply only here.
The guest has no host imports. The native wrappers are trusted code
and can share their container. The signed guest and test workers
cannot establish isolation of arbitrary native code.

### Reviewed paths

- **Address to peer.** The [trial scope](../crates/broker/src/live/trial.rs)
  admits only the exact document, and same-origin style and image roles.
  It checks every dispatch before [resolution](../crates/broker/src/live.rs).
  The Mac resolver uses absolute names and both address families.
  The [driver](../crates/broker/src/driver.rs) requires the checked numeric
  peer before any write and on each read. Private and mixed answers,
  changed peers and redirects outside policy refused offline. The
  resolver quiet interval cannot prove that a later answer will never
  arrive. The actual network and any local permission prompt remain
  unobserved until an approved attempt.
- **Trust to GET.** List and path digests, issuer scope, rollback floors,
  signed dates, name, CT and status passed on the previously checked
  certificate in the [saved replay](progress.md#ct-schema-identity-and-state-revisions).
  The [transport](../crates/transport/src/lib.rs) serializes the request
  only after the authenticated handshake. The page can change before
  use. Recheck at every hop. No GET response, remote content or live
  resolver result is assumed.
- **Response to display.** Keep the [header and metadata review](decisions/070-static-response-review.md)
  and [decoder limits](decisions/065-image-costs.md). The offline runs
  exercised 13 refusals with one request each, exact page limits and
  recovery, a late replacement, 40 overlapping stops, and the failed
  release. No replacement may draw after a negative cleanup result.
  The retained display can repaint only with its own receipt.
- **Authority and records.** Both XPC peers use the sealed identity and
  build. Review the [worker controls](progress.md#verified-worker-launch)
  separately from the instrumented six-denial probes. The real child
  without a grant could not resolve the reserved name. Both privacy modes
  left no live page in fixture records. The test host has separate
  entry code. Opening the final app to check this would itself spend
  the trial and requires the owner's separate approval.

### Packaging and launch

Read the [lock](../crates/platform-macos/LivePath/ready.py), activation,
broker, signing, inventory and opening scripts together. An empty
bundle fails the lock. With all flags and empty evidence, the Linux
child exited 1 before any network system call under strace.
Synthetic lock, inventory and inspection tests passed in both Python
modes. The real terminal confirmation was never attempted.

The separate build changes the signed namespace, toolbar label,
evidence in Network and the broker's client grant. Keep the host
and launcher sandbox-only and both children sandboxed with inheritance.
The broker's child inherits outbound authority. Require exact pins,
hardening, the guest and direct imports, a matching private record
and enough remaining time on the actual build. Repeat the offline
suite on that exact source first. Runtime denial tests on offline
siblings cannot establish runtime results on an unopened artifact.
Any discrepancy stops preparation. No distribution or script execution.

## Broker release review

At `23dae68b`, the [reference driver](../crates/platform-macos/Pages/Driver.swift)
checked both the wait and the result. The [trial app](../crates/platform-macos/LivePath/LiveHub.swift)
waited only for completion. A negative answer retired the broker but
still allowed a queued raster to run. In an offline signed window,
withholding confirmation changed the title and address. That violates
A03 and blocks preparation.

[The correction](decisions/305-confirmed-release.md) preserves the
result through every band of the same document. Review the client’s
single completion, the session's globally unique document numbers,
the off-main wait and the cancellation of old tickets together.
Require the [release regression](verification/shell.md#trial-app-checks)
and the complete signed checks before relying on this path.

## December 28 offline review

Reviewed `64df42b5` after [the exclusion update](decisions/303-ccadb-december.md).
The [full results](progress.md#offline-trial-review) cover offline builds
only. Trial preparation stopped at the CT reader.

- Both IANA tables, all 51 prefixes and representable neighbors matched.
  The 113 NSS server-auth delegators, four cutoffs, 112 website roots,
  applied constraint and digest of 109 retained anchors matched
  [ADR 102](decisions/102-trial-review.md#trust-inputs).
- The four CCADB decade exports contained 10,475 distinct certificates.
  Every recomputed DER hash matched. The 1990 and 2000 digests matched
  ADR 102. The 2010 export now hashes to
  `a05f43742c0b540e096b07f44c41d18ae7a9bc9858602d81b10d33bbbf540268`
  and 2020 to `7c085aab238258f53ddd85b66553b7b45b8da5a9e7a4dfb985918c0babe94ea3`.
  All three added denials had DER. The same 15 V5 gaps remain denied.
  No exact issuer-name path from the 11 dated-key certificates reached
  a retained anchor. That screen cannot establish coverage of unlisted
  issuers. Both historic leaf paths and both Bayerische sibling paths
  passed at their recorded times. All four upstream chain fixtures matched.
- RustSec `a2b2d223778c83426a56eee2f20ae3eb3127c50e` found 27 fixed
  entries and none open for 60 locked packages. For the 20 static target
  packages, all registry checksums matched and none was yanked.
  GitHub's global records and the ring, webpki and Wasmi project notices
  showed no outstanding affected range. Newer stable versions exist
  for cc, getrandom, spin and wasmparser. Keep the reviewed lock for
  this comparison. The [support limits](decisions/105-audit-scope.md#maintenance-and-advisory-gaps)
  and [Rust 1.88 decision](decisions/251-rust.md) still apply.
  The ring manifest and eleven regenerated arm64 assembly files matched.
- Linux passed 187 targeted TLS, DNS, broker and driver checks per
  profile. The ten release test executables made no network calls
  under strace. Clippy passed. The Mac ran macOS 27.2.1 with Rust
  1.88.0. The signed offline run checked the five arm64 roles and the
  embedded renderer. The 13 refusal cases made one request each
  against compiled replies. Stop and recovery checks passed offline.

The [saved list refusal](progress.md#offline-trial-review) led to a
[strict v5 replay](progress.md#ct-schema-identity-and-state-revisions).
The saved path and CT passed offline. The final trust-to-GET check remains open. The offline
host and diagnostic services cannot substitute for the unbuilt trial.
Keep the signed inventory, denial, stop and recovery checks on the
candidate open. No new network grant, public request or distribution.

## Second pass, 2026-12-26

The lead read the code that decides whether a page may load and starts its
workers, as it stood on top of `e62c6e5`: [certificate admission](../crates/tls/src/certificate/admission.rs),
the [trial evidence](../crates/tls/src/certificate/trial.rs), the
[revocation fields](../crates/tls/src/certificate/signed/crl.rs), the
[receipt checks](../crates/tls/src/certificate/transparency.rs) and their list
reader, the [network child](../crates/broker/src/live.rs), its
[lookup](../crates/broker/src/live/lookup/service.rs) and
[connection](../crates/broker/src/sockets/connect.rs), and the
[held launch](../crates/broker/src/ipc/launch.rs). One person wrote or directed
all of it, so this is a review, not independent assurance.

**No material finding.** Each failure path refuses the page. Three notes:

- A worker that sees its owner's pipe close has 20 ms to end cleanly. On a
  badly stalled machine it could report a failure instead, and the service then
  admits no more pages until the app restarts. It fails closed.
- A page that names more than 64 pictures was refused whole. That was safe and
  too strict. [ADR 255](decisions/255-beside-floats.md) now leaves out the surplus.
- The broker library still offers a path that trusts Mozilla's roots without
  revocation or receipts. Only in-memory test peers can drive it, and no
  program that ships holds sockets for it.

| Boundary | Now | Left before the load |
| --- | --- | --- |
| Authority | **Closed offline.** The parent [checks each held worker](decisions/236-worker-contract.md). The signed service [refused 78 malformed requests](verification/network.md#malformed-requests) and kept its records. | Repeat on the final build |
| Peer and redirect | **Closed offline.** Private answers, a changed peer and every bad redirect refused in the [signed app](verification/shell.md#trial-app-checks) with one request each. | The real resolver and address, on the day |
| Trust to GET | **Blocked by design.** No reviewed evidence is compiled in, so no public page can load. | The evidence and Ayan's go |
| Cancellation | **Closed offline.** Stop at 40 moments, caller loss and a worker suspended in paint. | Repeat on the final build |
| Document and renderer | **Closed offline.** Each limit [holds at its exact value](verification/shell.md#trial-app-checks) and one step past it, and the app recovers. | Repeat on the final build |
| Dependencies and target | **Partial.** No open advisory in 60 packages at RustSec `bc59f0e`, 2026-12-24. [Rust stays at 1.88.0](decisions/251-rust.md). | Advisories again on the day, the [final signed inventory](verification/shell.md#signed-network-build-inventory) |

## First pass, 2026-12-22

| Boundary | What the source enforces | Decision and next evidence |
| --- | --- | --- |
| Authority | [Entry](../crates/broker/src/live.rs) selects the public contract. [Claim](../crates/broker/src/sockets.rs) is once per process. The [source guard](../tests/network-child.sh) checks recipes, role dependencies and network grants. | **Open.** A single claim does not identify the parent. The [signed bundle](../tests/composition/verify.py) checks the Controlled fixture executable. The network executable is outside its scope. Require authenticated caller, atomic tool identity, descriptor provenance and bounded cleanup together on the intended path. |
| Peer and redirect | [Dispatch](../crates/broker/src/ipc/child.rs) repeats URL checks on the new ticket. [Driver](../crates/broker/src/driver.rs) compares the connected peer before the first write. The public driver samples wall time per dispatch and selects public trust before DNS. | **Partial.** Refusal before lookup at both clock edges and refusal on a second ticket passed. Recheck current address exclusions and prove the whole resolver, numeric pin and TLS identity path on the target before use. |
| Trust to GET | [Admission](../crates/tls/src/certificate/admission.rs) checks the selected webpki path and name. Missing lists fail. Even complete lists leave CT unresolved, since an ordinary build has no log set for the [SCT verifier](decisions/239-sct-verifier.md). The [trial route](decisions/240-trial-evidence.md) is empty and unbuilt. [Transport](../crates/transport/src/lib.rs) serializes the GET only after the handshake releases a session. | **Blocked.** No public proof can be constructed. A correct clock can still permit DNS, TCP and ClientHello in a separately launched network child. Keep the build and entitlement guards. Require fresh authenticated evidence for every hop before any success path. |
| Cancellation | [Exchange](../crates/broker/src/ipc/worker.rs) checks lease, Stop and deadline even after decoding. [Launch](../crates/broker/src/ipc/launch.rs) limits inherited descriptors and passes an empty environment. | **Partial.** Blocked transfers and expired leases must discard replies. Exclusive [terminal usage](decisions/134-broker-reap.md) measures the stopped child. Repeat with the bound production launch, concurrent pressure and caller loss. |
| Document and renderer | [Response review](decisions/070-static-response-review.md) records the header and metadata assumptions. The [host](../crates/isolator/src/lib.rs) rejects imports, caps memory at 192 MiB, checks output bounds before copying and meters guest execution. | **Open.** Module validation precedes the fuelled store. Count host work and copies separately. Recheck header policy, image costs, cancellation and late replies in the integrated signed path. A test-only partial paint proves progress, not production isolation. |
| Dependencies and target | The [source inventory](verification/network.md#audit-coverage) compares roles and unpacked bytes. [Apple inputs](decisions/139-apple-inputs.md) use remapped paths. The [signed record](decisions/140-signed-evidence.md) covers a different recipe and a synthetic service. | **Open.** Reconcile the exact toolchain, supported OS, advisory and license status, build scripts, native objects and actual signed slices. The two guest digests cannot substitute for one another. |

The [document and response review](decisions/153-audit-pipeline.md)
at `6b17fe6` and its corrected Rust tree covers the HTTP scheduler,
discovery, v4 packets and portable session. It found that some malformed
broker receipts could advance a load, and a stale renderer callback could
leave the last packet readable. Both have [local regression checks](verification/network.md#document-and-response-self-audit).
Signed delivery, guest costs and actual cancellation remain open.

The [dependency self-audit](decisions/144-audit-review.md) identifies
seven changed webpki source paths in both Linux profiles. It also
confirms the Wasmi loop dispatch selection. The controlled TLS peer
shares ring with the client, limiting what interoperability establishes
about the underlying library. The [fixed-path check](decisions/143-status-bundle.md)
now refuses same-key certificate replacements in a synthetic review.
No issuer evidence from that test is accepted by the browser.

## Script engine advisory

On 2026-12-25 the lead matched our lock to RUSTSEC-2026-0709, four days after
its report. The advisory affected the picked local file path. This inventory
had left out the script worker, so its engine was never compared with
advisories. [ADR 253](decisions/253-script-engine.md) records the update, the
content check of the bundled source and four fixes that no release has yet.
The inventory now covers six roles, and the source guard sets a version floor.

A [comparison](../tests/audit-scope/advisories.py) of the lock with a local
copy of the RustSec database now takes one command. It reports the old engine
as affected, and an unreadable range as well. It never downloads anything, so
a person must fetch the database and run it before each release.

## Certificate linkage follow-up

[ADR 158](decisions/158-link-audit.md) adds a separate check for the
approved offline test verifiers. Check their direct libraries and
visible symbols against the signed reader and fixture roles. Keep the
signed network child, loaded code, production trust and runtime
authority open. None of the controls qualifies public connections.

## Reproduction

Linux x86-64, Rust 1.88.0, offline release tests, one test thread.
The inspected crates, tests and lock were unchanged from the named source.
Use a populated cache with the pinned Wasm target.

```sh
export RUST_TEST_THREADS=1
sh tests/single-engine.sh
python3 -B tests/audit-scope/check.py
python3 -B -m unittest discover -s tests/audit-scope
cargo test --release --locked --offline -p broker --lib -- live::tests::preflight ipc::stop_tests ipc::control_tests ipc::tests_v2
cargo test --release --locked --offline -p tls --lib -- admission
cargo test --release --locked --offline -p transport
sh tests/build-renderer.sh
BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm" cargo test --release --locked --offline -p isolator --lib --features paint-checkpoint -- --nocapture
```

The source guard passed. Five target trees, 20 archives, 1,642 files and
two entitlement inputs matched. All 24 inventory tests, 14 broker tests,
two TLS admission tests, eight transport tests and five isolated-host
tests passed. The [redirect control](../crates/broker/src/live/tests/preflight/redirect.rs)
delivered the expected first GET under explicit fixture trust. The next
hop wrote only ClientHello, then failed certificate admission or stopped.
The [guest checkpoint](../crates/isolator/src/checkpoint.rs) observed 22
and 7,360 pixels. Recheck both on guest changes.

No external engagement, public traffic, OS changes or signed run in this
pass. Before activation record a new candidate tree, checks and findings,
including fixes and rerun results for each open boundary. Keep any
unresolved path disabled.
