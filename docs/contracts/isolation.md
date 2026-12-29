# Renderer isolation and IPC

**Renderer boundary.** Keep launch arguments, inherited pipe handles and
OS controls outside the renderer. The renderer receives one trusted mode,
one independently supplied operation, a reader and a writer. Process only
the corresponding wire version. This separation alone grants no additional
permission and does not isolate native code from storage.

**Import-free module.** Build the same stream renderer for
`wasm32-unknown-unknown` with no WASI, storage, network or host functions.
Only an exact locally built module may run in a test. Require no imports,
one request per instance, bounded memory and the same parent-side reply
validation. On 2026-12-21 at 21:09 ET Ayan approved [Wasmi](../decisions/039-wasmi.md)
solely for isolation inside the signed worker. No JIT, filesystem or
network APIs. Admit bytes through bounded memory and return only validated
results. No native fallback on failure. Require denial and exact parity
checks before any public access. This does not authorize public loading.

**Interpreted worker tests.** Pin Wasmi 2.0.6 with validation and extra
checks. Require the locally compiled module with no imports. Each invocation
gets one store, one non-shared memory capped at 192 MiB, one table of at
most 4,096 elements, a 1 MiB value stack and a 1,024-call depth ceiling.
Keep the 3 CPU second, 5 wall second and 256 MiB resident process boundaries.
Cut off each invocation at 500 million Wasmi fuel units. No native document decoder in
the interpreter executable. Copy only complete bounded messages.

**Test-only containment control.** The signed interpreter test host creates
a unique empty marker inside its own container and confirms native visibility.
A separate import-free probe build must reject opening or inspecting this
known file, creating a sibling, enumerating the directory, connecting, or
binding. It must do so across simultaneous and replacement instances.
Clean up only the test-owned marker. The normal module has no probe export.

**Offline IPC v1.** [ADR 019](../decisions/019-fixture-ipc.md) scopes the
M4 process experiment to synthetic fixtures. Bind each pipe pair to one
shell-issued tab, document and request. Accept exactly one layout request and
one text geometry frame or typed failure, with no privileged variants. Reject
unexpected direction, version, identity, truncation and extra bytes. Never
publish partial output. This path confers no public content authority.
The fixture harness keeps one pending worker per tab, requires increasing
document and request IDs, and installs output only after clean exit. Stop,
replacement, timeout and closure retire that worker without retry. Preserve
the prior frame on failure.

Test the offline fixture worker under a distinct macOS App Sandbox identity
with no extra entitlements. Only the opt-in test build may probe synthetic
sentinels and a harness-owned loopback listener outside the IPC interface.
Require explicit permission denial after positive controls. This evidence
alone cannot qualify a public renderer or a broker.

**Offline IPC v2.** [ADR 025](../decisions/025-raster-ipc.md) extends the
single-use fixture protocol with a separately selected raster exchange.
A trusted driver supplies synthetic HTML, a viewport and an optional map of
named sheet and image bytes. Treat all content as untrusted. Match exact
references by role, with no URL resolution or external lookup in the worker.
Require an opaque top-down RGBA8 reply matching the requested viewport at
scale one and scroll zero, or a typed failure. Only clipped pixel hit regions
with restricted local references or inert blockers may accompany the pixels.
They confer no navigation authority. Reject malformed, stale or trailing data.
Use the engine cascade, styled flow, document image store and CPU painter.
Charge each matched linked sheet on every occurrence. Exceeding 64 KiB of
linked CSS stops the render. Missing or malformed images retain alt text.
For the wasm32 raster use [ADR 068](../decisions/068-image-admission.md)
to admit expansion once per reached image name. Count attempted output
pixels even on late failure. Refusal behaves like a missing image.
Apply the v1 generation checks, clean exit requirement, cancellation and
failure preservation to raster replacements. Retain v1 unchanged.
Neither version accepts public documents or grants access.

**Responsive fixtures.** Use the validated packet width for
[screen rules](../decisions/203-width-packets.md) on layout, sheet
and image discovery and raster. The current band never supplies a
second viewport size. Preserve the source restrictions and admission
checks for every operation. A new width may expose a missing image.
A raster cannot request new resources.

**Static admission.** Before stylesheet lookup on every isolated path,
reject UTF-16 byte order marks, unsupported meta charset labels, base
elements and meta http-equiv declarations even after eligible links.
The controlled renderer accepts only UTF-8 and UTF8 labels, ignoring
case and surrounding ASCII whitespace.

