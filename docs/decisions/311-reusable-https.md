# 311 · Reusable HTTPS

**2026-12-28 · M4 · A03, F03, S01–S04**

[ADR 315](315-macos-trust.md) defines the current signed browser policy.
This record describes the earlier path.

The signed test app reached Amazon’s Root CA 3 page. Ayan wants to open
the browser and type an ordinary public HTTPS address. This replaces the
single-use process in [301](301-trial-signing-consent.md) and
[309](309-trial-operator.md) and the page binding in
[240](240-trial-evidence.md) for the product. Keep the old build offline.

The sandboxed broker owns security data. Refresh from fixed publisher
locations independently of navigation, respecting the 24-hour interval,
signed lifetimes and rollback history. A page cannot choose the publisher,
supply a list or cause a lookup to reveal the visit to an issuer.

Reuse verified log keys and signed issuer lists. Never reuse a decision
that a particular page passed. On each connection require the requested
name, selected path under the filtered roots, current status for every
non-anchor and the leaf’s own valid log receipts. A path-only fallback
would make missing status indistinguishable from good status.

Seal the same verified startup copy inside the service and worker.
Neither accepts a storage path from a page. The copy retains its original
expiry. A refresh reserves its start before the first lookup. Even a failed
attempt consumes 24 hours. Compare signed list numbers and issue times
with the last valid batch, including expired history. A repeated number
must identify identical bytes. Publish all lists together so a partial
download cannot mix different points in the issuer history.

A build after expiry can carry authenticated history. Verify the original
receipt, signed status, list numbers and CT release as of the recorded
check. Keep every timestamp. The result has no session capability. Only
the current clock and fresh evidence can authorize a connection to a page.

The service owns a private directory separate from profiles. Lock the
directory because renaming a file replaces its inode. Sync the staged
file, recheck freshness, rename and sync the directory before use.
A checksum detects torn writes. The sandbox protects timestamps and
the installed application fixes the issuer identities. The checksum
cannot authenticate a publisher. Never recreate a missing record in an
existing directory or serve a prior batch after a failed update.

A normal page requires fresh issuer data. Fetching that data cannot
depend on the very snapshot being renewed. The maintenance client accepts
only fixed endpoints and intersects the reviewed Mozilla anchors with
the system bundle. It verifies the TLS 1.3 handshake and exact DNS name,
then sends one fixed GET. Its caller can neither write an arbitrary
request nor acquire a session. Only bounded files reach the independent
pin or signature checks. Never use this path for a page.

[Dedicated file workers](../contracts/isolation.md#publisher-files) use the
same verified launch as page workers. Keeping the protocols separate costs
a fresh process per file but makes a page instruction invalid on an update
pipe. The worker has no file-write allowance. Only the service publishes.

On an admitted document, the service first checks its private snapshot.
Coalesce concurrent checks under one service lock. Use the same worker
slot and deadline for any due refresh, then send the record on the page
worker's confirmed pipe. This adds some startup cost but needs no file
grant in the page worker. A stale record or incomplete handoff cannot
reach the page resolver.

The browser accepts one pinned CT revision and bounded issuer lists.
Use the same webpki algorithm set for CRLs and certificate paths to
avoid a separate signature policy drifting from the path verifier.
Require both complete algorithm identifiers to match. The log receipts
and TLS handshake retain their distinct signature policies. A missing issuer blocks its path. An expired entry
invalidates the snapshot. More issuers and on-device renewal tests are still needed for general browsing.

## Named issuer lists

The reusable browser applies the [direct point check](302-m01-scope.md)
separately to all four pinned Amazon issuers M01 through M04. The
certificate fingerprint selects a fixed publisher. Compare its signed
distribution point with the corresponding HTTP name and require that same
name on the leaf. A sibling’s signed list cannot stand in for missing
coverage. Keep the original
trial limited to M01 for this extension.

At the next due refresh, append M02, M03 and M04
to the original Root CA 3 and M01 pair. The sealed inputs are public
certificates for checking lists. They cannot add a trust anchor.
One batch costs three additional fixed requests but keeps the visit
private. Any failure prevents publication. Reopen an older build’s
intact pair under its original lifetime, or the exact expanded set.
Require a matching list number on every record, including all three additions.

## Fourth issuer

The [CCADB PEM export](https://ccadb.my.salesforce-sites.com/ccadb/AllCertificatePEMsCSVFormat?NotBeforeDecade=2020)
from December 28 has SHA-256
`7c085aab238258f53ddd85b66553b7b45b8da5a9e7a4dfb985918c0babe94ea3`.
The 728-byte [intermediate](../../crates/tls/tests/issuers/e2m02.der)
matches the [V5 fingerprint and parent](303-ccadb-december.md#inputs).
Both OpenSSL and the Rust test verify the signature under Amazon Root
CA 3. The CA permits CRL signing and has path length zero. The earlier
[approval](258-first-load-answers.md#sister-issuers) covers this issuer.
The data license is [CDLA-Permissive-2.0](../../crates/tls/CDLA-Permissive-2.0.txt).
