# 129 · External access in the signed composition

**Test only · 2026-12-22 · M4 · A03, S01–S02**

[ADR 109](109-isolation-matrix.md) found that the packaged components
had separate denial evidence. Combining those results would miss a
different launch path, caller, service or inherited grant. Exercise one
ad hoc signed [composition](096-signed-pages.md) with all five roles
instrumented, then credit only those builds. No product entry point,
entitlement, launch rule or wire contract changes.

[ADR 132](132-signed-access.md) extends this test with a separate
development-signed variant. Keep the original ad hoc case independent.

## What runs

The [builder](../../tests/composition/access/build.sh) uses the normal
hardened runtime, local identifiers, fresh build UUID, two independent
service pins and two tool pins. The host and services have App Sandbox
only. Only the nested tools add inheritance. Retain the trusted private
bundle assumption. No developer identity or network entitlement.

| Signed role | Test entry point | Code exercised after the denial check |
| --- | --- | --- |
| Browser | [Swift startup guard](../../tests/composition/access/Guard.swift) and test-only driver extension | Original off-main session, pinned clients and reference comparison |
| Broker.xpc | Same guard before the service entry | Ordinary [wire 3 service](097-broker-service.md) with no extra XPC methods |
| Controlled | [checked-public](../../crates/broker/examples/checked-public.rs) | Same controlled child with in-memory peers |
| Launcher.xpc | Same guard before the service entry | Ordinary [v4 service](099-page-launcher.md) and C launcher |
| Raster | [Test v4 wrapper](../../tests/composition/access/raster.rs) | Same embedded guest and Wasmi host, with the normal limits and watchdog installed **before** the probe |

Compile the Swift guard with the complete original entry sources in
temporary files. The driver extension needs the same file as its private
clients. This keeps test access out of public APIs. A separate Rust
wrapper costs maintenance when v4 changes. Avoid dynamic loading, changes
to signed binaries and alternate service interfaces.

## Controls and failure conditions

The [harness](../../tests/composition/access/run.py) creates two empty
files outside the sandbox and owns one IPv4 loopback listener through
build and execution. Seal the root and port in the three Swift plists
and compile them into both Rust wrappers. An incoming request cannot
choose either. Both [Swift](../../tests/macos/AccessChecks.swift) and
[Rust](../../tests/launch-study/access.rs) attempt read and write opens
on each file, connect to the listener and bind a new ephemeral loopback
socket. No file data or network payload is read or written.

Require all six successes in each unsandboxed control before and after
the run. Accept exactly one control connection each time. Reject changes
to the fixture metadata or extra queued connections. Require six
permission errors at each signed entry before any page work. A missing
file, unreachable port, failed launch, timeout or incomplete result
cannot stand in for denial. Require the three socket imports in every
instrumented role and the access key in each Swift executable and plist.
The ordinary composition must lack that key, the fixture coordinates and
the socket imports in Launcher and both tools. Browser and Broker link
Rust static archives that may retain socket references from the standard
library. Those references alone cannot identify an access probe.

### Listener timing

[Revision 1.12.3](../progress.md#composition-listener-timing) replaces an
instantaneous readiness poll with one 50 ms observation for each quiet
check. A loopback client on the Mac can finish connecting before the
listener becomes readable. Waiting in the test case alone would still
let the evidence harness miss that interval. The nine quiet checks add
up to 450 ms per complete run. The first unexpected connection fails
immediately. No extra connection is accepted or discarded. A bounded
observation does not establish absence after its deadline.

## Signed receiver checks

The [two refusals](../../tests/composition/access/Refusals.swift) use
the same driver as the subsequent successful page.

- Give a valid first scan a different envelope tab. Require a remote
  refusal with a launcher PID, zero child PID and no bytes. Require only
  Cancel and renderer failure for that document, no history movement and
  checked broker release.
- Before the next document's first fetch, submit operation 3 while 2
  is due. Require a matching empty failure and no effect when Rust sees
  it out of order. Require normal delivery beginning at 2, both reference
  bands, stale suppression after Stop and the existing Back check. The
  broker client maps several failures to the same code. Recovery supports
  the sequence check but does not independently trace the service branch.

This measures native entry points in one bundle. The tools run as their
jobs require, without a five-process barrier. No claim about unchanged
binaries, every IPC shape, descriptor provenance, cross-document storage,
other services, IPv6, UDP, active cancellation, publisher identity or
atomic launch binding. [S1–S3](../gates.md#m4-and-m5--shared-isolation)
and public use remain open.