**Offline discovery v3.** First request linked CSS through the stylesheet
pass. Then use the supplied sheets to find visible image references.
Omit links with nonempty integrity metadata from lookup and application
until the loader can verify the exact bytes. Accept at most 64 distinct local names of up to 256 bytes per reply. Reject
base changes, unsupported document policy directives, version mismatches
and cross-role replies. Use the v2 request budget and expansion checks.
The broker alone authorizes a subsequent request. In resource records
and scan results the path can carry one nonempty query of ASCII letters,
digits, unreserved characters, `&`, `=` and `+`. Count it inside 256 bytes.
Keep the whole key for byte lookup. The shell omits the query from errors.
This does not expand file access or change allowed origins.

**Signed host checks.** Build a test-only host with the production sandbox
entitlements, identical reader and a distinct profile identity. Require a
successful in-container write and explicit denials of external reads, writes,
outbound connections and listening. Run a second process to verify normal
records and private exclusion after an unclean test exit. Only the harness
may supply synthetic probe paths. Never include probe code in the app.

**Host lifecycle experiment.** Execute the image request inside a new
Wasmi store with only the locally built renderer. Exclude the native document
engine from the XPC executable. Use an independently signed XPC service bundled
only in the signed test host. Run it without user data or network privileges.
A partial reply or a terminated renderer must never count as a committed
frame. For this fixed 320 × 240 fixture require exact parent agreement on
the complete v2 header, operation, shape, every opaque pixel, hit edges,
blockers and link bytes. Reject any surplus or missing data. Check native
responsiveness and recovery independently of the standalone supervisor.
Record actual inheritance restrictions before using this launch path for
untrusted documents.

Give each service process one connection and one request. Refuse a repeated
call or a second connection without painting. Exit after the reply is sent,
on loss of the caller or on an explicit stop. The caller must observe that
exit before it starts another request, and never retries automatically.
Every returned frame must carry a new process identity and the results of
four external file opens, one connection and one bind attempted by the same
process after painting. The caller requires a permission error for all six.
An unsandboxed control must succeed at the same six operations first.
This path stays test-only. macOS delays relaunch of an exited service by
about 10 s, which the 5 s worker deadline cannot absorb. A production launch
path needs a different design without giving up single use.

**Embedded XPC raster.** The separate [paired service](../decisions/169-xpc-raster.md)
keeps one import-free guest inside the service executable and uses the
same fixed drawing without any caller-supplied packet. Bind both peers
before resume and require the full reference plus a spent response with
no frame on the same activation. This study leaves exit to macOS. It
cannot replace the lifecycle experiment or any required fresh worker.
The [development mode](../decisions/175-signed-xpc.md) adds a signed
caller, responsible app rule and strict preflight under the same deadline.

**Packaged diagnostic.** In the [opt-in signed build](../decisions/083-packaged-renderer.md)
the client sends only the next operation number. Require exact agreement
with the signed reference for both discovery phases and the final raster.
No untrusted request path, access probes, profile initialization or public
transport. For tab delivery require the current Rust job before installing
the verified child image. Discard late results on Stop or retained close.
For [active Stop](../decisions/088-active-stop.md), pass the absolute
deadline and a read-only cancellation pipe. Require the current launcher
to confirm signal termination and reap without returning any frame.
The ordinary tool and study wrapper share CPU, file-growth and
live resident limits. The launcher verifies CPU and peak RSS again at reap.

**Separate offline launch study.** Measure a persistent, sandbox-only XPC
launcher with one test client. Before dispatch, enforce the client's
signing identifier and signed build UUID at the launcher and the launcher's
identifier and CDHash at the client. Check the raster identifier and CDHash
at its fixed path before each spawn. A mismatched peer must fail the
handshake. A mismatched tool must return no frame or child PID.
[ADR 050](../decisions/050-launch-identity.md) limits this evidence to
a trusted temporary build. Only the launcher may spawn a signed tool
inheriting its sandbox. Run the ordinary module once per fixed scan or
raster. In a test build verify a shared launcher filename is visible to
the native wrapper and inaccessible to the separate import-free probes
in every second-tab child. Before handshake and every worker reply, require
external document and profile read and write denial plus IPv4 loopback
connect and bind denial against working controls. Close the pipes and require clean exit, a fresh PID
and exact parent agreement. Require the complete v2 payload budget to
fit within the same deadline, including backpressure. Reject a surplus
byte before launch. Keep the same worker budgets.

