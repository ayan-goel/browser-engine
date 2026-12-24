# 239 · Verify embedded certificate timestamps in Rust

**2026-12-23 · M4 · F03, S03–S04 · Offline component, public use blocked**

webpki discards the signatures on signed certificate timestamps (SCTs).
[ADR 113](113-ct-model.md) counted hypothetical ones and [ADR 121](121-ct-reference.md)
checked three real ones with OpenSSL outside the browser. This adds the
missing [verifier](../../crates/tls/src/certificate/transparency.rs) to the
TLS crate and gives its answer to [public admission](135-status-veto.md).

It replaces the instructions in ADRs [103](103-certificate-status.md) and
113 not to write certificate reconstruction. Those records and ADR 121 read
[ADR 013](013-one-engine.md) as forbidding it, because certificate validation
belongs to audited libraries. That question is **not settled for production**.
This code is an extra veto after webpki. It implements no cryptography, but
nobody outside the project has reviewed it. Ayan later [accepted it](../first-load.md#answers-from-ayan)
for one live load, as a refusal only.

## What is checked

Run last, on the leaf and the issuer key of the path webpki selected, at the
same checked second as every other rule. Any failure ends the handshake.

1. **Log set.** Refuse one fetched in the future or at least seven days ago.
   This matches the list rule Ayan chose on 2026-12-23 ([ADR 238](238-ct-freshness.md)).
2. **Leaf.** Read it as strict DER of at most 65,535 bytes. Require version 3
   and exactly one noncritical SCT extension. Refuse a precertificate poison
   and a leaf with no other extension.
3. **Precertificate.** Copy the signed body byte for byte without that
   extension and re-encode the three lengths around it, as
   [RFC 6962 §3.2](https://www.rfc-editor.org/rfc/rfc6962#section-3.2) requires.
   Hash the issuer's complete public key for the signed input.
4. **List.** Require exact nested lengths and 1 to 16 entries. Entries of an
   unknown version earn nothing but use up the bound.
5. **Each timestamp.** Find the log by the SHA-256 of its key. Require a time
   no later than now, an eligible log state and a certificate expiry inside the
   log's accepted interval. Then have ring verify ECDSA P-256 or RSA PKCS#1
   with SHA-256, whichever the log's own key requires. The signature covers
   the timestamp's extension field, which some logs use for a leaf index.
6. **Counts.** Apply ADR 113 to the distinct logs that remain.

A timestamp that fails step 5 is ignored, like a repeat from the same log or
a log with no known operator. It does not reject the leaf by itself. This
follows ADR 113 and lets one retired log sit beside enough good ones. A
malformed list or leaf is always refused, since then nothing can be trusted
to mean what it says.

The clock has whole seconds, so a timestamp from the current second counts
from the next one. Only timestamps from a retired log before its retirement
count. An operator that changed must be supplied as unknown, because crediting
either name could count one operator twice.

## The log set cannot exist in production

[ADR 240](240-trial-evidence.md) later added a list reader and a second
marker value behind two build switches. The text below still describes every
ordinary build.

[Snapshot](../../crates/tls/src/certificate/transparency/snapshot.rs) needs a
marker value that says its source was verified. That marker has a variant
only in unit tests. An ordinary build has none, and a compile-time assertion
stops the build if one appears. The evidence and the public admission result
both contain the marker, so neither can exist either. Production passes no
log set and still ends with a certificate failure. There is no parser for
Apple's JSON, no file, no bundled log and no new argument on the public API.

Snapshot construction refuses the whole set on an empty or oversized list
(512 logs), a repeated key, an unsupported key or a reversed interval.
Dropping one bad record could hide the one that disqualifies a log.

## Evidence

- The historical Amazon leaf verifies with all three pinned keys under the
  same controls OpenSSL uses. Its log states are authored for the test. The
  files authenticate no operator, state or list date.
- A [synthetic leaf](../../crates/tls/tests/receipts/generate.py) adds what
  Amazon's lacks: an RSA log and a signed extension field. python3-cryptography
  encoded its precertificate. [OpenSSL](../../tests/ct-reference/vector.c)
  independently matched those bytes, verified both timestamps and refused
  the same changed fields. The keys were discarded after one run.
- Two bit flips in every byte of both signed bodies never keep full credit.
  Every truncation and any trailing byte is refused.
- The counting rule agrees with the separate ADR 113 model on 6,144
  combinations of eight logs, four times and six lifetimes.
- One synthetic path with signed CRLs and signed timestamps is admitted in a
  unit test. Removing either kind of evidence refuses it. The handshake
  refuses that same leaf, because it has no way to receive evidence.

See the [replay](../verification/network.md#embedded-timestamp-verification)
and [results](../progress.md#embedded-timestamp-verification).

## Limits and alternatives

A valid timestamp is a log's promise to publish. It is not an inclusion
proof. No live certificate, real log set or measured cost is covered. A peer
can cause at most 16 hashes of the body and 16 signature checks per leaf.

- **OpenSSL in the broker** would reuse reviewed parsing. It adds a second
  native library to the process that holds network authority.
- **macOS trust evaluation** returned no positive CT answer in
  [ADR 148](148-offline-trust.md) and cannot account for its own traffic.
- **Waiting for webpki** costs nothing to maintain. No such feature exists
  in the locked version.
