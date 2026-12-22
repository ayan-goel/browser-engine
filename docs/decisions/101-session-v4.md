# 101 · Bind a page session to v4

**Offline · 2026-12-22 · M4 · A03, F04, N01–N02, R05, R08–R09, S02–S03**

This replaces the temporary one-band wire adapter of
[ADR 095](095-page-session.md#interface). The [page format](094-page-packets.md)
can carry the [broker restrictions](097-broker-service.md#csp) and a window
in one packet. Retain the fixture protocols for their existing studies.
Accepting them in the session would let a reply omit required metadata.

## Document admission

Append one mandatory byte to [SessionReceipt](../../crates/session/session.h).
Rebuild callers together. On HTML success the trusted caller must read the
mask from the matching broker document while its lease is live. If unavailable,
report a lost service. Zero is a real policy and cannot stand for missing data.
Reject unknown bits or a nonzero value on any other receipt as a service
failure, including when the underlying status would allow a local omission.

Create one PageAssembly with this mask. Use the launcher's actual operation
when beginning and accepting each scan. A second sequence local to the
manifest would hide an identity mismatch when tabs share the launcher.
Pass through only admitted resources. The top window at open is sufficient
for discovery. Paint at the latest size, changing only the window on each
new raster. Expose the packet window on every renderer effect. Using the
latest viewport to size a pending reply would associate a resize with
the wrong operation. Each fresh guest repeats parsing. The host needs
neither a policy cache nor an HTML parser.

## Reply ownership

Select the decoder from the outstanding ticket. Use the
[v4 readers](../contracts/isolation.md#page-packets-v4) before publishing
any names or pixels. A document refusal means unsupported content without
retry. A malformed current reply or layout failure means renderer failure.
Neither can become a partial success.

A frame must echo the exact requested offset as well as its size. Drop
results outside the current view before adopting their extent or reporting
an error. An in-range reply can move a restored scroll position up after
reflow. Recheck coverage after clamping and redraw if needed. Keep the first
height for the current viewport and the first visible title for the whole
static document. A later disagreement stops painting until reload.
Retaining one bounded label avoids trusting different metadata from each
disposable process. Only the commit exposes it to the caller.

The [portable check](../verification/shell.md#page-session) uses controlled
peers. It establishes no signed service identity, sandbox or public access.
