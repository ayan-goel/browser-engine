# M4 network readiness review

**Keep public loading disabled.** Reviewed `f7572a4431ee2e193ef3d1627e876c1cefdfc444`
on 2026-12-21 against [the network gate](gates.md#before-adding-network-privilege).
The [offline run](progress/2026-12-21-review.md#network-readiness-review) supports the controlled
components only. M3 passed its fixture subset. M2, N2–N3, S1–S3 and B6 static
remain open. Recheck changes after this snapshot before relying on the evidence.

[ADR 036](decisions/036-broker-authority.md) limits future outbound authority
to DNS and deliberate public HTTPS GETs in a separately sandboxed broker.
Only same-origin styles and images may follow a document. The
[reader](../crates/browser/Cargo.toml) has no broker dependency. The
[app](../crates/platform-macos/Bundle/Browser.entitlements),
[renderer](../crates/protocol/macos/Worker.entitlements) and
[script worker](../crates/script/macos/Worker.entitlements) declare App Sandbox
alone. Keep them offline. No new privileges, privacy changes, public scripting
or distribution follow from this review.

## First priority · Establish the signed boundary

**S1 · A03, S01–S02.** The [broker example](../crates/broker/examples/controlled-broker.rs)
admits only `fixture.test` on port 443 with test trust and memory channels.
The [scheduler](../crates/resources/src/broker/mod.rs) rejects live, callback
and submission intent. Verify genuine shell intent before issuing any work.
The [pipe host](../crates/broker/src/ipc/host.rs)
clears the environment and owns the child. [ADR 042](decisions/042-broker-ipc.md)
assumes exclusive pipe holders. The [earlier Linux trace](progress/2026-12-21-pipeline.md#controlled-broker-process)
records observed calls only. On Apple Silicon, inspect the actual signed launch,
identities, dependencies, entitlements, inherited handles, services and descendants.
Demonstrate denials of unauthorized file, profile, network and storage access with
working controls for each role. Check the broker separately. Verify fresh
renderers, teardown and no sharing across overlap, stop, crash and restart.

**Wasmi confinement.** The [host](../crates/isolator/src/lib.rs) embeds a
build-selected module, rejects imports before instantiation and creates a fresh
store with an empty linker. It bounds the copied reply and provides no native
retry. [ADR 039](decisions/039-wasmi.md) limits Wasmi 2.0.6 to isolation.
[Recorded guest checks](progress/2026-12-21-containment.md#guest-storage-denial) show seven unsupported
operations across three instances and eleven rejected imports. The native host
still sees its marker. The [native control](progress/2026-12-21-containment.md#worker-storage-probe)
shared an empty filename across launches. Keep native rendering fixture-only.
Repeat guest denials and exact pixel and hit comparisons through every intended
launch. Verify that the signed worker embeds the exact local build and
that the app excludes test probes.

**S2 · A03, N01–N02.** [Broker wire checks](../crates/broker/src/ipc/tests.rs)
cover header identity, direction, role, length and stale replies. The
[XPC fixture](../tests/macos/xpc/main.swift) checks size after receiving
`Data`. Its [client](../tests/macos/ChildChecks.swift) checks selected frame
fields and a sample pixel. Require authenticated endpoints independent of IDs,
bounded allocation including XPC decoding and full
[frame validation](../crates/protocol/src/raster/frame.rs).
At each receiver, reject foreign, obsolete, malformed and oversized messages.
Observe zero new grants, dispatches, history writes or frame changes on rejection.

## Second priority · Verify the full request path

**N2 · F01–F03.** [Origin parsing](../crates/resources/src/origin.rs)
rejects credentials, local suffixes and ambiguous numeric hosts. Literals
and [all answers](../crates/resources/src/request.rs) share the
[address filter](../crates/resources/src/address.rs). IPv4 excludes private,
shared, loopback, link-local, documentation and other special blocks. IPv6
admits only `2000::/3` with exclusions for `2001::/23`, `2001:db8::/32`,
`2002::/16` and `3fff::/20`. [Mixed-answer tests](../crates/resources/tests/requests.rs)
cover both families and selected range edges. No dated IANA comparison
was available in this snapshot. Complete [ADR 016](decisions/016-resource-boundary.md#review)
against both current special-purpose registries. Record every exception and
test boundaries and adjacent addresses for literals and DNS alike.

**Follow-up after this snapshot.** [ADR 052](decisions/052-special-addresses.md)
records the dated comparison, four additional exclusions and offline tests.
The actual resolver and peer checks below remain open.
[ADR 093](decisions/093-live-broker.md) supplies the adapter, resolver choice
and clock policy, and lists what activation still needs. Nothing ships it.

[Paired DNS](../crates/resources/src/dns/mod.rs) requires both replies and
matching alias paths. The [connector](../crates/broker/src/driver.rs) checks
the resolver endpoint, then the numeric TCP peer before writing. It supports
named hops only. Any forbidden address rejects the set. Otherwise it pins
the first answer, A before AAAA, without a second lookup.
[Driver tests](../crates/broker/tests/driver.rs) verify exact fragment-free GET,
Host and SNI, short I/O and refusal before TCP or TLS as applicable.
[Redirect tests](../crates/broker/tests/driver/lifecycle.rs) require fresh
answers and no second connection on a denied set.
[Request tests](../crates/resources/tests/requests.rs)
reject origin changes including port changes and a sixth redirect.
The [socket adapter](../crates/broker/src/sockets.rs) compiles only in
unit tests and has no constructible receiver. Endpoint checks and synthetic
IDs cannot authenticate DNS. Review resolver selection, privacy and freshness.
After isolation checks, verify actual resolver, pin, original TLS identity,
Darwin waits and cancellation together on approved controlled transport.
Count one connection per accepted hop, zero for a rejected address set and
zero retries or fallback. Verify a peer mismatch sends no TLS bytes.

**TLS · F03, S04.** [Transport](../crates/transport/src/lib.rs) uses one
explicit DER anchor and the original DNS name. [webpki](../crates/tls/src/certificate.rs)
checks path, server usage, validity at system time, name and server proof.
The client uses ring for primitives.
The [handshake](../crates/tls/src/handshake.rs) requires TLS 1.3, HTTP/1.1
ALPN and verified Finished before GET. Authenticated shutdown, clean EOF
and HTTP completion precede release. The [peer suite](verification/network.md#offline-tls)
covers synthetic chains, rejection, record limits and ticket discard. The
separate Mozilla constructor uses 112 pinned anchors with no trust fallback
and rejects the private fixture chain. The suite lacks a successful public
chain and a full RSA peer handshake. Complete [ADR 020](decisions/020-tls.md)
and [ADR 040](decisions/040-tls-interop.md) reviews of protocol state, clock,
trust constraints, distrust, revocation, certificate transparency, key lifetime,
updates and emergency removal. Review locked sources, native builds,
transitive licenses, advisories and audit coverage for TLS and Wasmi before
public use.

**N3 · F02–F04.** The [classifier](../crates/resources/src/policy.rs) requires
complete framing followed by role-matched 200 media or a permitted same-origin
redirect with one Location.
[Metadata tests](../crates/resources/tests/metadata.rs) support
[ADR 041](decisions/041-inert-metadata.md#threat-review)
only while values are discarded, GETs omit referrers and validators, and
redirects reject these fields. Unknown policies, cookies and attachments fail
closed. [Image decoding](../crates/engine/src/image.rs) selects a supported
format by signature after the raster packet drops the exact subtype. Include
declared versus actual format agreement in the media review.

[Discovery](../crates/protocol/src/render/discover.rs) refuses `base`
and `meta http-equiv`. Its names convey no authority. The pipe child
checks origin and role but has no discovery manifest. Bind each request to
the current validated discovery phase in trusted code. Check Fetch,
mixed content and CSP before each integrated load. Verify unsupported policies
produce no dependent requests and missing images stay local. Confirm ETags,
sensitive URLs and bodies stay out of logs, profiles and persistent caches. Exclude
credentials, client certificates, frames, scripts, submissions and transfers.

## Third priority · Demonstrate limits and recovery together

**S3 · F03, S03.** [Scheduling tests](../crates/resources/tests/broker/scheduling.rs)
verify priority, eight active per document and origin and sixteen overall
within one scheduler. Each [broker child](../crates/broker/src/ipc/child.rs)
owns its own serial scheduler. Verify aggregate admission and slot return
across tabs, including cancellation and replacement. Distinguish the
one-second I/O wait and five-second pipe exchange from the ten-second
header and thirty-second total limits. The [XPC test](../tests/macos/ChildChecks.swift)
waits up to 15 seconds for a reply. It cannot establish the five-second
worker deadline. Exercise stalled pipes and cancellation during synchronous
decoding. Require prompt teardown,
no late publication and visible recovery without retry.

[HTTP tests](verification/network.md#decoded-body-budgets) cover 8 MiB encoded,
16 MiB decoded and 64 MiB cumulative, including discarded output.
[Image tests](../crates/engine/src/image/tests.rs) use seeded counters for
the 128 MiB live store at this snapshot. The [later mixed-format review](decisions/065-image-costs.md)
filled the actual store and found that a single full-size solid image
could exhaust raster fuel. [Interpreted admission](decisions/068-image-admission.md)
now handles the three controlled solids locally. Other workloads may
still trap. A 1 MiB broker body allowance omits the names and
framing charged to the [raster packet](../crates/protocol/src/raster/request.rs).
Check the 64 attempts across both discovery replies, which can each name
64 resources. Budget the whole packet and charge repeated CSS per use.
Test below, at and above each applicable [ceiling](../SPEC.md#security).
Measure CPU, IPC, allocations and peak memory including
broker, shell, decoder scratch and host copies under concurrent load. The
192 MiB guest limit and 500 million fuel units cannot establish compliance
with the three CPU seconds, five wall seconds and 256 MiB sampled RSS limits.
[Native worker samples](progress/2026-12-21-containment.md#renderer-process-controls) cover a different path.

**B6 static · B06–B09, N01–N05.** The
[pixel harness](../crates/protocol/tests/support/pipeline.rs)
drives a broker in process. The
[private pipe example](../crates/broker/examples/controlled/checks.rs)
checks bytes separately. Its [delivery](../crates/broker/src/ipc/mod.rs)
omits the final URL. The [child](../crates/broker/src/ipc/child.rs) maps
most HTTP, TLS and policy failures to `Failed`.
Verify the trusted shell receives the final address and distinguishes HTTP,
certificate and transport failures for the active generation. With a fresh
synthetic profile on the Mac, read static documentation through both discovery
passes, the isolated broker and renderer. Verify one deliberate navigation
commits the correct address, pixels and link together. Stop,
certificate failure and late replies must preserve prior history and frame.
Record [all cases](verification.md#recording-results) on the integrated build.
