# Personal browsing self-audit

**2026-12-22 · Source f03f752 · M4 remains blocked**

Scope covers the dormant public broker and the isolated guest. Inputs
include untrusted URLs, DNS answers, peers, encoded documents and late
service replies. Protect local resources, origin identity, privacy, the
last committed frame and availability. The [acceptance criteria](gates.md#personal-self-audit)
apply to a specific build. This first pass covers source and offline
controls, with earlier target evidence identified separately.

## Findings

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

**Open.** No step fetches new advisories. A person must compare the inventory
with the RustSec database before each release of the local file package.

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