For the styled fixture, use [signed client packets](../decisions/062-renderer-requests.md)
only on rows 28–30. Bind them to tab 2, document 1 and requests 1–3 for
stylesheet discovery, image discovery and raster respectively. Refuse a
number alone, an unexpected row or any difference from the launcher's
signed request without consuming the row or launching a child. Use only
the launcher's signed reply length. [Bounded pipes](../decisions/067-bounded-pipes.md)
carry both renderer directions. Require a read-only pipe and a checked
count before receiving bulk data. Reject missing, short or surplus replies.
Keep signed fixture peers and the existing operation deadline.

Keep the pre-input stop and exact replacement. After the page and
oversize controls, require [two observations](../decisions/071-paint-checkpoint.md)
of the same unfinished first-tab fill. Only its native wrapper may
send these counts over a private progress pipe. Stop and reap the
owned child with empty frame output. Require a distinct explicit request
and a new worker for the exact replacement. Neither stop may auto-retry.

In the combined study only, run [signed tab recovery](../decisions/074-tab-recovery.md)
after those controls. Bind five scalar operations to the third fixture tab
with fresh document and request IDs. Use only the sealed color raster
request and a complete matching reply. Require exit 73 and zero output
for the loading failure, then an XPC interruption of the idle owner.
Apply the same peer, tool, access and deadline checks to the replacement.

For this test only, sample the child's own RSS high-water mark every 5 ms
and independently require its kernel-reported peak at reap within 256 MiB.
A failed measurement invalidates the result. Distinguish
cold connection cost from request latency and include both for the first
deadline. No renderer reuse, arbitrary content, browser or broker inheritance,
production adoption or substitution for the one-shot denial checks.

