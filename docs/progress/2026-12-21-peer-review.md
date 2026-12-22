# Reviewed peer policy · 2026-12-21

## Broker trust selection

**2026-12-21 · Revision 0.17 · F02–F03, S01–S03 · Offline**

The broker now carries the [compiled root policy](../decisions/040-tls-interop.md#broker-integration)
through paired DNS and the pinned TLS exchange. Shared controls contain no
anchor. Only the separate fixture driver takes one. This makes the choice
explicit at each call while sharing authentication and ticket retirement.

Linux Rust 1.88 passed all 110 tests across broker, protocol, transport and
TLS in debug and release, plus the controlled child checks. The private
chain produced one ClientHello with the original SNI, a certificate failure,
no GET and a retired ticket on the default path. Fixture loads still passed
with their own root. Strict Clippy, formatting, source guard, normal dependency
inspection and documentation checks passed. No socket, privilege or IPC
change. A valid public chain, signed integration and the independent trust
review remain open.

## Special-purpose address review

**2026-12-21 ET · Revision 0.16-address-review.1 · M4 · F01–F02, N2 · Offline**

[ADR 052](../decisions/052-special-addresses.md) compares both IANA registries
with `15c3b9e`. The shared filter now denies three IPv4 /24s and one IPv6
/48 for AS112 and AMT. IANA marks these services globally reachable.
Excluding them keeps protocol services out of the candidate set at the
cost of blocking any legitimate HTTPS sites on those addresses.
Keep static rules and repeat the comparison before public use.

All three [regression tests](../../crates/resources/src/dns/tests/special.rs)
failed before the fix. The first unexpected literal and DNS pin were
`192.31.196.0`. A late denied answer also left a usable peer. A separate
XML comparison matched all 51 prefix rows in the tests and their neighbor
expectations. Probing first, middle and last addresses once per distinct
position within each prefix yielded 12 of 127 samples admitted before the
fix and zero after, for both literals and mixed supplied answers.

On x86_64 Linux with Rust 1.88.0, `cargo test --locked --offline -p resources`
passed 83/83 in debug and 83/83 with `--release`, none ignored. Resource
formatting, strict all-target Clippy, the single-engine guard, documentation
validation (77 documents) and the staged diff check passed. The
[offline cases](../verification/network.md#special-purpose-addresses) use
synthetic A and AAAA messages. No product lookup, socket, Mac or full
workspace run. The real resolver, pinned peer and original TLS identity
still need joint verification. Public loading remains disabled.
