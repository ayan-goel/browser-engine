# Project progress

**Current stage** · M1 and M3 passed for the controlled fixtures. M2 remains open.
M4 components run on controlled input. Public access, scripts and distribution
remain disabled in the app.

See [milestones](../SPEC.md#milestones), [decisions](decisions/README.md) and
[earlier evidence](progress/2026-12-21.md). Newest entries come first.

## Integrated checkpoint

**2026-12-21 · Revision 0.14 · D0, G1–G4**

Main at `7a74813` passed 431 Rust tests on Linux and 434 on the development
Mac (Apple Silicon macOS 27.2.1, Rust 1.88, Swift 6.4.2). The native Library
passed ordinary and private window checks. Debug and optimized self-tests,
the separate signed host, interpreter probes, controlled broker and three
exact frame comparisons passed. The [revision history](contracts/revisions.md)
and component logs below retain earlier failures, fixes and measured limits.

The browser opens three bundled pages. The [guest](progress/2026-12-21-containment.md#guest-storage-denial)
cannot access the native host's filesystem. The [native control](progress/2026-12-21-containment.md#worker-storage-probe)
still sees empty filenames across launches. Public activation needs a complete
signed launch review and the remaining [gate checks](gates.md). No network
entitlement was added. QuickJS runs only controlled offline experiments.
No release or public compatibility claim.

The old chronological file mixed parallel workstreams. Splitting the detailed
records by subsystem keeps the current checkpoint short. Linked contracts,
implementation notes, verification recipes and archived results are separate.
The updated documentation check passed for all 75 documents, including
links and anchors, table structure and the decision index.

## Component guides

- [Styled documents and acceptance](progress/2026-12-21-acceptance.md)
- [Library, navigation and profile](progress/2026-12-21-records.md)
- [Isolation and resource controls](progress/2026-12-21-containment.md)
- [DNS, TLS and HTTP](progress/2026-12-21-transport.md)
- [Document delivery and workers](progress/2026-12-21-pipeline.md)
- [QuickJS and DOM interaction](progress/2026-12-21-script.md)
- [Decisions and readiness reviews](progress/2026-12-21-review.md)
- [Rendering measurements](progress/2026-12-21-measurement.md)
