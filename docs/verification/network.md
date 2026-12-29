# Broker, HTTP and TLS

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

## Inline script response policy

Run `cargo test --offline --locked -p resources --test inline_script_policy --test public_policy --test static_policy`
in both profiles. The [header cases](../../crates/resources/tests/inline_script_policy.rs)
supply synthetic addresses and complete HTTP responses without I/O.
Check directive precedence, repeated fields, comma-separated policies,
unverified exceptions, unsupported policies and independent style
restrictions. Check the result before and after a redirect, subresource,
replacement, cancellation, rejected response and close. A candidate
must create no work, allow no additional navigation intent and leave
image and sheet refusals intact. These tests do not run scripts or
prove worker isolation.

## Network child

Run `cargo test --locked --offline -p broker --lib -- sockets live`,
`cargo test --locked --offline -p resources --test live` and
`cargo test --locked --offline -p tls --lib certificate::clock`. The
[adapter tests](../../crates/broker/src/sockets/tests.rs) open real sockets
to this process's own loopback listeners. Check refusal, a full accept queue,
a silent reader, a deaf writer, orderly EOF and stop latency. The production
authority must refuse a live loopback listener, which must see no connection.
The [driver tests](../../crates/broker/src/live/tests.rs) complete one GET
over loopback with a private anchor, then require public trust to refuse that
same peer. Check denied answers, a mismatched peer, the header deadline and a
wrong clock. The [child tests](../../crates/broker/src/live/tests/child.rs)
send frames over the pipe format. On macOS two more cases ask the real system
service for records held on that machine, using its local-only scope.