**Confirmed workers.** The v4 page service and the broker service start
every worker [suspended](../decisions/236-worker-contract.md#as-built) and
check the live process before it runs. Keep the reply pipe open until
the worker has been reaped, because the worker reads a hangup there as the
loss of its parent. Require one sealed rule per role. The sealed v2
diagnostic and the older studies keep their own launch and are not evidence
for this one.

## Page packets v4

[ADR 094](../decisions/094-page-packets.md) defines the packets for the separate
[page launcher](../decisions/099-page-launcher.md). The sealed package keeps
its existing v2 and v3 exchanges. All integers are little-endian. The 32-byte header
is `BE`, version 4, a tag, tab, document and operation as u64, then the
payload length as u32. Exactly one message travels on each pipe.

| Tag | Message | Payload |
| --- | --- | --- |
| 1 | Scan sheets | Window, style_blocks u8, HTML length u32, HTML |
| 2 | Scan images | Window, style_blocks u8, HTML length u32, HTML, sheet records |
| 3 | Raster | Window, style_blocks u8, HTML length u32, HTML, sheet and image records |
| 4 | Sheet names | Up to 64 records of length u16 and name |
| 5 | Image names | The same records as tag 4 |
| 6 | Frame | Window, content height u32, title length u16, title, RGBA, hit records |
| 7 | Document failure | Empty |
| 8 | Layout failure | Empty |

A window is width u16, height u16 and offset u32. Axes are 1–2,048 px and the
offset and content height are at most 1,048,576 px. Resource and hit records
keep their [v2 form](../decisions/025-raster-ipc.md). Hit coordinates are
relative to the frame. The whole request payload stays within 1 MiB.
The [measured renderer ceiling](../../benchmarks/page-cost.md) is 64 KiB
of HTML on v4 only. Broker wire 3 also accepts 64 KiB. Wire 2 and renderer v1–v3 keep 16 KiB. Each request requires the response policy
byte at offset 40. Zero permits inline CSS. Bit 0 blocks style elements
and bit 1 blocks style attributes. Reject other bits. The little-endian
HTML byte length starts at 41, followed by HTML at 45. Keep the same policy
through both scans and every window. Reject meta http-equiv independently.

### Dense frames

[ADR 249](../decisions/249-crisp-pages.md) adds one request. Tag 9 holds a scale
u8 in tenths, 5–60, and then exactly the payload of tag 3. The scale byte
counts toward the 1 MiB. The window, content height and hit records count
frame pixels. Layout uses `floor(width × 10 / scale)` CSS pixels, and both
scans must carry that width in their own window. The answer is an ordinary
tag 6 frame. A plain mode refuses tag 9, and the dense mode refuses tag 3.

[Horizontal movement](../decisions/312-wide-pages.md) uses tag 10 with
a scale byte and requested left column u32 before the tag 3 payload.
Only this mode accepts tag 11, a tag 6 payload with the requested left
column and its limit (two u32s) directly after the window. Each is at most
1,048,576 frame pixels. Draw at the smaller of the two. Check the echoed
column against the operation. Both prefixes count toward existing caps.

A title is plain text of at most 512 bytes with no control or bidirectional
formatting characters. It is a label and grants nothing. An empty title means
the page supplied none.

### Rust interface

`crates/protocol` exports these for the coordinator. Every reader checks the
version, tag, identifiers, length and trailing bytes before returning.

```rust
pub struct Window { pub width: u16, pub height: u16, pub offset: u32 }
pub struct PageRequest {
    pub window: Window,
    pub style_blocks: u8,
    pub html: Vec<u8>,
    pub resources: BTreeMap<String, Resource>,
}
impl PageRequest {
    pub const MAX_HTML: usize;
    pub fn write(&self, output: impl Write, id: Operation) -> Result<(), Error>;
    pub fn read(input: impl Read, id: Operation) -> Result<Self, Error>;
}
pub struct PageScan { pub phase: Phase, pub request: PageRequest }
impl PageScan {
    pub fn write(&self, output: impl Write, id: Operation) -> Result<(), Error>;
    pub fn read(input: impl Read, id: Operation, phase: Phase) -> Result<Self, Error>;
    pub fn read_names(input: impl Read, id: Operation, phase: Phase) -> Result<References, Error>;
}
pub struct Pan { pub requested: u32, pub limit: u32 }
pub struct PageFrame {
    pub pan: Option<Pan>,
    pub window: Window,
    pub content_height: u32,
    pub title: String,
    pub rgba: Vec<u8>,
    pub hits: Vec<HitRegion>,
}
impl PageFrame {
    pub fn read(input: impl Read, id: Operation, window: Window) -> Result<Self, Error>;
    pub fn hit_test(&self, x: u16, y: u16) -> Option<&str>;
}
/// Same manifest rules as `Assembly`. The caller supplies each operation.
impl PageAssembly {
    pub fn new(tab: u64, document: u64, window: Window, html: Vec<u8>) -> Result<Self, Error>;
    pub fn with_style_blocks(tab: u64, document: u64, window: Window, html: Vec<u8>,
                             style_blocks: u8) -> Result<Self, Error>;
    pub fn begin(&mut self, phase: Phase, id: Operation) -> Result<PageScan, Error>;
    pub fn accept(&mut self, id: Operation, names: References) -> Result<(), Error>;
    pub fn next_name(&self) -> Option<&str>;
    pub fn omit(&mut self, name: &str) -> Result<(), Error>;
    pub fn attach(&mut self, name: &str, media: MediaType, bytes: Vec<u8>) -> Result<(), Error>;
    pub fn finish(self) -> Result<PageRequest, Error>;
}
```

`Error::Rejected` carries a typed document or layout failure. Any other error
means the reply is invalid. Use `with_style_blocks` for a broker receipt. Reserve `new`
for unrestricted fixtures. After `finish`, change only `window` to request
another frame of the same document, each time with a new operation.

### Launcher call

```swift
func render(tab: UInt64, document: UInt64, operation: UInt64, mode: UInt32,
            request: FileHandle, count: Int, until deadline: UInt64, caller: FileHandle,
            reply: @escaping (Int32, Int32, FileHandle?, Int) -> Void)
```

The mode equals the request tag. The count includes the header. The deadline
is an absolute `CLOCK_MONOTONIC` time at most 5 s ahead. Take operations from
one counter per launcher connection and issue one call at a time. Closing the
caller pipe's only writer stops the call. The reply is a receipt, the child
PID or zero, and a pipe with its byte count for a completed child only.

| Receipt | Meaning | Next call |
| --- | --- | --- |
| 1 Complete | The child exited cleanly within its budgets | Allowed |
| 2 Stopped | The caller stopped it and the child was killed and reaped | Allowed |
| 3 Failed | The child was reaped without a usable reply | Allowed |
| 4 Refused | The call or packet was invalid and nothing was spawned | Allowed |
| 5 Untrusted | The raster tool failed its identity check | Never |
| 6 Unconfirmed | Reap or safe reuse could not be confirmed | Never |

The first operation must be positive. Each later number must be greater,
including after refusal or failure. Gaps are legal. A call consumes its
number before admission. A previous document can return under a fresh
operation. Nothing retries by itself.

Accept 45 through 1,048,608 request bytes. Verify the exact header before
allocating the remainder. Confirm EOF before verifying and launching the
tool. After sending the entire request and EOF, the service reports
`inputSent(operation)` to the same caller. This permits a precise Stop
after input, without indicating which guest step is running. A pre-spawn
stop is a refusal. Only a confirmed kill and reap yields Stopped.
Require a positive PID for a spawned child and zero otherwise. Only
Complete may carry bytes, including the two typed v4 failure packets.
Use the [client](../implementation/renderer.md#offline-page-launcher)
off-main and check current session ownership again before delivery.

The [ordinary v4 owner](../decisions/151-raster-owner.md) refuses launch
under automatic reap. Only a pending wait permits one SIGKILL.
Require positive terminal CPU and peak RSS within limits. Failed usage,
lost ownership or expiry of the 250 ms cleanup allowance retires the
service with Unconfirmed. A pending wait can finish later without
changing that receipt. In the separate paint control only, delay the
progress notice until the fixed job proves a growing partial fill.
No other operation on that build emits a notice.

The [bound service](../decisions/128-bound-raster.md) uses a Foundation
termination callback and a matching requested SIGTERM for Stopped.
A launch exception yields Untrusted without a PID. An unexplained
signal or missing final usage evidence yields Unconfirmed, even after
a terminal callback. Neither permits another operation.

### App validation

[Pages.h](../../crates/platform-macos/Renderer/Pages.h) exposes the same Rust
readers to Swift. The app never builds an image from unchecked bytes.

```c
typedef struct { uint64_t tab, document, operation; } PageOperation;
typedef struct { uint16_t width, height; uint32_t offset; } PageWindow;
typedef struct { uint16_t left, top, right, bottom; const char *target; } PageHit;
typedef struct {
    PageWindow window;
    uint32_t content_height;
    const char *title;
    const uint8_t *rgba;
    size_t rgba_count;
    const PageHit *hits;
    size_t hit_count;
} PageFrame;
typedef struct { const char *const *names; size_t count; } PageNames;
enum { PageAccepted, PageInvalid, PageDocumentFailed, PageLayoutFailed };

size_t page_reply_limit(uint32_t mode, PageWindow window);
int32_t page_frame_read(PageOperation id, PageWindow window, const uint8_t *bytes,
                        size_t count, const PageFrame **frame);
int32_t page_panned_read(PageOperation id, PageWindow window, uint32_t left,
                         const uint8_t *bytes, size_t count, const PageFrame **frame);
int32_t page_names_read(PageOperation id, uint32_t mode, const uint8_t *bytes,
                        size_t count, const PageNames **names);
void page_frame_free(const PageFrame *frame);
void page_names_free(const PageNames *names);
```

Strings are UTF-8 and end with NUL. A null hit target is an inert blocker.
Results own copies and outlive the input. Free each accepted result once.

Enable the native `protocol` feature `page-abi` in the app archive or link
`target/release/libprotocol.a` from [the standalone build](../../tests/pages.sh).
Keep the input readable and immutable for the call and provide a separate,
aligned writable output pointer slot. Check the receipt, current operation
and deadline independently. Any status except PageAccepted clears the slot.
An empty list has count zero and a null pointer. Free a result using its
original pointer exactly once, after the last use of any field. Null frees
are harmless.

## Public link regions

In v4 only, a hit can carry an explicit HTTPS reference or a local path
with named query parameters. The reference limit stays 256 bytes. A v2
fixture cannot use this syntax. Neither decoder authorizes a request.
A click must still match a retained, visible frame. Resolve only the
chosen link and apply the full browser and broker URL policies before DNS.
Keep queries out of the history stacks.

## Mac certificate verification

The HTTPS package sends only the normal page request after worker
confirmation. Its network worker checks each public certificate under
[ADR 315](../decisions/315-macos-trust.md). It has no maintenance launch
or security record prefix. The app, service and renderer cannot select
the trust source or pass a verifier result.

## Publisher files

The following protocol describes the earlier signed-list build.

The signed broker service starts the pinned worker suspended in a separate
maintenance mode. Only after confirming its identity may the service send
`SU`, version 1, a file kind (1 logs, 2 schema, 3 policy, 4 revocations)
and 32 bytes of issuer fingerprint (zero outside kind 4). Unknown fields
and unsupported issuers fail. The reply echoes the exact 36 bytes, followed
by a big-endian u32 size, up to 4 MiB of file data and EOF. Zero means
failure. Require the same running image, a successful terminal wait and
ordinary CPU and memory limits before checking the file independently.
There is no URL, document ID or user-provided HTTP data in the request.

In the HTTPS build the service sends each confirmed page worker one
`BSD` version 1 prefix, big-endian u32 length and private security record,
at most 29 MiB, before wire 3. This is a separate security-data bound.
All page limits remain unchanged. The worker checks the record against
its signed bootstrap. No address, response or renderer chooses this prefix.
