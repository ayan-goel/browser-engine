# Static resource delivery

**Compression formats.** Recognize a single zlib stream without a preset
dictionary or a single gzip member. Validate DEFLATE and Adler-32 or
CRC-32 and uncompressed size. Validate the optional gzip header checksum
and skip optional fields without storing their contents. Reject trailing
bytes. The caller bounds input and output and discards unverified bytes.

**Controlled wire tests.** The [resource crate](../decisions/016-resource-boundary.md)
bounds canonical ASCII URLs at 8 KiB. Reader drafts retain their smaller limit.
Reject [Fetch bad ports](https://fetch.spec.whatwg.org/#port-blocking)
at document admission before replacing a generation or dispatching DNS.
Only a checked peer plan serializes an HTTP/1.1 GET. Keep advertising
identity. Accept definite length, chunked or bodyless framing. Cap status, headers and
chunk syntax at 64 KiB combined and 100 header fields. Reject conflicting
framing, nonempty trailers, truncation and surplus bytes. No socket authority.

**Public responses.** Discard up to four [103 Early Hints](../decisions/314-early-hints.md)
blocks with only Link fields. The original field count, metadata budget and
header deadline include all hints. Only final headers can end that deadline.

**Controlled static responses.** After complete framing, admit only status
200 with a single explicit media type matching the request. Accept HTML
and CSS with one optional UTF-8 charset, quoted or bare, and PNG, GIF
and JPEG images. Allow spaces and horizontal tabs around the text
parameter separators, never inside names or values. Reject
unrecognized fields, unsupported policies and ambiguous metadata before
delivery or redirect. Follow only 301, 302, 303, 307 and 308 with one
nonempty same-origin Location. A redirect may omit Content-Type. When
present, require one declaration in the same grammar, discard its body
and retain the original request role. For 200 HTML and CSS, reject either
UTF-16 byte order mark after content decoding, even with an explicit UTF-8
charset. Preserve other statuses as typed failures. See
[ADR 022](../decisions/022-offline-broker.md) and the
[response review](../decisions/070-static-response-review.md).

**Inert response metadata (F02–F04, S03).** Only on controlled 200
responses, accept the [ADR 041 subset](../decisions/041-inert-metadata.md)
of Date, Last-Modified, Expires, Age, ETag, Cache-Control, Vary, Server
and Referrer-Policy. Require one occurrence at most per name and 1–256
ASCII bytes per value after outer whitespace removal. Reject other forms,
including these fields on redirects. Discard the metadata after validation.
No cache, revalidation, clock adjustment, credential or referrer emission.
Keep all framing, destination, origin and public access gates.

**Controlled HTTP content coding.** Allow identity, gzip and zlib-wrapped
deflate in supplied responses. Reject unknown and stacked codings, raw
DEFLATE and incomplete or invalid wrappers. Keep wire headers in the
framing result and return only the decoded body. Bodyless statuses carry
no stream. Validate a coded body before reporting a complete boundary,
including on errors and redirects. Release it only on successful finish.
See [ADR 028](../decisions/028-content-coding.md).

**Controlled body accounting.** Limit encoded payload across all chunks,
including compression headers and checksums. Count decoded HTTP bytes before
buffering, excluding framing. Share one cumulative allowance across the
document and all its resources, including partial, rejected and redirected
responses. Cancellation cannot refund work. For identity coding the
encoded ceiling binds first. Header receipt requires the complete validated
header block, independent of message completion.

**Offline scheduling.** The controlled [broker](../decisions/022-offline-broker.md)
accepts synthetic navigation only. Never trigger live requests, callbacks
or submissions. Each successful document unlocks same-origin CSS and
visible images relative to its final URL. Prefer documents, then CSS,
then images in FIFO order among eligible peers. Bound each broker at
64 open document contexts and 256 unfinished requests. Enforce the S03
concurrency ceilings plus eight active hops per origin across documents.
A trusted monotonic clock drives inclusive deadlines from initial enqueue
for total time and from each dispatch for headers, including peer selection.
Replace or close cancels the generation. Reject late events from an older
hop, request or document. Subresource failures stay local.

**Offline TLS profile (F03, S03).** A separate crate accepts bytes only.
Bound records from the five-byte header before buffering. Admit handshake
fragments up to 16,384 bytes, a one-byte compatibility change and protected
records of 17–16,401 bytes for AES-128-GCM. See [ADR 020](../decisions/020-tls.md).
Require TLS 1.3, P-256, HTTP/1.1 ALPN, verified DNS identity and server
certificate path at the current time.
Allow ECDSA P-256/SHA-256 and P-384/SHA-384 or RSA-PSS with RSAE keys
and SHA-256 or SHA-384. Permit RSA PKCS#1 v1.5 with those hashes on
certificate paths only. Require 2,048–8,192 bit RSA keys for verification.
Authenticate CertificateVerify and Finished before returning client Finished.
Cap the inbound handshake at 256 records, 128 KiB of handshake messages
and eight certificates. Any failure consumes the exchange. No resumption,
early data, client authentication, retry, socket or change to F02.
After authentication, use distinct read and write keys for application
records. Cap each direction at 4,096 protected records including closure.
Require authenticated close_notify for clean EOF. Advertise only the
PSK-DHE mode for ticket issuance, with no PSK identities or early data.
Validate and discard up to eight protected NewSessionTicket messages per
connection. Limit each to 16 KiB including its header and at most 16
extensions. Check the four-byte early_data hint without acting on it.
Ignore well-framed unknown extensions and reject known misplaced ones.
Accept split and coalesced tickets. Reject interleaving, lifetimes over
seven days, empty tickets, malformed or duplicate extensions and all other
post-handshake messages. Never retain completed tickets or derive resumption
keys. HTTP policy and body limits remain separate broker obligations.

**Offline trust selection (F03, S04).** The ordinary broker uses only the
[reviewed subset](../decisions/056-trust-filter.md) of webpki-roots 1.0.12.
Require the same 112 subjects, keys and optional
constraints regardless of list order. Exclude the Izenpe.com, emSign Root
CA - G1 and Firmaprofesional CIF A62634068 keys for all issuance dates.
Pass the other 109 anchors unchanged to webpki. Refuse any mismatch before
ClientHello. Keep the in-memory fixture driver on one explicit DER anchor.
IPC and per-hop controls cannot change the source. The offline driver
never consults the system store. The [signed Mac worker](../decisions/315-macos-trust.md)
requires the selected path to pass both verifiers. Neither may substitute
for the other.

[ADR 102](../decisions/102-trial-review.md) checks the same retained
membership on the dormant public path. For all trust sources, require the
[ADR 103](../decisions/103-certificate-status.md) certificate snapshot
before ClientHello. Veto any verified path with a listed leaf or intermediate
by exact DER or full SPKI fingerprint. Preserve anchor selection, every
webpki check and the clock. No issuer, revocation or CT network requests.

For the [test-only issuer check](../decisions/112-issuer-status.md),
accept exactly two full lists of up to 4 KiB each. Match the generated
review bytes in order. Require distinct issuers, no scoped lists and
strict chain coverage at one checked second. Reject any decrease in
observed Unix seconds within the review. Each list must already have
been issued, be less than 24 hours old and precede its signed expiry.
Bind the [review](../decisions/143-status-bundle.md) to the full DER
of all three fixture certificates. Retain the latest observed second
even after a path mismatch. Keep generated lists outside the handshake.

Keep the [embedded CT model](../decisions/113-ct-model.md) confined to
integration tests. No model output, SCT identifier or timestamp may
stand in for authenticated evidence on a server path.
The [Linux reference](../decisions/121-ct-reference.md) checks historical
SCT signatures in isolation. Keep its library, root file, keys and
results outside the product.

For the [legacy public path](../decisions/135-status-veto.md), require fresh
authenticated revocation and CT on the selected path at the checked
moment for every hop. Reject missing evidence at Certificate, after
path exclusions and name validation. Return the existing certificate
failure and no session. No approved positive source ships.

**Controlled HTTPS exchange.** One broker ticket owns one authenticated
connection. Derive the peer and name from the pinned request, never from
transport metadata. Check ticket freshness before each incoming record.
Send one GET only after TLS authentication. Require authenticated closure,
clean EOF and HTTP policy acceptance before releasing bytes. No socket or
public load is enabled by this component. Accept arbitrary byte splits and
coalesced records with at most one partial TLS record buffered. A truncated
record at EOF retires the exchange even after otherwise complete HTTP data.

**Offline DNS messages (F02, S03).** For a planned HTTPS name, pair
one IN A and one IN AAAA question with distinct supplied IDs. Require two
complete, successful recursive replies with matching IDs and questions.
Accept only the requested addresses at the original name or at the end
of the same unambiguous CNAME chain in both replies. A direct empty
answer can complete one family. Reject alias-only answers, unrelated
records, extra sections and surplus bytes. Pass all addresses together
to the existing pin check, A first. Keep the original HTTPS identity.
[ADR 030](../decisions/030-offline-dns.md) limits this to supplied bytes.
A broker ticket holds the active pair. Cancellation, deadline and replacement
retire both questions. Accept only one resolution method per hop, and
authenticate TLS against the original hostname. The test harness supplies
DNS bytes and synthetic IDs. It issues no real lookup, retry or socket call.

**Controlled broker I/O (F01–F04, N02, S01–S03).** Drive one dispatched
named hop through in-memory peers in a separate package. Require an explicit
numeric resolver and distinct synthetic query IDs. Choose trust at
the driver entry point, independently of the resolver and IPC inputs.
Exchange one UDP datagram per question and reply, A then AAAA. Reject
truncation, wrong endpoints and short sends. Connect TCP only to the exact
validated peer. Drain each outbound flight before reading again. Check
cancellation and advance broker time around each I/O call. Limit each
wait to one second, without retry or fallback. Discard partial work on
any failure. Return redirects to the scheduler for a fresh hop. No network
permissions, live loader, ambient trust or change to [ADR 036](../decisions/036-broker-authority.md).

**Socket boundary (F02–F03, S01–S03).** Compile the TCP adapter only in
broker unit tests and under `--cfg network_child`. Require one owned authority
value per process. In unit tests that value reaches loopback only. In
production it refuses every address the shared policy refuses. Poll in slices
of at most 50 ms so a stop closes the socket promptly. No UDP, retry or
second address. See [ADR 093](../decisions/093-live-broker.md).

**Network child, not activated (A03, F01–F04, N01–N05, S01–S04).** Speak
broker IPC v3 with a scheduler that admits Live intent only. Look names up
through the macOS system service for each hop and refuse the set if any
answer is denied or withdrawn. Wait no longer than the hop's remaining
header or total time. Admit queries and refuse fragments and numeric hosts.
Check the wall clock against the 90-day trust window before each lookup and
judge certificates at that reading. Treat a closed request pipe as a stop.
Use the reviewed Mozilla roots with no test or fallback anchor. No ordinary
build may contain this child. The controlled path above is unchanged.

**Controlled broker IPC v2 (A03, B06–B09, F01–F04, N01–N02, S01–S03).** Bind a
private pipe pair to a trusted test executable, tab and document at launch.
Apply the [descriptor rules](../decisions/082-broker-stdio.md) before the
child receives any request.
Admit one synthetic HTTPS document on fixture.test at port 443, then only
same-origin sheets and images against its accepted final base. Use the
[controlled connector](../decisions/037-controlled-connector.md) with
compiled fixtures and in-memory peers only. Keep test trust outside normal
builds. Validate direction, version, role, exact next identity and limits
before payload allocation. Reject stale replies. Stop, replacement, timeout
and protocol failure retire the child and its state. Local resource failures
may leave the document usable. No grants, ambient lookup, public input or
OS isolation claim. Retain [v1 fixture evidence](../decisions/042-broker-ipc.md)
without version negotiation or fallback.

**Public broker IPC v3 (A03, F01–F04, N01–N02, S01–S03).** The app's service
and its child use the [public contract](../decisions/097-broker-service.md#wire-3).
Admit one named HTTPS document, then only same-origin sheets and images
against its accepted final base. Admit queries and refuse fragments. Allow
35 s per exchange under the caller's absolute deadline. Report a document name
without an address as DNS. Report a later lookup failure as transport. Refuse
wire 2 in both directions. Bound bodies by the [shared page
weight](../decisions/097-broker-service.md#page-weight). Leave out one sheet or
image above its page or HTTP ceiling and keep the document. A document above
its ceiling fails. Apply the [wire 3 field rules](../decisions/097-broker-service.md#static-response-policy)
inside the child. Require the two-bit CSP mask on every HTML success and
preserve it across all scans and rasters. No public input until activation.

**Controlled receipts.** Both ends enforce the fixture origin. Before launch
or lookup the host validates each initial destination against its own state.
Keep fragments local and deny queries, including on redirected hops. Accept
only a canonical, undecorated final URL matching the expected origin together
with role-matched media and a complete body. Bind successes and failures to
the exact tab, document, sequence and role. Resolve subsequent references
against the accepted document only. Separate certificate, HTTP status,
transport, policy, timeout and protocol errors without peer diagnostics.
Report field, metadata, encoded, decoded and aggregate document ceilings
as `Limit`. Preserve decoder cancellation as `Cancelled`. Both are terminal.
A local 404 permits another reference. Any transport, scheduler or control
deadline retires the generation. See [ADR 047](../decisions/047-broker-receipts.md).

**M4 controlled integration.** Verify one HTML response, one linked
stylesheet and three image responses over independent in-memory TLS sessions
through the broker. Localize the missing image. Match the signed raster
worker's output against the in-process reference, including link geometry.
Discover references in isolated processes before scheduling resources.
The driver neither parses pages nor opens sockets.

**Separated delivery test.** Give the controlled broker and Wasmi renderer
different signed identities. The test driver passes only accepted bodies,
typed resource references and operation IDs across pipes. Deny a foreign
origin and an obsolete generation before retrieving a stylesheet. Require
an exact pixel and hit comparison after the same-origin redirect. No
public authority or external test harness in the app. Keep the same
tab and document through scans and painting. Check broker sequence and
role before admitting a body. Verify the same identity before omitting a
failed sheet or image. A completed status, certificate, transport or policy
failure consumes one wire reply. Stop on an ambiguous denial, timeout,
cancellation, invalid framing or limit. Require a complete frame and matching
current raster operation before releasing the final URL and pixels
together. See [ADR 060](../decisions/060-document-receipts.md).

**Cross-document admission.** The trusted driver shares one coordinator
across tabs. Assign non-recycled tab IDs. Reserve an exchange slot before
dispatch, including before process launch. At most 16 exchanges total and
eight for the same canonical origin. Each controlled process exchanges one
request at a time. Hold the slot through dependent fetches, limiting idle child processes too.
Refuse excess work locally. After launch, release only upon confirmed
terminal wait, including during replacement, errors and cancellation.
Unconfirmed cleanup preserves the original failure and holds capacity under
[ADR 087](../decisions/087-broker-stop.md). Never automatically retry.
For the [Rust owner](../decisions/134-broker-reap.md), invalid usage on a
confirmed reap fails checked cleanup but releases the reservation. Keep
only the last child's measurements on its tab until the next launch.

**Resource admission.** In the process driver, allow one fetch per
unique discovered name, for only the phase and operation that returned it.
Count omissions against the shared 64-attempt ceiling. Reject a conflicting
role, wrong image signature, non-UTF-8 sheet or unrepresentable raster
packet. Charge names and headers against the same 1 MiB limit as the body
map. Do not let early or stale replies authorize a dependent load.

**Signed broker reply.** Use [one bounded pipe](../decisions/067-bounded-pipes.md#broker-transfer)
for each successful transfer between the signed test service and client.
Retain the study's separate URL and body limits. An error carries no pipe.
Pass one [caller pipe and deadline](../decisions/090-broker-lease.md)
per exchange. Share the same acceptance deadline with both ends of the
reply pipe. Acknowledge active Stop only after observed caller EOF and
checked child retirement. Require checked close before reporting usage.

**Packaged broker, controlled input only.** Share one signed connection
and one admission pool. Bind every call to its current tab, document,
operation and role. Allow up to 32 admitted or retiring owners, one active
exchange per owner and 16 children overall. Transfer no archived URLs or
bodies. Require bounded pipes, checked release and a fresh explicit open
after cancellation. Use the [lease and identity rules](../decisions/097-broker-service.md#packaged-service).
Keep probes outside the ordinary service and keep the network child out
of every packaged build.