The child installs the worker limits first. One test proves the order and
that a failed limit ends the launch. The [trial app checks](shell.md#trial-app-checks)
start the real program under the service's launch.

Run `make network-child`, then `sh tests/network-child.sh` with each built app
or study artifact. The recipe requires the guard to recognize the real child.
No test contacts a public address or resolver. A public lookup, a public
certificate and the entitlement remain unverified.

## Special-purpose addresses

Run `cargo test --locked --offline -p resources --lib dns::tests::special`
in debug and release modes. The [cases](../../crates/resources/src/dns/tests/special.rs)
cover the first, middle and last addresses of each reviewed prefix and
each representable neighbor. Compare exact literal and synthetic A/AAAA
results, including the numeric pin for eligible neighbors. Append each
denied address after a valid answer with both families present and require
the whole pair to fail with `ForbiddenAddress`. Also check multicast and
the edges of the outer IPv6 range.

To renew [ADR 052](../decisions/052-special-addresses.md), compare each
IANA XML `record/address` against the prefix table. Split comma-separated
entries and trim whitespace. Include nested and terminated assignments.
Record the retrieval date, XML update dates, hashes and differences.
Check each neighbor against all overlapping ranges and the outer policy.
Review reachability flags and footnotes separately before updating the
offline cases. Never fetch registry data from a test or the browser engine.

Check `cargo test --locked --offline -p resources --test ports` against
the first column of [Fetch §2.9](https://fetch.spec.whatwg.org/#port-blocking).
Review table changes independently of the planner's ranges. Verify no
denied replacement can retire an earlier queued request.

### Negative DNS answers

For [ADR 308](../decisions/308-dns-completion.md), run
`cargo test --offline --locked -p broker --lib live::lookup::` in
both profiles. The Mac-only cases use the LocalOnly interface.
Require a negative response for a missing reserved name and both
address families for localhost. Stop must interrupt the lookup.
Use synthetic events on both platforms for undefined flags on
errors, both orders of contradictory results, withdrawal, unknown
errors and excess answers. Keep the mixed-address denial and peer
pin tests. Do not perform a public lookup for this check.

## Offline DNS messages

Run `cargo test --locked --offline -p resources --lib --test requests`
and repeat with `--release` for partial N2 and S3. The [wire tests](../../crates/resources/src/dns/tests/mod.rs)
use fixed, synthetic bytes only. Check the exact questions, wrong IDs,
flags and sections, every truncated prefix of both direct replies, a
single empty family, both empty, mixed private answers and fresh redirect
IDs. Verify the original HTTPS authority and port survive [compressed
aliases](../../crates/resources/src/dns/tests/aliases.rs). Reject cycles,
conflicts, orphan records, invalid targets and pointers into address data.
[Boundary tests](../../crates/resources/src/dns/tests/limits.rs) exercise
below, at and above each DNS ceiling. No external lookups, broker ticket
integration, live peer verification or resolver cancellation are exercised.

## Static response policy

Run `cargo test --locked --offline -p resources --test static_policy`.
The [synthetic HTTP messages](../../crates/resources/tests/static_policy.rs)
exercise each media destination and redirect status, invalid fields,
unsupported policies on both paths, wrong origins, HTTP failures and
truncation. No bytes are sent or rendered.

Run `cargo test --locked --offline -p resources --test metadata --test broker`.
The [bytewise fixtures](../../crates/resources/tests/metadata.rs) check the
[accepted syntax](../decisions/041-inert-metadata.md), mixed-case duplicates,
empty and 255–257 byte values, invalid dates, excess ages, conflicting
directives, unsupported policies, framing conflicts and redirect refusal.
Check exact repeat GETs after cancellation in the
[fake transport](../../crates/resources/tests/broker/static_page.rs). No
referrer or validator may appear and cancelled bytes remain charged.
The [broker policy cases](../../crates/resources/tests/broker/response_policy.rs)
exercise all 394 terminal status codes, refusal of unsupported fields and
HTTP targets, invalid redirect declarations and the original role after
a redirect. Require no queued hop on rejection. Feed both UTF-16 marks
bytewise on HTML. For a compressed sheet, verify the four rejected decoded
bytes stay charged and the next UTF-8 sheet succeeds. See the
[review limits](../decisions/070-static-response-review.md#remaining-blockers).
Repeat the package tests in release mode as described below.

Run `cargo test --offline --locked -p resources --test early_hints` and
`cargo test --offline --locked -p transport --test exchange`. Require
[every split](../../crates/resources/tests/early_hints.rs) and an encrypted
chunked reply to deliver only the final body. No preload may be dispatched.

### Decoded body budgets

Run `cargo test --locked --offline -p resources --lib --test decoded`.
The [integration tests](../../crates/resources/tests/decoded.rs) feed
64 MiB of identity payload and try another byte across concurrent decoders.
Verify framing is free, discarded output stays charged and a different
document has an independent balance.

Run `cargo test --locked --offline -p inflate -p resources` and repeat with
`--release`. The [content coding tests](../../crates/resources/tests/coding.rs)
try every split of fixed and chunked gzip and deflate messages, cancellation,
invalid checksum, raw DEFLATE, unknown and stacked codings and surplus
bytes. Check the original wire headers alongside decoded output.
[Boundary cases](../../crates/resources/tests/coding_limits.rs) straddle the
8 MiB encoded and 16 MiB decoded limits with a skipped gzip name and repeated
dynamic blocks. Cancel previous responses and run out of document budget
inside a match. [Broker cases](../../crates/resources/tests/broker/coding.rs)
check failed and redirected output stays charged and cannot bypass policy.
These checks do not establish peak memory or worst-case CPU time.

Run `cargo test --locked --offline -p broker --lib budget_tests`. The
[receipt checks](../../crates/broker/src/ipc/budget_tests.rs) feed a
DEFLATE response one byte beyond 16 MiB to the controlled scheduler.
Require a terminal header-only limit reply and an unread follow-up
request. Check malformed content and cancellation separately. These
in-memory checks do not exercise the pipe watchdog or TLS.

### Controlled broker

Run `cargo test --locked --offline -p resources --test broker` for the
controlled N2–N3 subset. Repeat the complete resource package tests
with and without `--release`. Use the project-authored synthetic HTTP
inputs in this revision and the [pinned PNG](../../tests/fixtures/pattern.png).
Check the fixture manifest before comparing bytes.

- [Admission and hops](../../crates/resources/tests/broker.rs) must reject
  live intent, callbacks, submissions, premature reads, mixed answers,
  origin changes, a sixth redirect and stale or foreign tickets.
- [Scheduling](../../crates/resources/tests/broker/scheduling.rs) must
  honor FIFO priority ties and continue past a saturated origin. Check
  eight per document and origin, sixteen overall, queue and context
  limits, slot reuse, close, replacement and cancellation.
- [Clock cases](../../crates/resources/tests/broker/timing.rs) straddle the
  inclusive deadlines by one millisecond. Expire stalled pins, headers,
  bodies and queued requests. Reject clock reversal.
- The [fake transport](../../crates/resources/tests/broker/static_page.rs)
  must record five exact GETs for a redirect, HTML, CSS, missing image
  and valid PNG, including a different checked peer on the second hop.
  Check terminal media, policy and framing failures, repeated explicit
  requests, no fallback, zero sends on rejected pins and an independent
  allowance after another document exhausts 64 MiB.

No OS denial, real peer binding, cache persistence audit, target memory
measurement, browser integration or TLS is demonstrated by these checks.

## Offline TLS

Run `cargo test --offline --locked -p tls` with the locked crates cached.
[Framing](../../crates/tls/tests/framing.rs) checks short headers, unknown
types and payload bounds before allocation. No DNS, sockets or system roots.

The [handshake tests](../../crates/tls/tests/handshake.rs) exchange records with
a [memory-only rustls server](../../crates/tls/tests/support/mod.rs). Each run
generates fresh synthetic ECDSA keys, a root, an intermediate and a leaf for
`fixture.test`. No durable fixture, private key or network endpoint.
Use a correct system clock. Check that the peer receives SNI and HTTP/1.1,
accepts client Finished, and that wrong roots, names, expired leaves, absent
intermediates, client-only usage, unoffered selections, missing ALPN and
record corruption fail. Unit cases isolate transcript verification
and declared limits. Verify `cargo tree --locked -p tls -e normal` excludes
the rustls stack and rcgen. Check that only the exact webpki-roots data
version is present and that bundled trust rejects the private chain.
See [dependency scope](../decisions/020-tls.md) and [signature policy](../decisions/040-tls-interop.md).

Exercise P-256 and P-384 chains against the synthetic server. Run
`shasum -a 256 -c crates/tls/tests/rsa/SHA256SUMS` from the repository root.
The [RSA tests](../../crates/tls/src/certificate/rsa.rs) use project-generated
public vectors. Python cryptography 41.0.7 generated two 2,048-bit keys in
memory, a private test CA and a server certificate for fixture.test signed
with PKCS#1 SHA-384, valid 2020–2120. It signed the RFC 8446 server proof
over SHA-256 of the ASCII text `fixture` with both hashes and paddings.
PSS uses matching MGF1 and digest-length salt. Require PSS to succeed and
PKCS#1 to fail for both hashes. No private keys retained or Python runtime
needed for these tests.

[Application cases](../../crates/tls/tests/application.rs) compare the exact
synthetic request and response, exercise each shutdown order, reject unclean
EOF, repeated records and KeyUpdate, and test payload and record ceilings.
The peer emits 7, 8 and 9 tickets with early data hints in short records.
Require no ticket bytes, exact subsequent data and clean closure through
eight tickets, then terminal rejection above the cap. Confirm the hello
offers PSK-DHE mode without identities or early data. Check [ticket cases](../../crates/tls/src/tickets/tests.rs)
at adjacent sizes, lifetimes and extension counts, across arbitrary splits,
and with malformed lengths and duplicate or misplaced extensions. Require
failure on interleaved application data or closure during a partial ticket.
Repeat the package command with `--release`. These checks cover neither
HTTP semantics nor live networking, isolation, elapsed time or peak memory.

## Trust maintenance

Run `cargo test --locked --offline -p tls --lib certificate::roots` in
debug and release. The [tests](../../crates/tls/src/certificate/roots/tests.rs)
use webpki to derive the three excluded anchors from the [public fixture](../../crates/tls/tests/dated-roots.pem).
Require exact equality to the other 109 anchors, including the sole
`.tr` constraint. Reverse the list and repeat. A renamed key must still
match the exclusion, and any change of subject, key, membership or
constraint must fail the snapshot check. Compare the DER fingerprints,
key digests and snapshot digest to [ADR 056](../decisions/056-trust-filter.md)
from the locked source before changing any pins. Check the
[retained root paths](#retained-root-paths) separately from membership.

Repeat [ADR 054](../decisions/054-broker-trust.md) outside the product.
Record the date, source revisions and SHA-256 of the CCADB CSV. Recompute
each certificate's fingerprint from DER. Compare Websites rows with NSS
server-auth delegators, distrust timestamps and the pinned generator's
filter. Match full fingerprints to the crate's PEM comments, then compare
the actual subject, public key and constraints in each generated anchor.
Review every difference even when the count stays fixed. Check the bundled
license against the archive. Never visit the report's test sites.

```sh
cargo tree --locked --offline --target aarch64-apple-darwin -p browser -p broker -e normal,build --format '{p} {l}'
cargo tree --locked --offline --target aarch64-apple-darwin -p isolator --features embedded -e normal,build --format '{p} {l}'
cargo tree --locked --offline --target wasm32-unknown-unknown -p render-module -e normal,build --format '{p} {l}'
```

Separate build dependencies with `-e normal`. For each registry package
compare the cached archive SHA-256, lock checksum and index record. Check
yanks, newer stable versions, parent constraints and license changes.
On a reviewed update, change the pin and lock together, explain the new
membership in the trust test and repeat the offline TLS, transport and
broker suites in debug and release. Record any missing policy cases.

### Audit coverage

Follow the [personal self-audit](../gates.md#personal-self-audit). Compare
published reviews as evidence of scope, record uncovered code and inspect
the exact candidate locally. Save the command, expected and observed result,
revision, limitations and retest for each [finding](../self-audit.md).
Keep private source, signer details and local paths out of external queries.

For [ADR 105](../decisions/105-audit-scope.md), run from the repository
root with Python 3.11+, Cargo 1.88 and a populated standard crates.io cache.

```sh
python3 -B -m unittest discover -s tests/audit-scope
python3 -B tests/audit-scope/check.py
```

The [check](../../tests/audit-scope/check.py) runs locked offline Cargo
tree and metadata queries. It does not compile the target. Compare the
[reviewed rows](../../tests/audit-scope/reviewed.txt) by package, version,
enabled features (dash for none), roles and archive SHA-256 or workspace
origin. Resolve each role separately. A build suffix means present only
when including build edges. Verify all 20 cached archives against the
lock and six packaged revision claims including ring's dirty flag.
[ADR 114](../decisions/114-audit-evidence.md) also requires the 1,642
unpacked files after resolution to match. Use a quiescent standard cache.
The synthetic tests change only temporary files. Expect refusal for
changed, missing, extra or linked inputs, ambiguous archive members and
malformed compiler evidence. Preserve the reviewed baseline until
differences are explained.

For the separate [compiler replay](../../tests/audit-scope/linux.py),
use the recorded x86_64 Linux toolchain with GCC 13.3.0 and the
wasm32-unknown-unknown Rust target already installed. Use a trusted checkout,
default Cargo configuration and no build overrides or compiler wrappers.

```sh
python3 -B tests/audit-scope/linux.py
```

This repeats the inventory, then builds the broker library, release guest
and embedded isolator library offline in a fresh temporary target. Require
both compiler path sets and all four Wasmi IR hashes to match the
[Linux record](../../tests/audit-scope/linux.txt). Inspect mismatches
locally. Never publish raw dep-info, Cargo diagnostics or cache paths.
These checks run separately from `make check`.

- Apple arm64 target, normal and build edges only. The reader has no
  external crates. The session with protocol/page-abi adds libc. The
  broker has nine normal and three build-only external packages. The
  embedded isolator has nine normal packages. The wasm32 guest adds none.
  The sets overlap. The inventory and Linux replay leave Apple target
  graph topology, effective compiler flags and linkage unverified.
  Check the signed example's dev edges separately with
  `cargo tree --locked --offline --target aarch64-apple-darwin -p broker -e normal,build,dev`.
- Inspect both entitlement inputs, then verify actual grants, hardening,
  identity and pins in the [Mac composition](../verification.md#signed-service-composition).
  Source equality cannot establish signing or execution. Keep signer
  identifiers and certificates out of evidence.
- Outside the product, fetch only individually chosen public references
  to separate new files. Never use downloaded strings as commands or
  destinations. Hash the three reports and compare their scope sections.
  Compare each package's original manifest and src files to the recorded
  revision, [including ring's generated inputs](#independent-pre-trial-checks).
  For Wasmi use crates/wasmi, crates/core, crates/ir and crates/collections.
- Recheck crates.io release dates, checksums, yanks, support and maintainer
  advisories alongside RustSec. Repeat the [global GitHub query](https://api.github.com/advisories?ecosystem=rust&affects=wasmi&per_page=100)
  for each reviewed name, recording withdrawals, affected and fixed
  ranges and any additional pages. Compare [Wasmi](https://github.com/wasmi-labs/wasmi/security/advisories),
  [ring](https://github.com/briansmith/ring/security/advisories) and
  [webpki](https://github.com/rustls/webpki/security/advisories) directly.
  Reassess even if the lock is unchanged.

### Review deltas

For [ADR 144](../decisions/144-audit-review.md), use the audit coverage
prerequisites above. On Linux place three public archives in a fresh
`target/audit-review/` under the repository root. Keep them outside
Cargo's registry. Use the following exact local names.

- [ring-0.17.11.crate](https://static.crates.io/crates/ring/ring-0.17.11.crate)
- [rustls-webpki-0.103.16.crate](https://static.crates.io/crates/rustls-webpki/rustls-webpki-0.103.16.crate)
- [wasmi.tar.gz](https://codeload.github.com/wasmi-labs/wasmi/tar.gz/02621ad7a7f769dc97524075a693cc96e2049cb5)

```sh
python3 -B tests/audit-scope/review.py > target/audit-review/paths.txt &&
    sha256sum target/audit-review/paths.txt
git diff --name-status 258b29d f03f752 -- crates/tls/src
git diff --exit-code fb22b50 f03f752 -- Cargo.lock crates
```

The [offline comparison](../../tests/audit-scope/review.py) checks the
inventory, Apple record and historical archive hashes before reporting
counts and every unequal path. No extraction, builds or downloads. The
first two archive pins matched the crates.io index. The third identifies
the observed GitHub archive including its commit comment. Reassess any
mismatch, even a repack. Require exit zero and output SHA-256
`1f0b2c9885c3b664c792ab5941640e1c0b9fbda082fc7effb1a2e1b4ed38b7c7`.
Use full Git history for the two local comparisons. Expect 16 TLS paths
and an empty second diff. The script does not check workspace changes.

Read the [two assessments](../decisions/144-audit-review.md#additional-published-evidence)
at their pinned commits separately. Compare the raw `supply-chain/audits.toml`
files, including comments, by SHA-256. Distinguish version, delta and
publisher trust entries. No cargo-vet installation or policy import needed.

| Repository | SHA-256 |
| --- | --- |
| [mozilla/cargo-vet](https://raw.githubusercontent.com/mozilla/cargo-vet/540fa98fcd22e9a4b5af77fc8be75ddaa4408145/supply-chain/audits.toml) | `d7129b43ece35764f96e8962eea99acdc590f0367139a7b9a6d295ba589d45b0` |
| [bytecodealliance/wasmtime](https://raw.githubusercontent.com/bytecodealliance/wasmtime/02fda6edc6f58d9fbaeebe7f5711824af3da7781/supply-chain/audits.toml) | `25bcdfa9e6a41b7140d3a503a14f8530183f3affe677f7fb50fc3a19e1beaa49` |

For the [Linux test inputs](../decisions/144-audit-review.md#linux-test-inputs),
use a fresh private Cargo target with one job and incremental builds off.
Run each test command again with `--release`.

```sh
cargo test --locked --offline --lib -p tls -p isolator
cargo test --locked --offline -p tls --test application --test handshake
```

For each profile take the first rule of each library's
`deps/<crate>-*.d` using [dependencies](../../tests/audit-scope/inputs.py).
Use `webpki` for rustls-webpki. Normalize parent components before
deduplicating paths under each verified package. Compare each set with
the changed and added paths from `paths.txt`. The remainder must be equal.
Exclude build script units and compare the four generated Wasmi IR files
outside the packages against the Apple SHA-256 rows separately. Do not
save raw compiler paths.

### Apple release replay

Use a trusted checkout and a private, quiescent crates.io cache with
the locked archives and index entries already present. Set `CARGO_HOME`
to that cache's absolute Cargo home directory. Use physical paths
without spaces and no Cargo configuration overrides. Use the
[recorded tools](../decisions/139-apple-inputs.md#observation-boundary),
rustup on PATH, the wasm32-unknown-unknown standard library and Python
3.11 or newer. Run separately from packaging and signing.

```sh
export RUSTUP_TOOLCHAIN=1.88.0-aarch64-apple-darwin
python3 -B -m unittest discover -s tests/audit-scope
python3 -B tests/audit-scope/apple.py
```

The [runner](../../tests/audit-scope/apple.py) repeats the inventory
before compiling. Require the observed Rust units, cfg and release
options, dependency sets, four generated files, embedded guest and
24 Clang source and object pairs to match the
[Apple record](../../tests/audit-scope/apple.txt). Investigate any
difference locally. Keep raw logs, paths and compiler output private.
A changed guest needs fresh evidence even when dependencies match.
This separate build cannot identify the contents of the signed app.

### Independent pre-trial checks

Repeat the [registry](#special-purpose-addresses) and [trust](#trust-maintenance)
procedures for [ADR 102](../decisions/102-trial-review.md). Use separate
scratch paths for the source list and each download. Fetch only the
listed public records or pinned dependency files outside the product,
for example `curl -fsSL --proto '=https' "$source" -o "$file"` and
`sha256sum "$file"`. Never visit a certificate's test, issuer or status URLs.

- Use the XML prefix union plus multicast and the outer IPv6 policy to
  compute neighbors independently of Rust masks. Compare the connector,
  literal and paired DNS verdicts. Numeric eligibility grants no authority.
- Join NSS certificate and trust records by the stored certificate hash.
  Compare complete SHA-256 fingerprints, raw subject and key contents,
  cutoff timestamps and applied constraints. Repeat the [snapshot encoding](../decisions/056-trust-filter.md#snapshot-check)
  on Websites rows without dated keys. Check both identities against that
  digest. Reconcile current and scheduled removals by fingerprint.
- Compare CCADB V5 and PEM exports by recomputed DER SHA-256. For each
  dated or constrained SPKI find all matching certificates. From dated
  matches follow exact issuer-to-subject bytes to all candidate parents,
  tracking visited fingerprints. Record missing data and unresolved paths.
  Repeat the [historical vectors](#retained-root-paths) independently.
- For every locked target package inspect RustSec records by exact crate
  name, withdrawal date, unaffected and patched ranges. Check VCS metadata
  and native inputs separately. For ring 0.17.14 compare Cargo.toml.orig
  to the recorded manifest. Repeat the AArch64 [build script](https://github.com/briansmith/ring/blob/2723abbca9e83347d82b056d5b239c6604f786df/build.rs)
  generators into scratch with `perl "$script" ios64 "$out/$stem-ios64.S"`
  and `cmp` each output to the packaged file. Use the SHA-512 script for
  both SHA-512 and SHA-256 as the build does.

Use cached dependencies. Neither the in-memory [public driver tests](../../crates/broker/src/live/tests/preflight.rs)
nor these other selections need a listener. Check one ClientHello and no
further writes on private trust failure, zero lookups one nanosecond
outside the window and zero connects on mixed answers at both endpoints.

```sh
sha256sum -c crates/tls/tests/chains/SHA256SUMS
for mode in "" --release; do
    cargo test --locked --offline $mode -p tls --lib certificate::
    cargo test --locked --offline $mode -p resources --lib dns::tests::special
    cargo test --locked --offline $mode -p resources --test live
    cargo test --locked --offline $mode -p broker --lib -- live::lookup::family live::tests::preflight
    cargo test --locked --offline $mode -p broker --test driver
done
cargo fmt --all -- --check
cargo clippy --locked --offline -p resources -p tls -p broker --all-targets -- -D warnings
sh tests/single-engine.sh
python3 tests/documentation.py
git diff --cached --check
```

On Linux repeat each optimized executable with
`strace -f -qq -e trace=%network` and the same filters. Expect no network
calls. Running the entire broker test binary would include loopback cases.

### Retained root paths

Run from the repository root with the locked crates cached. Compare the
[four SHA-256 pins](../../crates/tls/tests/chains/SHA256SUMS) with the
unmodified leaf and intermediate files in these upstream test directories.
Keep the accompanying licenses with the data. No site lookup is needed.

| Public vectors | DNS name and upstream Unix second | Retained issuer | License |
| --- | --- | --- | --- |
| [webpki-roots 1.0.12](https://github.com/rustls/webpki-roots/tree/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-roots/tests/data/tubitak) | `testssl.kamusm.gov.tr` at [1493668479](https://github.com/rustls/webpki-roots/blob/b5d2438fce188490ae60193c187a3b0b02f61d54/webpki-roots/tests/verify.rs#L164-L187) | TÜBİTAK Kamu SM SSL Kok Sertifikasi - Surum 1 | [CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt) |
| [rustls-webpki 0.103.17](https://github.com/rustls/webpki/tree/7d4f8d83cc13d3f4169ef774aebb6319a376e000/tests/amazon) | `valid.rootca3.demo.amazontrust.com` at [1740304936](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/tests/amazon.rs#L226) | Amazon Root CA 3 | [ISC](../../crates/tls/tests/chains/amazon/LICENSE) |

```sh
shasum -a 256 -c crates/tls/tests/chains/SHA256SUMS
cargo test --locked --offline -p tls --lib certificate::roots::paths
cargo test --locked --offline -p tls --release --lib certificate::roots::paths
```

The [path tests](../../crates/tls/src/certificate/roots/paths.rs) use
`Identity::new` with Mozilla trust and call webpki directly for server
usage and DNS identity. Require both historical paths and both inclusive
leaf validity endpoints to pass. Reject the adjacent seconds, a different
name inside `.tr`, an intermediate as a leaf, a missing intermediate and
removal of the selected anchor. Copy the verified TÜBİTAK constraint to
the Amazon anchor in a private test copy. Require `NameConstraintViolation`
on the otherwise valid Amazon path. This isolates the constraint without
an out-of-subtree certificate issued under TÜBİTAK. The tests exercise
neither the handshake clock nor proof of key possession.

### Certificate exclusions

From the repository root, run [ADR 103](../decisions/103-certificate-status.md)
on the locked offline build. The TLS test binaries require no network.
Repeat the [strace check](#independent-pre-trial-checks) on each, including
the [CT model](#embedded-ct-counts).

```sh
sha256sum -c crates/tls/tests/status/SHA256SUMS
sha256sum -c crates/tls/tests/chains/SHA256SUMS
sha256sum -c crates/tls/tests/rsa/SHA256SUMS
cargo test --locked --offline -p tls
cargo test --locked --offline -p tls --release
cargo clippy --locked --offline -p tls --all-targets -- -D warnings
cargo fmt -p tls -- --check
```

The [policy tests](../../crates/tls/src/certificate/status/tests.rs)
require refusal of changed data, the 15 CCADB export gaps, both Bayerische
siblings and all five keys. Check that the RSA fixture passes first,
then fails when a private test identity denies that leaf.
The [alternate paths](../../crates/tls/src/certificate/status/alternate.rs)
use one key under two serials. A DER denial rejects the first path only.
A key denial rejects both. The [CRL probe](../../crates/tls/src/certificate/status/crls.rs)
requires a valid matching list one second before nextUpdate, refusal
at and after expiry, and separate failures for wrong signer, unrelated
issuer and revoked serial. No CRL is supplied to the real handshake.
The historical vectors exercise the new callback and report SCT metadata
only. They do not establish current status or log signatures.

For a source review use separate local files from the
[CCADB comparison](#independent-pre-trial-checks). Run
`python3 crates/tls/tests/status/compare.py "$v5_csv"` on the reviewed
V5 response from [December 28](../decisions/303-ccadb-december.md).
Require all 3,141 sorted binary pins to match. Both the comparison
and the Rust test must recover the complete prior table after removing
only the three additions. The five key checks remain independent.
A changed source hash requires a fresh review. Compare status transitions
and duplicate rows before updating anything. Never infer reinstatement
from a missing row. Repeat the four decade joins, compare the sorted
lowercase V5-only fingerprints to [missing.sha256](../../crates/tls/tests/status/missing.sha256)
and match the DER files to the exports by [hash](../../crates/tls/tests/status/SHA256SUMS).
For each Bayerische sibling, check the disclosed CA path and complete
SPKI with the named parent and root PEMs from ADR 103, offline.

```sh
openssl x509 -inform DER -in "$sibling_der" -out "$sibling_pem"
openssl verify -attime 1798000000 -trusted "$root_pem" -untrusted "$parent_pem" "$sibling_pem"
openssl x509 -in "$sibling_pem" -pubkey -noout | openssl pkey -pubin -outform DER | sha256sum
```

These are CA certificates. Verify the path without treating a CA as
a server leaf. No revocation status follows from this OpenSSL check.

### Recovered issuer certificates

For [ADR 126](../decisions/126-issuer-review.md), use private scratch and
local files only. The archive bodies are outside the tree. Recheck the
[source pins](../decisions/126-issuer-review.md#source-pins) before
repeating the source comparison. Parse the revoked CSV with a CSV reader,
strip the single quotes around PEM Info and recompute each nonempty DER
fingerprint. Join the empty rows to V5 by full fingerprint. Find each
parent in the decade exports by recomputed SHA-256. Compare its DER
subject and the report's hex serial to the base64-decoded issuerName
and serialNumber in the supplement. Compare the numeric IDs with the
[reviewed table](../decisions/126-issuer-review.md#locating-the-certificates).
Do not follow URLs in certificates or reports.

1. For the eight successful [crt.sh archive records](https://crt.sh/?d=159384842)
   (fixed query `?d=ID`), decode the single PEM body with Python
   `ssl.PEM_cert_to_DER_cert` and save the raw bytes as `ID.der`.
   Leave missing responses unresolved. Never substitute a sibling.
2. From the four CCADB exports decode the five certificates in
   [ISSUERS](../../crates/tls/tests/status/issuer_review.py) by full
   fingerprint and save each as its uppercase eight-digit label plus
   `.der` in the same directory. With Python 3.9+ and OpenSSL 3.0.13 run
   `python3 -B crates/tls/tests/status/issuer_review.py "$directory"`.
   The replay checks all 13 hashes before opening any certificate with
   OpenSSL. Require the key match, 10 successful CA paths and nine
   specific refusals. A changed file, missing input or different OpenSSL
   diagnostic needs review. Neither Cargo nor the browser reads this directory.
3. Independently inspect the matched CA with
   `openssl x509 -inform DER -in "$directory/159384842.der" -noout -serial -dates -ext basicConstraints,nameConstraints`.
   Repeat the [name screen](#independent-pre-trial-checks) with the eight
   additions. Keep the historical reference roots separate from the
   retained set. Remove the temporary inputs after review.

### DHL issuer archive

For [ADR 127](../decisions/127-issuer-seven.md#exact-match), use a separate
private directory. Check the three linked DHL responses against the PEM
hashes. Decode each single PEM with Python `ssl.PEM_cert_to_DER_cert`.
Save the raw target as `8585944.der`, the intermediate as `6E32A35B.der`
and the historical root as `EBD41040.der`. Never install these certificates
or follow links inside them. Run on Linux with Python 3.12 and OpenSSL 3.0.13.

```sh
python3 -B crates/tls/tests/status/issuer_review.py --dhl "$directory"
```

Require all three pins, one historical CA path and four specific
[refusals](../decisions/127-issuer-seven.md#path-evidence). Repeat with
each file missing, empty, truncated, extended by a byte or replaced by
another input. Require failure before any path check. Omitting `--dhl`
selects the original 13-input replay and requires its own files.

To repeat the [archive comparison](../decisions/127-issuer-seven.md#remaining-gaps),
check each CSV hash, read its two columns with a CSV parser and compare
every decoded DER digest to its reported fingerprint and the gap list.
Compare both issuer files byte for byte. Check the 112 PEM comments in
the [pinned root source](../decisions/102-trial-review.md#trust-inputs)
by comparing DER subjects and exported DER SubjectPublicKeyInfo using
the installed cryptography library. Remove temporary inputs after review.

### Synthetic issuer status

Run the [ADR 112](../decisions/112-issuer-status.md) cases with the
existing locked tools. Use the TLS unit executable printed by Cargo for
the Linux trace. The test needs no network or time service.

```sh
cargo fmt -p tls -- --check
cargo clippy --locked --offline -p tls --all-targets -- -D warnings
cargo test --locked --offline -p tls --lib certificate::
strace -f -qq -e trace=%network "$tls_unit" certificate::status::crls::
```

Require twelve CRL tests including [public admission](#public-certificate-admission)
and no network calls. Both non-anchor certificates
in the [two-issuer fixture](../../crates/tls/src/certificate/status/crls/fixtures.rs)
advertise a synthetic status URI. The raw controls must reproduce early
acceptance and order dependence on the pinned library. Reassess these
expectations on a version change.

The [review tests](../../crates/tls/src/certificate/status/crls/issuer/tests.rs)
require a complete valid pair, including the exact issue second.
Reject each uncovered or revoked certificate, a same-name signer with
a different key, a scoped list, an earlier signed substitute and clock
regression after expiry. Check both sides of the 24-hour and signed
expiry cutoffs. Test 0–3 records and 4,095–4,097 bytes in either slot.
At and below the byte limit the padding must still fail exact matching.
Recheck a replacement intermediate under the same root. Only its own
reviewed list can complete the new path. This trace covers the test
executable only. No broker, platform service or live TLS runs here.

### Revocation evidence for fixed paths

Use the [TLS suite and hashes](#certificate-exclusions) in both modes.
Trace each unit binary with the [CRL filter](#synthetic-issuer-status).
For [ADR 143](../decisions/143-status-bundle.md), require the original
signed pair to pass strict verification after separate replacements of
the leaf, intermediate and root. The [fixture review](../../crates/tls/src/certificate/status/crls/issuer/tests/controls.rs)
must reject all three. Refuse a clock rollback after a path mismatch,
then accept the original path again at the later second.

The [historical control](../../crates/tls/src/certificate/status/crls/historical.rs)
must verify both names and paths at the [upstream instants](#retained-root-paths).
With a test list bearing the Amazon root name, require an invalid CRL
signature on Amazon and unknown status on TÜBİTAK. Refuse both historical
instants as public times. Require leaf expiry on both at the first public
second with the unchanged empty issuer source. No certificate URL is used.

### Public certificate admission

Run the [full TLS checks](#certificate-exclusions) in debug and release.
To isolate [ADR 135](../decisions/135-status-veto.md), run the following
in both modes. Trace the corresponding unit binary on Linux.

```sh
cargo test --locked --offline -p tls --lib -- admission certificate::clock a_listed_leaf
strace -f -qq -e trace=%network "$tls_unit" admission certificate::clock a_listed_leaf
```

Require zero network calls. The [in-memory server](../../crates/tls/src/handshake/admission.rs)
uses two same-name leaves under one CA. Only the unit build can
substitute that anchor in Mozilla and public mode. Require sessions for the
controlled policies, a distinct public name mismatch and a terminal
public certificate failure with the right name. Check the internal
causes for early, valid, expired, excluded and untrusted certificates. In the
[CRL controls](../../crates/tls/src/certificate/status/crls/admission.rs),
require unknown status on either missing list, rejection on revocation,
wrong signer and signed expiry, and missing CT with both lists valid.
No public session can reach GET serialization. The two flights do not
exercise an HTTP redirect or a broker process.

### Redirect admission

Run `cargo test --offline --locked -p broker --lib live::tests::preflight`
and repeat with `--release`. Run each listed broker unit executable
under `strace -f -qq -e trace=%network` with that filter on Linux.
Require no network calls. The [redirect test](../../crates/broker/src/live/tests/preflight/redirect.rs)
uses the same private chain on both connections and a new numeric answer.
Only the first exchange may trust the fixture root. It must send exactly
one GET and receive a real encrypted 302. On the second hop require only
ClientHello and no follow-up writes. Require distinct certificate and
owner cancellation failures, retirement and no automatic retries.
This exercises trust selection, separate from the valid-root status
controls in the TLS tests above.

### Embedded CT counts

Run the [test-only model](../../crates/tls/tests/transparency/main.rs)
with the [retained root paths](#retained-root-paths) already in the tree.

```sh
sha256sum -c crates/tls/tests/chains/SHA256SUMS
cargo test --locked --offline -p tls --test transparency
cargo test --locked --offline -p tls --test transparency --release
cargo fmt -p tls -- --check
cargo clippy --locked --offline -p tls --all-targets -- -D warnings
```

On Linux repeat the optimized test executable under
`strace -f -qq -e trace=%network` and require zero network calls.
Check [ADR 113](../decisions/113-ct-model.md) at both lifetime thresholds,
one millisecond around retirement and just inside and outside the local
70-day list cutoff. Require duplicate and unknown logs, unsupported
delivery and invalid or absent evidence to supply no extra credit. Check
both input orders when a current log shares an operator with retired logs.
Expect three webpki observations for Amazon and zero for TÜBİTAK.
Neither count proves CT. The signature cases use labels only.

### Embedded timestamp verification

Run the [ADR 239](../decisions/239-sct-verifier.md) checks in both profiles.
The [fixtures](../../crates/tls/tests/receipts/SHA256SUMS) are synthetic except
for the Amazon keys. Never rerun the generator over the reviewed files.

```sh
sha256sum -c crates/tls/tests/receipts/SHA256SUMS
cargo test --locked --offline -p tls
cargo test --locked --offline -p tls --release
cargo clippy --locked --offline -p tls --all-targets -- -D warnings
sh tests/ct-reference/run.sh
```

Require three valid Amazon timestamps and two synthetic ones, and no full
credit after any [changed byte](../../crates/tls/src/certificate/transparency/tests/mutations.rs)
of a signed body. Require the [counts](../../crates/tls/src/certificate/transparency/tests/policy.rs)
to match the separate model. In the [coverage cases](../../crates/tls/src/certificate/transparency/tests/query.rs)
require the exact issuer, serial and milliseconds. A third receipt can be
excluded even when two remaining signatures suffice. In the [joined control](../../crates/tls/src/certificate/status/crls/receipts.rs)
require admission with both CRLs and timestamps, refusal without either and
refusal of the same leaf in the handshake. On Linux trace the unit binary
and require no network calls. To test the production guard in a disposable
copy, remove `cfg(test)` from the marker's variant and require an ordinary
library build to fail with E0004.

### Reusable HTTPS

On the development Mac, `make https-browser` creates
`target/live-path/https/Browser.app` with the local signing identity.
The build opens no page. Verify the five role signatures, exact grants,
four child pins and the [system imports](../../tests/live-path/inspect_bundle.py).
Only the network worker can call the website trust API. Only the broker
service holds the client grant.

Run `cargo test --locked --offline -p tls --lib system_policy` and
`python3 -B tests/live-path/test_inspect.py`. Require failure on a missing
intermediate, wrong hostname, expired or future certificate, system refusal,
substituted root or missing worker import. Verify ordinary public addresses
in the signed Mac app separately. On the Mac also run
`sh tests/offline-trust/run.sh release` for the adapter’s exact chain,
changed issuer, short buffer and expired certificate controls. See [ADR 315](../decisions/315-macos-trust.md).

Run `cargo test -p resources --locked --offline --test public_policy`.
The [cache cases](../../crates/resources/tests/public_policy/cache.rs) require
each recognized field to produce no requests. Check lookalike names, final
policy, downloads, conflicting lengths and redirect fields separately.

In the [Mac panning test](../../tests/live-path/native/PanChecks.swift),
hit test the top view, deliver the press and release to its text overlay
and require exactly one navigation. Dragging, double-clicking and
invalidating the document must not navigate.

Run `cargo test --offline --locked -p protocol --test page_policy` and
`cargo test --offline --locked -p session --test failures`. Verify that
query variants stay distinct through discovery and raster, and that an
omission does not echo the query.

Check `cargo test --locked --offline -p protocol --test page_pan --test page_wire --test raster_wire`
and `cargo test --locked --offline -p session --test navigation`. Verify that
a visible HTTPS link activates once, with no fetch at paint time. Require
the same rejection for stale frames, blocked ports and local hosts.

### Legacy list and snapshot controls

Check [named lists](../../crates/tls/src/certificate/browser/tests/scope.rs)
against all four issuer identities and leaf names. Only the diagonal
pairs may match. The retired trial still refuses scoped M02, M03 and M04.
The [renewal test](../../crates/tls/src/certificate/browser/tests/refresh/expansion.rs)
checks an interruption at each added issuer, restart, the next renewal’s
rollback floor and the same certificate path before and after enrollment.

Use `cargo test --offline --locked -p tls --lib certificate::content`
for the [Mozilla signature controls](../../crates/tls/src/certificate/content/tests.rs).
Verify the pinned public test files with `shasum -a 256 -c crates/tls/tests/content/SHA256SUMS`.
The non-production signer must fail under the production root and name.
The [response tests](../../crates/tls/src/certificate/content/manifest/response/tests.rs)
also require a valid second signature during rotation, the exact collection
and a complete three-certificate PEM chain.

Run `cargo test --offline --locked -p tls -p resources -p transport`.
The [publisher handshake](../../crates/tls/src/publisher/tests.rs)
must send only its fixed request after authentication. Verify complete
DNS answers, the pinned port, [exclusive HTTP framing](../../crates/resources/tests/security_file.rs)
and the 4 MiB boundary without contacting a publisher.

Run `cargo test --locked --offline -p broker --lib security::` for
[private storage](../../crates/broker/src/security/tests.rs). Require a
single writer through rename, intact prior data on failed publication and
refusal of missing, shared, linked and oversized records. The
[restart cases](../../crates/tls/src/certificate/browser/tests/refresh/restart.rs)
also check stored identities, rollback history and a failed reservation.

The [refresh cases](../../crates/tls/src/certificate/browser/tests/refresh.rs)
use no sockets. Check the 24-hour boundary, a failed reservation, rollback
in either clock or issuer history, an incomplete batch and a newly revoked
leaf under a correctly signed later list.

The [CRL signature tests](../../crates/tls/src/certificate/signed/crl/tests.rs)
exercise all four RSA path algorithms and P-384. The RSA fixtures are
public DER outputs from a disposable 2,048-bit issuer with CRL signing
usage, generated and checked with OpenSSL 3.0.13. The two accepted PSS
lists use digest-length salts. A separately signed longer salt is refused.
The synthetic issuer is never added to a trust store.

Run `python3 -IB -m unittest discover -s maintenance/trial -p test_seed.py`
and `python3 -B tests/live-path/test_inspect.py`. Check a malformed snapshot
with `cargo test --offline --locked -p broker --lib failed_startup_data`.
It must return a certificate failure with zero resolutions and connections.

The installation test must preserve the exact previous bytes across expiry,
reject an altered receipt and refuse ordinary use at expiry. A build can
carry history after expiry, but no page may use it until renewal succeeds.

Run `cargo test --offline --locked -p tls` in both profiles. The
[handshakes](../../crates/tls/src/handshake/admission.rs) must authenticate
two names with separate keys against one snapshot and reject a wrong name.
The [snapshot tests](../../crates/tls/src/certificate/browser/tests.rs)
must refuse unreviewed logs, missing status, altered data, revocation,
expiry and clock rollback. These tests use disposable certificates.

### CT list and trial evidence

Run the [ADR 240](../decisions/240-trial-evidence.md) checks. All lists,
chains and keys are synthetic, and nothing is fetched.

```sh
cargo test --locked --offline -p tls -p broker
cargo test --locked --offline -p tls -p broker --release
sh tests/trial-evidence.sh
```

Check both switches by hand in a separate target directory. No recipe may
name them. Each switch alone must leave the ordinary test passing.

```sh
cargo test --locked --offline -p tls --test ordinary \
    --features trial-evidence --target-dir target/one
RUSTFLAGS='--cfg trial_evidence' cargo test --locked --offline -p tls \
    --test ordinary --target-dir target/one
RUSTFLAGS='--cfg trial_evidence' cargo test --locked --offline -p tls -p broker \
    --features tls/trial-evidence,broker/trial-evidence --target-dir target/trial
```

For [ADR 304](../decisions/304-ct-state-revisions.md), run the
[revision tests](../../crates/tls/src/certificate/transparency/list/tests/revisions.rs).
Require the exact reviewed schema identifier. Refuse the retrieval
address in its place, altered or missing identifiers, duplicate keys
after unescaping and missing second counters. Exercise all six states
at versions one, equal to the list and one higher. Refuse a future
transition even in a second, rejected log. The maintenance receipt test
must show the schema key without printing its value. Never follow the
identifier or refresh the evidence for these tests.

Require a refusal for each [list defect](../../crates/tls/src/certificate/transparency/list/tests/entries.rs),
[reader limit](../../crates/tls/src/certificate/transparency/list/tests/reader.rs),
[digest or version](../../crates/tls/src/certificate/trial/tests/bundle.rs),
[age or clock change](../../crates/tls/src/certificate/trial/tests/clock.rs),
[CRL fault](../../crates/tls/src/certificate/trial/tests/lists.rs) and
[uncovered path](../../crates/tls/src/certificate/trial/tests/coverage.rs).
Require the [page rule](../../crates/broker/src/live/tests/trial.rs) to refuse
every other address with no evidence check and no lookup. The child built
with both trial and network switches must exit with "no reviewed evidence".

### Historical CT reference

Run the opt-in [ADR 121](../decisions/121-ct-reference.md) check from
a trusted immutable checkout on Linux with a C11 compiler, GNU linker,
CT-enabled OpenSSL 3 headers and `libcrypto.so.3`, GNU sha256sum and
strace with tracing permitted. The [runner](../../tests/ct-reference/run.sh)
checks both fixture manifests before compiling. It uses installed OpenSSL headers
under `/usr/local/include/node` if the system CT header is missing.
Review the printed header and runtime versions. No dependency download.

```sh
sh tests/ct-reference/run.sh
cargo test --locked --offline -p tls --lib certificate::roots::paths
cargo test --locked --offline -p tls --test transparency
```

Require the exact Amazon path at the [upstream instant](#retained-root-paths).
Expect hostname mismatch for `wrong.invalid`, expiry one second after
validity and local issuer failure for an absent root, absent issuer,
substituted issuer or unrelated leaf. Check the absence of an SCT
extension on the TÜBİTAK leaf separately. Require three embedded
signatures, each valid at its own millisecond and at the path instant.
Each must report unknown log with an empty store and invalid with
the other issuer, a clock one millisecond early or a swapped signature.
Require the untouched original to verify again. For the [synthetic
leaf](../../tests/ct-reference/vector.c) require OpenSSL's precertificate to
match the pinned bytes, one ECDSA and one RSA signature to verify, and six
changes to each to fail. Require exit zero and an empty trace for both. The Rust checks establish path and model
behavior independently. They never consume the C results.

To review the [key material](../../tests/ct-reference/logs.cnf) again,
use a local copy of the exact Mozilla header linked in ADR 121. Check
the three printed SHA-256 values against its table in fixture order.
The reference run needs no source downloads.

```sh
python3 - CTKnownLogs.h <<'PYTHON'
import base64, hashlib, pathlib, re, sys
source = pathlib.Path(sys.argv[1]).read_bytes()
if hashlib.sha256(source).hexdigest() != "747b4190b6459358f37f9c5f28c83f0b0ab8cfc098800c90ae6ca559b45bc03c":
    sys.exit("Unreviewed header")
lines = source.decode().splitlines()
keys = []
for first in (44, 164, 144):
    row = "".join(lines[first - 1:first + 9])
    spki = bytes.fromhex("".join(re.findall(r"\\x([0-9a-f]{2})", row)))
    keys.append(base64.b64encode(spki).decode())
    print(hashlib.sha256(spki).hexdigest())
config = pathlib.Path("tests/ct-reference/logs.cnf").read_text()
if keys != re.findall(r"^key = (.+)$", config, re.M):
    sys.exit("Key mismatch")
PYTHON
```

### Offline Apple trust study

From a trusted, unchanged checkout with Rust 1.88.0, Clippy, cached
locked dependencies, shasum and Python 3, run both profiles. Use the
installed SDK and Swift compiler on arm64 macOS. Linux runs only the
first stage. Neither path needs a signing identity.

Both this study and the [Mac signature study](#offline-mac-signature-checks)
use one [workspace constructor](../../tests/offline-trust/workspace.sh).
Check the root against the manifest before staging it. Require the
staged file to match and the exporter to compile the original relative
path even when no trial material is present. This exercises the path
that a private build must resolve. Keep the historical path and
synthetic status fixtures separate from any private evidence.

```sh
sh tests/offline-trust/run.sh debug
sh tests/offline-trust/run.sh release
```

1. Check six fixture hashes, seven Rust path tests and strict TLS
   library and test Clippy. The [export](../../tests/offline-trust/fixture.rs)
   requires the pinned Amazon path, root selection, wrong name, absent
   and wrong issuer and expiry controls. No output means no Swift build.
2. On the Mac require strict ad hoc signature verification and App
   Sandbox alone. The [controls](../../tests/offline-trust/Controls.swift)
   simulate failed fetch disabling, failed readback and fetch still
   enabled. None may enter evaluation. Check missing, extra, duplicated
   and reordered certificates and distinguish true, false, absent and
   numeric values. Kill the caller after 15 seconds on a stall.
3. Require the [three recorded refusals](../progress.md#offline-apple-trust-study)
   with exact chains and dates. The first two OSStatus codes must
   [agree](../progress.md#offline-refusal-reasons) on verify action failed
   or incomplete revocation. Expiry still requires incomplete revocation.
   No CT, revocation or next-change field
   may be present on this replay. Stop and review any difference.
   Exit zero means the refusals reproduced. It grants no trust. See
   [ADR 148](../decisions/148-offline-trust.md) for system service limits.

### Offline Mac signature checks

Use the [isolated test](../decisions/150-mac-crypto.md) on the development
Mac only, with an offline Rust 1.88 cache, Apple command line tools and
the reviewed Homebrew OpenSSL 3.6.2 archive already present. Run from
the repository root. Keep setup changes outside the test.

```sh
sh tests/mac-crypto/run.sh debug
sh tests/mac-crypto/run.sh release
```

Both hosts require two passing private webpki tests and scoped Clippy.
Linux then exits. On Apple Silicon require the single sandbox grant,
strict signature verification and libSystem as the sole direct import.
Expect three historical log verifications, four negative controls per
log, six refused paths, both CRL signatures and the date controls.
Check the exact issue second, one second before expiry and the instant
of expiry. Check age 86,399 and 86,400 seconds separately. A different
archive, changed input or failed control must stop the run.

### CT list freshness

These tests cover [ADR 238](../decisions/238-ct-freshness.md) without a
network call. None of them runs a refresh against a publisher.

```sh
for name in test_ct_freshness test_connection test_publishers test_review; do
  python3 -IB -m unittest discover -s maintenance/trial -p "$name.py"
done
```

[Freshness](../../maintenance/trial/test_ct_freshness.py) must pass at
604,799 seconds and fail at 604,800. Refuse lower versions, one version
with two digests and any noncanonical version. [Connection tests](../../maintenance/trial/test_connection.py)
complete real TLS handshakes in memory with throwaway certificates. Only
a trusted chain with the exact DNS name may finish. [Publisher tests](../../maintenance/trial/test_publishers.py)
refuse redirects, partial or unframed bodies, proxy variables and a root
bundle that is not system owned.

### Manual trial evidence

The [maintenance procedure](../decisions/160-trial-maintenance.md) is
separate from the browser. For the offline tests alone, use
`python3 -IB -m unittest discover -s maintenance/trial` and repeat with
`-IBO`. Use temporary directories and simulated publisher responses.
Check concurrent writers, restart after failure, exact fetch age and expiry
boundaries, rollback, corrupted bytes and incomplete sets.
[Signed time cases](../decisions/167-crl-time.md) distinguish a future date and
expiry from a scope failure on verified bytes. Require no authenticated
time receipt for a wrong key, issuer or malformed date. Simulate expiry
during verification and a clock change before replacement. In each
case reopen the record and verify the charged attempt with no new set.
For [restoration](../decisions/170-ct-window.md), inject a second clock
sample immediately after both issuer verifications. Require refusal if
a CRL or the CT list check expires or the clock regresses. Verify the
order of the clock samples and issuer checks as well.

The [state tests](../../maintenance/trial/test_state.py) also cover the kept
schema and policy: private, unlinked, replaced whole, never in the record and refused
before a batch if anyone changed its permissions. The [bundle tests](../../maintenance/trial/test_bundle.py)
turn a staged synthetic set into the compiled constant and require that a
changed receipt, review, signature, date or page leaves no folder behind.

The [review tests](../../maintenance/trial/test_review.py) require exact
pins, versions, a fetch receipt and both reuse decisions. A review cannot
supply a check time. The [restart tests](../../maintenance/trial/test_trial_restart.py)
reopen synthetic records and check both retained sets. A repeated fetch of
the same list renews its time. An expired set must still refuse an older
list. The [signature test](../../maintenance/trial/test_freshness.py)
rechecks both pinned synthetic CRLs at use and rejects a wrong-key
replacement. The first review is pinned separately from the synthetic controls.

On Linux, use `strace -f -qq -e trace=%network -e signal=none` with
a fresh output file around the ordinary unittest invocation. Check exit
zero and no network system calls. Without the signal filter the file
can include child termination and pipe notifications.

Only for an authorized manual trial on the Mac, from a reviewed checkout,
run the following once. This consumes the daily allowance even on refusal.

```sh
env -i PATH=/usr/bin:/bin LC_ALL=C /opt/homebrew/bin/python3 -IB -c \
  'import sys; sys.path.insert(0,"maintenance/trial"); import refresh; refresh.main()' --before-offline-trial e2m01
```

This ordinary command cannot use the one-time exception. Follow the
[runbook](../trial-day.md#one-m01-retry) for that specific attempt.
Inspect the receipt and protect the private rollback record. Do not
repeat, reset the record or follow redirects. No periodic job is set up.

### M01 scope and retry

Run the [manual evidence tests](#manual-trial-evidence) in both
Python modes. The [OpenSSL cases](../../maintenance/trial/test_scope.py)
generate signed lists with the reviewed name, with and without the
user-only flag. Reject mismatched names, role, issuer, criticality,
indirect and partial status. The [retry cases](../../maintenance/trial/test_retry.py)
check leaf binding, the exact failed timestamp, clock rollback,
ordinary daily spacing, preexisting snapshots and restart after
both failure and success. These use temporary records only.

Run `cargo test --offline --locked -p tls --lib certificate::trial::`
in debug and release. The [signed chain cases](../../crates/tls/src/certificate/trial/tests/scope.rs)
require acceptance only through the reviewed point, rejection of a
revoked leaf even with matching scope, refusal of missing or multiple
points, the wrong role or page, and malformed scope fields. Keep the
existing unknown-status, signature and time cases. No network required.

### Offline CRL staging

Run from the repository root using Python 3.9+ on the development Mac
with Homebrew OpenSSL 3.6.2 already installed. For a Linux comparison
the [test module](../../maintenance/trial/test_issuers.py) alone selects
`/usr/bin/openssl` 3.x. Both runs verify the nine synthetic fixture pins.

```sh
python3 -B -s -E -m unittest -v maintenance.trial.test_issuers
python3 -B -s -E -O -m unittest -v maintenance.trial.test_issuers
```

Require both synthetic issuer signatures at Unix second 1798761600.
Check the returned JSON fields, one second before each cutoff and refusal
at equality. Require refusal for the wrong key, swapped lists, extra
bytes, a changed pin, unsupported scope, invalid times, tool failure
and a zero exit with a negative signature report. Inspect the command
environment and private CA descriptor. The [decision](../decisions/159-issuer-check.md)
distinguishes real signature controls from simulated report changes.
Neither command supplies a CRL for the Amazon path or tests a public load.

For [M04](../decisions/241-issuer-m04.md) the same module checks every reviewed
field, the Root CA 3 signature, a refusal under another root and that the
browser's bundle names the same two digests. Also run
`sha256sum -c crates/tls/tests/issuers/SHA256SUMS`. The [trial runbook](../trial-day.md)
is the only place with commands for a real batch.

## Controlled HTTPS

Run `cargo test -p transport --locked`. Inspect the [synthetic exchanges](../../crates/transport/tests/exchange.rs)
for exact request bytes, authenticated closure, an expired ticket before GET,
wrong trust, early EOF and an extra record after closure. The peer lives in
memory. No HTTP message in the test requires a live host or system trust root.

[Stream tests](../../crates/transport/tests/stream.rs) use six transport read
strides, chunked HTTP and a complete Guide fixture. Include premature EOF,
extra data before client Finished and excessive record headers.

## Controlled connector

Run `cargo test --locked --offline -p broker` and repeat with `--release`.
Use the [memory channels](../../crates/broker/tests/support/mod.rs) only.
Check [peer binding](../../crates/broker/tests/driver.rs), the exact GET after
one-byte writes and reads, both DNS answers, datagram limits, explicit
trust, authenticated EOF and policy refusal. The ordinary driver must
reject a private chain after exactly one ClientHello, with the original
SNI, no GET, no retry and a retired ticket. The fixture path accepts
the matching test anchor. [Lifecycle tests](../../crates/broker/tests/driver/lifecycle.rs)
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

## Document receipt binding

Run `cargo test --locked --offline -p protocol --test document` with the
native fixture worker. Require rejection for swapped identity, wrong
origin, role or sequence, foreign matching targets, incomplete scans,
retired operations and child failure. Check external raster replies for
truncation, trailing bytes, altered identity, shape and opacity. A resource redirect must leave the
document base intact. Run `sh tests/isolated.sh` for the
[separate broker driver](../../crates/protocol/examples/isolated-check/delivery.rs)
with the actual interpreted renderer. Require four attached resources,
one matched 404 and the final color page address and exact frame.

The [partial page](../../crates/protocol/examples/isolated-check/partial.rs)
must also recover after three separate terminal loads. Require stale
follow-ups for timeout, cancellation and malformed HTTP. The next load
omits a GIF offered as CSS, a prohibited header, HTTP 503, an untrusted
certificate, a failed transport and HTTP 404. Compare every pixel and
hit against a separate render with only the accepted stylesheet and PNG.
Require the link to remain actionable. Verify wrong tab, document and
sequence fail before dispatch. One preflight denial and 63 matched
misses must exhaust the attempt budget without desynchronizing replies.

## Controlled broker process

Run `cargo test --offline --locked -p broker` in debug and with `--release`.
The [wire tests](../../crates/broker/src/ipc/tests.rs) check header rejection,
stale replies on a pipe, truncation, role and budget boundaries, cancellation
and expiry with a buffered result. The [receipt tests](../../crates/broker/src/ipc/tests_v2.rs)
reject mixed v1/v2 traffic, invalid identities, wrong roles, impossible
statuses, decorated or noncanonical final URLs and origin changes. Check
below, at and above the 8 KiB final URL limit. The [control tests](../../crates/broker/src/ipc/control_tests.rs)
stop an acknowledged but unanswered pipe exchange and verify child exit.
Simulate timed-out I/O, header and total deadlines with a followup already
queued. Require one timeout and no further dispatch.

The [example checks](../../crates/broker/examples/controlled/checks.rs)
run separately without a test harness. Expect successful exit after exact
fixture comparisons, relative CSS after a redirect, policy and media
rejections, local 404 recovery, cancellation during TLS, stopped and obsolete
generations, and exhaustion of 64 attempts. Test filters still run this
whole example. Require `/old/start` and `/old/sheet` to return their final
canonical addresses. Check `/wrong-cert` emits no GET, `/status` reports
503, and `/transport`, `/policy` and `/protocol` are distinct. Deny both
`/cross-origin` and `/query-redirect`. After `stall.png`, require timeout
then a stale followup. After `absent.png`, require successful images.

Build the [example](../implementation/network.md#controlled-broker-process) and run
`strace -f -qq -e trace=%network,open,openat,creat,execve target/release/examples/controlled-broker`
on Linux. Review child launches and startup opens. Expect zero network calls
and no fixture or profile file opens. Check the normal broker dependency tree
and release library inputs as in [controlled connector](#controlled-connector).
Runtime observation alone cannot establish OS denials or signed renderer parity.

Run `cargo test --locked -p broker --lib pool` and check that 32 concurrent
contenders cannot exceed one origin's eight slots. The separate-process
harness tests actual control children, denial, cancellation and reuse.

### Controlled broker stop

Use the same locked debug and release broker commands on both runners.
The [pipe cases](../../crates/broker/src/ipc/stop_tests.rs) fill the request
pipe or supply a partial reply. Only after would-block, set Stop or
expire the deadline. Retain both peer ends and simulate a wait failure.
Require the original typed cause, immediate EOF after draining the
request, broken pipe on late output, stale followups and successful
cleanup on explicit close. Other tests can briefly hold CLOEXEC ends
before exec, so keep test spawns outside this immediate EOF measurement.

The [wait cases](../../crates/broker/src/ipc/launch/process/tests.rs)
use the unit test executable's refusal of the fixed child arguments for
a real nonzero exit. Scripted waits have no PID. Check interrupted and
lost waits, unexpected signals and expiry after a requested kill.
The [pool cases](../../crates/broker/src/pool/tests.rs) must keep a failed
slot charged through replacement, drop and turnover of its siblings.
An abnormal confirmed exit releases exactly one slot. These are local
Rust controls. No XPC interruption, descendant or live transport test.

The [example](../../crates/broker/examples/controlled/lease.rs) supplies
Stop and expiry separately only after a partial reply blocks. Require
a typed error for each, two stale followups and exact new HTML on the
third generation. A complete buffered success must also lose to the
[caller's deadline or Stop](../../crates/broker/src/ipc/worker.rs).

### Broker terminal usage

Run from the repository root on Apple Silicon macOS or Linux with glibc
2.34+. The two harness-free examples also run their complete checks.

```sh
cargo test --offline --locked -p broker --lib --example controlled-broker --example public-broker -- ipc:: pool::
cargo test --release --offline --locked -p broker --lib --example controlled-broker --example public-broker -- ipc:: pool::
```

In the Cargo test child only, the [held image](../../crates/broker/examples/controlled-broker.rs)
must [ignore, unblock and raise SIGTERM](../../crates/broker/examples/controlled/marker.rs)
before flushing the partial reply. Require Stop and expiry each to
return within 250 ms of observing that blocked prefix, with confirmed
SIGKILL, positive CPU and peak resident bytes, and explicit recovery.
Check the previous generation disappears on successful launch and a
refused replacement cannot claim its predecessor's measurement.
Check invalid counters, nonterminal waits and lost identity separately
in the [owner tests](../../crates/broker/src/ipc/launch/process/tests.rs)
and [conversion tests](../../crates/broker/src/ipc/launch/process/usage_tests.rs).

On Linux, trace the exact controlled test executable printed by Cargo
in each profile. Use an empty environment because verbose tracing can
print environment values. Give each run a fresh private output prefix.

```sh
env -i /usr/bin/strace -ff -v -qq -o "$prefix" \
    -e trace=execve,wait4,kill,tgkill,rt_sigaction,%network,getrusage "$executable"
```

Match each child launch to one terminal WNOHANG wait with usage. Check
each SIGKILL follows a zero wait on that owned child. For both resistant
children compare the printed CPU sum and byte peak with the raw counters.
Expect no network or cumulative child usage calls. See [ADR 134](../decisions/134-broker-reap.md).

### Controlled broker descriptors

Use the two broker test profiles above on Apple Silicon macOS or Linux
with glibc 2.34+. The harness-free Cargo test child requires FIFO stdin
and stdout, write-only stderr matching the null device, no environment
entries and working directory `/`. A path containing NUL must fail before
dispatch, spend the generation and leave no fetch authority.

The [process harness](../../crates/broker/examples/controlled/marker.rs)
and [standalone signed service](../../tests/broker-study/service/Marker.swift)
each make a private pipe writer inheritable and verify its descriptor
flags. Require one exact byte followed by a nonblocking would-block
result while the writer is open. Launch with the writer still live.
After the first HTML exchange, close the parent writer and require
immediate EOF. Any other result fails the check. Require a subsequent
successful stylesheet exchange in the same generation so premature exit
cannot explain EOF. The marker has no child argument or wire field.

### Redirect peer checks

Run `cargo test --locked --offline -p broker --example controlled-broker`
and repeat with `--release`. The [host](../../crates/broker/examples/controlled/checks.rs)
uses tab 9 and four generations. The [child](../../crates/broker/examples/controlled/recheck.rs)
checks channel traffic before returning a v2 receipt.

- Each initial GET reaches `93.184.216.34:443` and redirects to `/color.html`.
  Require the same request, a new ticket, one resolver call per hop and
  A then AAAA with IDs 1–2 then 3–4. No third dispatch or extra connection.
- For `/recheck/mixed`, combine a changed public A with loopback AAAA.
  Require `ForbiddenAddress` and no second stream. For `/recheck/mismatch`,
  request `93.184.216.35:443` but report the old peer. Require `PeerMismatch`
  and a dropped stream. Both must show zero second-hop writes, SNI or GET.
- After each `Policy` failure, require `Stale` for a fetch and for navigation
  with the spent generation. Only an explicit new generation loads
  `/recheck/valid#local`. With two eligible answers, require exactly
  `93.184.216.35:443` on hop two, `fixture.test` SNI and Host on both GETs,
  and exact HTML at `https://fixture.test/color.html` with sequence one.

## Signed offline broker

On a logged-in arm64 Mac with Rust 1.88.0, cached dependencies, Python 3
and the Swift toolchain, run `sh tests/broker-study/run.sh` at the root.
This check also runs in `make verify` and builds the locked release example offline. Require
five fixture checksums, nine URL/body size combinations around 64 and
2,048 bytes, strict nested signatures and exact entitlement dictionaries.
In `make page-test`, check the maximum combined payload, overlong fields
even within the total, missing and extra data and no handle on failure.

The standalone service must also pass the [writer check](#controlled-broker-descriptors)
on the first admitted launch. The combined page study uses the same
launcher without the marker.

The [client checks](../../tests/broker-study/client/Checks.swift) require
a distinct stable service PID and exact final URLs, media and bytes for
the redirected HTML, relative CSS and all three [image actions](../implementation/network.md#signed-offline-broker).
Require recovery after 404, foreign origin denial, cancellation during TLS and
before dispatch, certificate failure and a 257-byte reference refusal.
Check stale generations, invalid owners, duplicate calls, the last two
admitted serials and refusal at 33. Each reply must arrive and validate
within five seconds including setup for the first. Record the monotonic
elapsed times as individual observations only.

Use [the signed caller](../../tests/broker-study/client/StopProbe.swift)
to reject expired and excessive deadlines, a writer, a non-pipe, control
data and premature EOF without spending serial 2. Exercise deadline
equality, adjacent ticks and the five-second cap with a fixed clock.
At serial 21 require notification only after the held image reply
blocks partway through its header. Retire generation 5 and close the
writer. Demand a bodyless Stop acknowledgement and stale sheet and
navigation requests. The client's delivery check must refuse a success
for generation 5 before and after generation 6 returns exact HTML. This
probes the predicate without a real late XPC reply. Require generation 6
CSS on the same service PID.
Require exactly one successful close. The [bridge tests](../../tests/broker-study/service/tests.rs)
use a nonzero child exit to check that neither another navigation nor
a final close can erase cleanup failure. In the page build require a
checked close before reading child usage. Run `sh tests/broker-study/run.sh`
and `make page-test`. Both [passed at `feb382b`](../progress.md#signed-broker-stop).
See [ADR 090](../decisions/090-broker-lease.md).

Require three independent [identity controls](../decisions/058-broker-service.md).
The client mismatch must also fail static validation against the normal
service's caller requirement before the interrupted handshake counts.
Require a signing error for the wrong service pin and a specific empty
identity refusal for the wrong nested executable pin. The Rust tests
must also reject a Swift tab from the other build.

The [external control](../../tests/broker-study/check.py) must open the
synthetic document and profile history for reading and writing, connect to
its IPv4 loopback listener and bind another socket. Require EPERM or EACCES
for all six operations in the signed service before any tab opens. Check
unchanged files and no extra connections. No payload crosses the listener.
Run the same positive control through the [test child](../../tests/broker-study/child.sh)
before signing. Each signed child must verify denial before serving the
first request. Repeat in the combined client. Require no additional
connection or file change and no public request. A normal build of
`checked-broker` without the two build inputs must fail both the control
and child entry points.

## Controlled page driver

Use `sh tests/page-study/build.sh` on Linux or Mac with the pinned Rust
toolchain. Require four adapter checks covering frame ownership and a complete sequence of six simulated broker deliveries
and three native renderer replies, a failed copy into a short destination
without writing any bytes, and permanent refusal after an invalid event.
The adapter tests exercise no OS connections or browser privileges.

## Combined page

On Linux with the pinned wasm32 target, run `sh tests/page-study/portable.sh`.
This [driver](../../tests/page-study/portable.py) requires Python 3 with
assertions enabled. It compiles both adapters locally. Require the exact
action order, rejection of tab 7 and a repeated document, and equality of
every request and reply against the native build reference.

On a logged-in arm64 Mac run `make page-test` or the full `make verify`.
Require all [launcher controls](renderer.md#disposable-renderer-launcher)
and the signed page completion message on stderr. Inspect `target/page.csv`.
Row 28 includes broker startup, the document and first scan. Row 29
includes the CSS delivery and image scan. Row 30 includes the images,
local 404, raster and final validation. Each row has one five-second
deadline. Total time across all three rows also includes refusal controls
between rows. These times are diagnostic and do not represent browsing
latency. Failure at any stage invalidates the run. Operations 32 and 33
exercise [stop and recovery](renderer.md#disposable-renderer-launcher)
after presentation and accounting. In the combined build,
[signed tab recovery](shell.md#signed-tab-recovery) follows as operations
34–38. Exclude all of these from page totals.

The combined build now also requires the [offscreen reader checks](../../tests/page-study/PresentationChecks.swift).
Verify both captures in `target/page-top.png` and `target/page-end.png`.
Require an unchanged background selection, the final address and frame on
the second tab, a fully visible return link after scrolling and rejection
on a retained closed tab. The test driver writes only the two bounded PNG
captures outside the sandbox. No personal profile or clipboard is involved.

## Integrated static policy

Run `sh tests/isolated.sh`. Require the blocked-port refusal, invalid
redirect and UTF-16 broker refusals, then two isolated scan failures
with no eligible references. The final controlled page has a stylesheet
that requires integrity checking. Require empty sheet and image lists
and a rendered page with visible text. The separate successful color
page must still match every pixel and the return link. Also run
`cargo test --locked --offline -p protocol --test discovery --test raster_process`
to exercise directly supplied packets and preservation of earlier pixels.

## Signed page resources

Run the same `make page-test` in a fresh temporary checkout. Retain stderr
alongside `target/page.csv`. The [boundary checks](../../tests/page-study/resource-check/main.swift)
must pass below, at and above all five counters and reject invalid readings,
overflow, omitted and duplicate byte charges. On rows 28 and 30 require
the early and repeated service reports respectively to return only zeros.
The two valid reports and the repeat controls share row 30's deadline.
Check the broker and launcher readings, then the host and page lines after
presentation. Require positive CPU microseconds, RSS and sampled heap bytes
and the [exact counts and limits](../decisions/069-page-resources.md).
Missing readings or any overage fail the run. Do not compare row 30 timing
directly with earlier builds that lacked reporting.

This checks S3 only on the serial signed fixture. Test concurrent tabs,
child allocation peaks, framework and control-message costs, sustained
limits, cancellation during work, visible failure and manual recovery
under pressure separately. Keep public loading disabled.

## Concurrent signed pages

Run this M4 S3 check with `make pressure-test` or `make verify` in a fresh temporary checkout on a logged-in
Apple Silicon Mac with the same offline dependencies and Wasm target as
the serial test. The first command also runs on Linux.

```sh
python3 -B tests/page-study/pressure/test_pair.py
mkdir -p target
python3 tests/launch-study/check.py --pressure >target/pairs.log 2>&1
cat target/pairs.log
```

Require exit zero, three identity refusals, the external access checks,
both pair totals and `page-pressure-passed`. Each ready tuple names the
host, launcher, broker and two completed scan PIDs. Each result contains
the raster PID (zero only on cancellation), CPU µs, high-water RSS,
sampled heap, accepted bulk and counted host buffer bytes. Require two
complete pages, then one complete page after the second client cancels
on its sixth exchange. A late synthetic 404 must leave that client retired.
The valid pair totals for bulk and buffers are 29,544,132 and 59,075,336
bytes, then 14,789,304 and 29,570,853 bytes. Each pair must finish within
five seconds, including cold startup. No retry or averaging.

See [ADR 077](../decisions/077-page-pressure.md) for the worker overlap
proof and measurement windows. The summed peaks do not give simultaneous
physical footprint. The paired run ends before drawing. Keep
`make page-test` for the serial reader and recovery checks.

### Wire 3 static policy

Run `cargo test --offline --locked -p resources --test public_policy`,
`cargo test --offline --locked -p broker --lib -- ipc:: pool::` and
`cargo test --offline --locked -p broker --example public-broker`.
Require zero dispatch on CSP refusal, intersected inline restrictions,
no cookie or referrer in a later GET, no preload, and a stale policy
read after close. Wire 2 must still reject unsupported fields. See
[ADR 097](../decisions/097-broker-service.md#static-response-policy).

### Document and response self-audit

For [ADR 153](../decisions/153-audit-pipeline.md), use cached dependencies,
Rust 1.88.0 and a local C11 compiler on Linux. The resources test named
`live` uses supplied addresses and byte slices only. The joined case runs
native v4 directly. The separate discovery and document suites run local
fixture workers. No live service, socket or browser is needed.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
export CARGO_NET_OFFLINE=true RUST_TEST_THREADS=1
set -- -p session -p resources -p protocol --features protocol/page-abi --lib \
    --test broker_freshness --test failures --test navigation --test bands \
    --test policy --test interleaving --test admission --test discovery \
    --test document --test page_budget --test page_policy --test page_wire \
    --test page_window --test broker --test public_policy --test static_policy \
    --test coding_limits --test decoded --test response_limits --test live --test ports
for profile in "" "--release"
do
    cargo test --locked --offline $profile "$@" || exit 1
    cargo clippy --locked --offline $profile "$@" -- -D warnings || exit 1
done
cargo fmt --all -- --check
sh tests/single-engine.sh
python3 tests/documentation.py
git diff --cached --check
```

Require exact serialized GETs and no dispatch on a blocked image. Check
the final policy on both scans and the raster, the two retained resources,
the final address and the green RGBA pixel. Refuse unsupported metadata
before the first fetch. Check 63–65 combined names and payloads within
one byte of 1 MiB. Confirm rejection leaves the excess name outstanding
without storing its body. See the [ABI checks](shell.md#broker-receipt-freshness)
for stale callbacks, inconsistent receipts and recovery.

### Bound broker study

On arm64 macOS 14.4+ with a suitable SDK and cached Cargo dependencies,
run [`sh tests/broker-binding/run.sh`](../../tests/broker-binding/run.sh)
from the repository root. This is an opt-in, offscreen ad hoc build.
Check exact sandbox grants, child inheritance, hardened runtime, pairing
and chain of pins. Require `errSecCSReqFailed` independently for an
incorrect tool identifier and an incorrect hash. No substitution or
diagnostic report access is part of this test.

For each build, require an inheritable writer to yield immediate EOF
before the first request, then an exact 1,734-byte color document and
checked release. On document 2 require the same delivery, a flushed
`BR` prefix from `held.png` followed by would-block, and caller Stop.
Require no returned payload. Check the separate release result, refuse
the retired number and request document 3 on the same XPC connection.

- The ordinary example must terminate by SIGTERM within 250 ms of
  cleanup and permit the third delivery and normal close.
- The second example enables its stdio, environment and cwd assertions
  and ignores SIGTERM. Its request pipe stays open, since closing it
  would end the child. Require it still running after 250 ms, then exit
  1 and EOF from its own fallback. Require failed release and refusal of
  the third open. The [client](../../tests/broker-binding/client/main.swift)
  requires actual XPC callbacks in both refusal cases.

See [ADR 131](../decisions/131-bound-broker.md). This experiment does
not exercise the Rust pool or qualify either launch path for public use.

### Signed Rust broker owner

On arm64 macOS 14 or later with cached Cargo dependencies, run
`sh tests/broker-owner/run.sh debug` and then `release`. Each builds an ad
hoc signed offscreen pair around the ordinary Rust pool and a synthetic
child that ignores SIGTERM. Require exact HTML, checked release after Stop
and after lease EOF without a cancel, then recovery on the same service.
For the last document the lease stays open until the child exits 1.
Require an immediate refusal for another tab before any release request,
a failed release and continued refusal. Checked release accepts only exit
zero or our SIGKILL, each with positive usage. The client does not see
which one occurred. The [Rust wait checks](#broker-terminal-usage) test
signal 9 directly.

### Malformed requests

On an Apple Silicon Mac run `sh tests/packaged-broker/run.sh`. A
[raw sender](../../tests/packaged-broker/Malformed.swift) in the signed app
speaks to the ordinary signed service without our client's own checks. It
[requires](../../tests/packaged-broker/Refusals.swift) status 10 and nothing else for
each of these, and one service process from start to end:

- 19 bad numbers, among them zero and extreme IDs, roles, lengths and deadlines
- a lease that is a device, a file, a socket, a writing end or holds a byte
- another tab, a skipped, repeated or finished operation, an unopened or
  released document and a second live document in one tab
- an address that is short, too long, unreadable or behind a closed lease

The same document and operation then load the exact fixture, which shows that
no refusal changed a record. Five bad addresses fail without a byte. Eight workers
serve one origin and a ninth waits only until its deadline. Thirty-two documents
may be open and the next waits for a release.

## Packaged broker

On arm64 macOS 14 or later with offline dependencies, run
`sh tests/packaged-broker/run.sh`. It builds an ad hoc signed command-line
host inside a temporary app bundle. No window or live load. Check the
[ordinary client controls](../../tests/packaged-broker/Ownership.swift)
first. Retired, duplicate, foreign and inactive reads must leave both
bytes and blocking flags intact. A fresh owner with the same numbers
must read the exact bytes. Check the ordinary packaged service and a
separate instrumented build with
the same client and bridge. Require exact fixture bytes, local omissions,
a concurrent peer during a partial read, early and active Stop, expiry,
CSP, DNS and same-service recovery. Check caller, service and child pin
mismatches, exact entitlements and six external denials each in service
and child with positive controls. The abrupt-exit case requires an observed
live child after a partial reply and its disappearance within two seconds,
before its five-second fallback. It cannot certify a wait status.

To embed just the service in an offline test bundle, compile
`crates/platform-macos/Broker/*.swift` and the existing Renderer/Identity.swift
with `-D PACKAGED_RENDERER`. Set StudyBuild to the build UUID. Run
`sh crates/platform-macos/Broker/package.sh "$app" "$build"` from the root
after creating the app plist and before signing the outer app. This writes
BrokerCDHash and leaves Launcher’s pin alone. Use only a new temporary
bundle. The script signs its nested components ad hoc.

For the [bridge tests](../../tests/packaged-broker/bridge.sh) alone use
`cargo build --locked --offline -p broker -p resources --lib`,
`cargo build --locked --offline -p broker --example public-broker` and
`sh tests/packaged-broker/bridge.sh "$PWD/target/debug"`. Run rustfmt
separately on the service bridge with edition 2024.
