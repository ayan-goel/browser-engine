# 019 · Single-use fixture pipes

**Adopted for offline M4 tests · 2026-12-21 · [A03](../../SPEC.md#architecture), N01–N02, S01–S03**

[ADR 025](025-raster-ipc.md) adds an independent v2 raster exchange. V1 remains available.

## Authority

The trusted harness assigns a tab, document and request before launch. The child
gets the expected numbers separately from stdin. Its only accepted command
is layout. The parent reads only that child's stdout and compares all three
numbers against its own pending operation. Numbers identify work, they do
not authenticate senders. Never accept a worker-selected pipe, path or grant.
Close each direction after its message. A duplicate, malformed or stale reply
cannot update the previous frame. A compromised worker can lie about geometry.
Even valid text and coordinates confer no navigation, file or network authority.

## Wire v1

All numbers are little endian. The fixed header contains ASCII `BE`, version
byte 1, tag byte, three nonzero u64 IDs in the above order and a u32 payload
byte length. Require EOF directly after the declared payload.

| Tag | Direction | Payload |
| --- | --- | --- |
| 1 | Parent to worker | u16 CSS viewport width followed by raw HTML bytes |
| 2 | Worker to parent | f64 scene height followed by zero or more in-order text records |
| 3, 4 | Worker to parent | Empty, for document or layout failure respectively |

Each text record contains four f64 fields (x, y, width, height), a u16 byte
length and UTF-8 text. Extents are nonnegative. Check the [limits](../../SPEC.md#security)
and complete structure in fixed storage before allocating output. Inline
lengths avoid out-of-bounds references, shared memory and peer-supplied counts.

## Alternatives and costs

A multiplexed persistent worker could amortize launches but would share state
across documents and complicate cancellation. A generic scene serializer would
couple the trust boundary to internal handles, URLs and new paint variants.
V1 pays a scan and copy to expose only inspectable text geometry. It cannot
present a full page. Its small budgets bound fixture transport, without proving
renderer CPU, heap or OS isolation. Public input and scripting stay disabled.

## Development sandbox

Use a background macOS application with a distinct bundle identity and its
own App Sandbox entitlement file. Sign a temporary copy and verify the exact
signed dictionary before launch. Reusing the reader's identity would share
its container. Signing a bare executable failed at startup on the test Mac.

The optional `sandbox-test` build adds a probe mode selected at process start,
outside the document protocol. Only the harness creates temporary sentinels
and controls a loopback endpoint. File opens test access without reading or
changing contents. The same signed executable must also process a layout.
A separate mock probe could pass under different permissions.

App Sandbox can still permit access inside its own container and to system
services. A fixed identity does not demonstrate cross-document storage
isolation. Before any public use, review inherited descriptors, descendants,
resource exhaustion, the launch path from the real shell and broker authority.
