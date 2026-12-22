# 092 · One path from an address to isolated pixels

**Plan and contracts · 2026-12-22 · M4 · A01–A03, B06–B09, F01–F04, N01–N05, S01–S03**

The parts exist separately. The [packaged renderer](083-packaged-renderer.md)
replays sealed packets. The [broker study](058-broker-service.md) answers
fixed operations. The [page study](069-page-resources.md) joins them in a
test client. No code turns an address typed in a tab into work for both
services. This record fixes the seams so each part can be built and tested
alone. It opens no gate and grants no authority.

## Roles

| Process | Owns | Never does |
| --- | --- | --- |
| App | Intent, tab, generation, discovery manifest, history, commit | Parse, decode, lay out or log remote bytes |
| Broker.xpc | DNS, sockets, TLS, HTTP, policy, final URL | Read files or profiles, choose a URL, retry |
| Launcher.xpc | One disposable Raster child per operation | Open the network, keep a document between calls |
| Raster | The interpreted guest and one packet | Reach anything except stdin and stdout |

The app sees page bodies as lengths and opaque bytes. It moves them from
the broker's reply into a renderer packet. HTML, CSS and image parsing
happen only inside the guest.

## Coordinator

[ADR 095](095-page-session.md) records the implemented behavior.

Put the sequence in a new pure Rust crate, `crates/session`. It performs
no I/O and holds no clock. Swift reports events and carries out effects.
Driving both services from Swift would put the authority checks beside
the callbacks, where they can only be tested on a Mac.

1. `navigate(url)` from trusted shell intent creates a document number and
   the effect *open*.
2. A document receipt with its final URL creates *scan sheets*.
3. Each admitted name creates one *fetch*, then *scan images*, then the
   image fetches. [Assembly](../../crates/protocol/src/assembly.rs) owns this
   manifest. A name outside it cannot be fetched or attached.
4. *Raster* produces a frame, hit regions, title and content height.
5. *Commit* carries the final URL, frame and regions together.

Document numbers rise monotonically and are never reused in a process.
Every event names its document and operation. An event for a retired
document has no effect. Stop, close and replacement emit *cancel* for both
services at once. Failure of the document, a scan or the raster keeps the
previous page and history. A failed sheet or image is omitted locally.
No step retries.

## Service contracts

Both services keep the rules proven by [active stop](088-active-stop.md):
one absolute monotonic deadline per call, a caller pipe whose closure is
the stop signal, a bounded reply pipe and a receipt that says whether the
child was reaped. Neither accepts a new document until that receipt.

- **Broker.** *Open* takes a document number and an absolute URL. *Fetch*
  takes the same number, the next operation, a role and a reference.
  Replies use the [v2 broker frame](042-broker-ipc.md). The service checks
  origin, role and policy again.
- **Launcher.** *Render* takes a document, operation, mode and a bounded
  request pipe. The launcher validates the header and length against the
  call before it spawns. It never compares page content. The app validates
  the complete reply frame in Rust before any image is made.

Sealed fixture packets stay as a test of this contract. The byte
comparison stops being the admission rule.

## Larger documents

A reviewed static page needs more than the fixture's 16 KiB of HTML and a
frame taller than 1,800 px. Raise document limits only with measured fuel,
CPU and peak memory on the target, under the existing 3 s CPU, 5 s wall
and 256 MiB ceilings. Render a tall page as frames at a vertical offset.
Each frame is a fresh child with the same packet, which repeats parsing but
keeps no document state in any process between calls.

## Activation

Ordinary, packaged and study builds use compiled responses and have no
network entitlement. The socket adapter is compiled and tested without a
route from the shell. Add the entitlement to Broker.xpc alone, in a separate
build target, as the last change of M4 and only after:

- M2 is accepted and the owner has decided on [local signing](086-production-launch.md).
- Denials pass on the actual app, broker, launcher and Raster in that build.
- N2 and N3 pass through the same services with controlled responses.
- S2 and S3 pass at the new page limits, with stop and recovery.

The first public read is one deliberate static HTTPS document. Record it
as B6 static. Scripts, forms, cookies, downloads and distribution stay off.

## Slices

| Slice | Record | Independent of |
| --- | --- | --- |
| Broker lease and signed stop | 090 | All |
| Socket adapter, resolver choice, live intent | 093 | Shell |
| General renderer packets, limits, tall pages | 094 | Broker |
| Coordinator and remote tab state | 095 | Live sockets |
| Signed composition with controlled responses | 096 | Live sockets |
| Activation and first public read | 097 | None |

Rejected: a renderer that asks the broker directly, since a compromised
guest would then choose requests. Rejected: one combined service, since the
network entitlement would cover the process that spawns page rendering.
