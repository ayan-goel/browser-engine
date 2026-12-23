# 099 · Reuse the offline launcher across v4 page calls

**Controlled M4 · 2026-12-22 · A03, B13, N01–N02, S01–S03**

Keep the [sealed package](083-packaged-renderer.md) and its old protocol.
A separate client and service implement [page calls](094-page-packets.md)
with the same signing requirements, bundle layout and child restrictions.
Only the compiled offline driver supplies inputs. This remains subject to
the [trusted local build assumption](086-production-launch.md), including
the gap between validating a tool and spawning its path.

## Two admission checks

Both peers spend a rising operation even on refusal. Gaps allow a tab to
retire queued work. Do not order documents, since scrolling an older tab
can issue the newest operation. The service has one owner and no document
table. Before allocating a request, verify the two FIFO directions, count,
clock, role and all 32 header bytes against the call. Require EOF before
checking the tool. The guest alone handles policy bits and document bytes.

The service checks reply direction, identity, length and EOF before
returning a pipe. Use the role maximum there since a window comes from
the payload. At the client, use the trusted window to bound the read and
the Rust readers to validate every result, including document and layout
failures. This adds a validation copy for a session that decodes the wire
again, but standalone clients have the same boundary.

## Terminal status

The default shares spawn and nonblocking write code with the sealed
path. [ADR 151](151-raster-owner.md) replaces only the ordinary v4 wait
with bounded cleanup and retirement on missing usage.
[ADR 128](128-bound-raster.md) adds a separate Foundation owner
with the same admission, pipe exchange and release rules.
Keep the [caller pipe](088-active-stop.md) live from admission through
reap. Report a stop only for observed caller EOF and our own confirmed
kill within budget. A late or failed transfer cannot install bytes.
Only a checked terminal wait or proof of no spawn permits reuse.
Loss of the service, an impossible receipt, a pin failure or missing
reap retires the connection. Never reconnect or retry implicitly.
The deadline limits publication. Cleanup can still outlast it.
