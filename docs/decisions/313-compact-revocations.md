# 313 · Compact revocation data

**2026-12-28 · M4 · F03, S03–S04 · Offline evaluation**

[ADR 315](315-macos-trust.md) defines the current signed browser policy.
This record describes the earlier path.

The December 28 CCADB export listed 2,000 CRL partitions for Google
WE1 and 128 each for several Let’s Encrypt issuers. Fetching every
partition daily does not fit the update budget. Fetching just the
partition for a visit could expose browsing activity.

Evaluate [Mozilla CRLite](https://github.com/mozilla/crlite) for leaf
status. A base filter and all its updates must agree on the absence
of a revocation. A single revocation wins. Require positive coverage
with verified timestamps and an enrolled issuer. Keep independent
issuer status, the verified webpki path, name, exclusions and CT checks.
The current browser still uses its signed issuer lists.

## Authenticity

[Mozilla's client](https://github.com/mozilla/application-services/blob/fccfde14ea2d9ff1e5281ac21644a48f9bad9f14/components/remote_settings/src/client.rs)
pins a production content root and a distinct signer for the security
bucket. Require that exact name, the code signing role, certificate
validity and P-384 signature over the
[canonical signed input](https://github.com/mozilla/application-services/blob/fccfde14ea2d9ff1e5281ac21644a48f9bad9f14/components/remote_settings/src/signatures.rs).
Only tests use Mozilla's historical test root. This verifier cannot
authorize a page or choose a download location. Completeness, freshness,
attachment hashes and rollback checks still belong to the consumer.

## Manifest

Sort all records by ID before checking the collection signature. Accept
only printable ASCII metadata, unsigned integers representable exactly by
JavaScript, and the existing bounded JSON subset. Refuse deletions in a
full snapshot. Preserve signed fields from all channels. The default
channel must have one full file and a single chronological line of
updates, matching the [publisher](https://github.com/mozilla/crlite/blob/main/moz_kinto_publisher/main.py).
An update may extend that line or replace it with a newer base.

Require a base younger than the publisher’s 45-day limit and a latest
effective time less than one day old. Use the existing 16 MiB total
status limit. Check every length and SHA-256 before using the set.
The manifest supplies no network capability. Actual feed size, transport
and production signatures have not been tested.

## Signed responses

Read the [full changeset](https://github.com/mozilla/remote-settings/blob/1ff84eedceaab5c086808a8927129c92a3f0e1a5/docs/client-specifications.rst)
without a local delta merge. Follow the current application-services
client’s collection-bound signature input. Accept a maximum of four
signature entries for rotation. Require one valid P-384 signature with
the independently supplied chain. The unsigned metadata cannot choose
a destination, and an older signature format cannot act as a fallback.

## Fixture results

The [Firefox fixture generator](https://github.com/mozilla-firefox/firefox/blob/d74d44d2161103853a99e893de6c21bce3e287a3/security/manager/ssl/tests/unit/test_crlite_filters/make_filters.sh)
builds its two encodings independently. The serial first introduced
in the update is absent from the base input. Its base-only result
differed between the two builds. Re-encoding either exact filter
preserved its own results. Both complete sets identified the valid,
revoked, later-revoked and uncovered cases. The evaluation used
clubcard-crlite 0.6.2 outside the workspace. No filter reader or live
feed is enabled in this revision.
