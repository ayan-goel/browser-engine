# 150 · Offline signature and revocation date checks on Apple Silicon

**2026-12-22 · M4 · F03, S04 · Isolated test only**

[Security.framework](148-offline-trust.md) provided no positive CT or
revocation fields for the historical path. At 21:08 ET Ayan approved
evaluating the installed Homebrew OpenSSL 3.6.2 libcrypto on pinned
historical and synthetic inputs only. Keep [webpki admission](135-status-veto.md)
mandatory. No package installation, browser linkage, system trust store,
keychain, entitlement expansion, remote requests or update service.

## Boundary

The [runner](../../tests/mac-crypto/run.sh) checks the three fixture
manifests, then builds two private Rust controls in a disposable copy of
the TLS crate. Require both before building the standalone C executable.
A separate test target keeps the fixture root and artificial clocks out
of production. The [historical path](../../tests/offline-trust/fixture.rs)
must select the pinned Amazon anchor. The [synthetic path](../../tests/mac-crypto/checked.rs)
uses strict chain-wide revocation, the existing exclusions, a single
intermediate, server usage and the DNS name `fixture.test`.

Use the local static archive with SHA-256
`074d179c9a8361e8f9143eb89a07954f4a251061dfb98a06c53f84153ed8d1b7`.
This adds compile and link work. It avoids loading a Homebrew dynamic
library at runtime or changing library validation. Require matching
headers and runtime, disable ambient OpenSSL configuration, and check
that only libSystem appears in direct imports. Place the fixture copies
inside the ad hoc signed app after checking their hashes again. Require
App Sandbox alone. Run with an empty environment, no stdin and a
15-second caller deadline. No daemon, remote service or Keychain API
is needed. These controls do not trace system calls or qualify the
toolchain or library for use on untrusted inputs.

## Separate evidence

The [historical reference](121-ct-reference.md) supplies the path checks,
embedded precertificate timestamps and three pinned log keys. Reuse the
same C sources on Mac. Each timestamp requires its own signature result,
issuer binding, log ID and millisecond clock controls. This verifies a
historical promise to log. Current eligibility, operator history, inclusion
and log-list freshness remain separate.

The [nine synthetic DER files](../../tests/mac-crypto/SHA256SUMS) were
generated once using the existing [rcgen fixtures](../../crates/tls/src/certificate/status/crls/fixtures.rs).
Only public test certificates and signed lists are retained. The issuers
are distinct. The ordinary lists both revoke unrelated serial 9. The
alternate issuer list revokes leaf 5, the wrong signer uses a second
same-name synthetic CA, and two more lists shift the issue by one second
or shorten the lifetime to 60 seconds. The pins fix the bytes across
both tools, architectures and optimization levels.

The [date check](../../tests/mac-crypto/status.c) matches issuer names and
uses X509_CRL_verify before reading the signed dates. Require valid,
ordered thisUpdate and nextUpdate, reject parse errors and compare at
fixed Unix seconds using OpenSSL. Reject future issues, age at or above
24 hours and equality with expiry. Check revoked serials separately.
The time controls exercise the [fixture rules](112-issuer-status.md)
even when webpki accepts a list. A wrong key or swapped list cannot
be credited as a successful time check.

The Amazon path has no matching CRLs here. The synthetic path has no
authenticated public timestamps. Combining results from different paths
cannot authorize a GET. No handling of indirect, partitioned or delta
lists, rollover, durable rollback protection, general certificate input
or production integration is implied. Keep [M4](../gates.md#before-adding-network-privilege)
closed. See the [replay](../verification/network.md#offline-mac-signature-checks).
